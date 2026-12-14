// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

mod broken {
    pub fn first_char(s: &str) -> &str {
        if s.is_empty() { "" } else { &s[..1] }
    }
}
mod fixed {
    pub fn first_char(s: &str) -> &str {
        match s.char_indices().nth(1) {
            Some((end, _)) => &s[..end],
            None => s,
        }
    }
}

fn suffix(s: &str) {
    if s.len() > 100_000 {
        assert!(s.as_bytes()[s.len() - 1] != b'!');
    }
}

#[test]
#[should_panic(expected = "is not a char boundary")]
fn replay_split() {
    broken::first_char("é");
}

#[test]
#[should_panic(expected = "assertion failed")]
fn replay_suffix() {
    suffix(&("a".repeat(100_000) + "!"));
}

#[test]
fn replay_fix() {
    for (input, expected) in [("", ""), ("é", "é"), ("🦀é", "🦀"), ("hi", "h")] {
        assert_eq!(fixed::first_char(input), expected);
    }
}

#[cfg(kani)]
mod experiment {

    fn pair() -> (&'static [u8], &'static [u8]) {
        kani::arbitrary::any_utf8_bytes_with_source()
    }

    fn bytes() -> &'static [u8] {
        pair().1
    }

    #[kani::proof]
    fn length() {
        let (raw, out) = pair();
        assert_eq!(out.len(), raw.len());
        kani::cover!(out.is_empty(), "empty");
        kani::cover!(out.len() == 1, "one");
        kani::cover!(out.len() == 1usize << 47, "maximum");
    }

    #[kani::proof]
    fn projection_rule() {
        let (raw, dst) = pair();
        let i: usize = kani::any();
        kani::assume(i < raw.len());
        let w = window(raw, i);
        let expected = if valid_at(&w) { w[3] } else { 0 };
        assert!(dst[i] == expected, "projection rule mismatch");
        kani::cover!(w[3] == 255 && dst[i] == 0, "replaced");
        kani::cover!(w[3] == 169 && dst[i] == 169, "retained");
    }

    #[kani::proof]
    fn preserve() {
        let (raw, dst) = pair();
        let i: usize = kani::any();
        let c: char = kani::any();
        let mut buf = [0; 4];
        let enc = c.encode_utf8(&mut buf).as_bytes();
        let w = enc.len();
        kani::assume(i <= raw.len());
        kani::assume(w <= raw.len() - i);
        // Constrain the actual raw array to contain the encoding. All other
        // bytes remain arbitrary. Never use the generator's classifier here.
        kani::assume(raw[i] == enc[0]);
        kani::assume(w < 2 || raw[i + 1] == enc[1]);
        kani::assume(w < 3 || raw[i + 2] == enc[2]);
        kani::assume(w < 4 || raw[i + 3] == enc[3]);
        let k: usize = kani::any();
        kani::assume(k < w);
        assert!(dst[i + k] == enc[k], "encoded byte changed");
        kani::cover!(w == 1 && i == 0, "one at start");
        kani::cover!(w == 2 && i + w == raw.len(), "two at end");
        kani::cover!(w == 3 && i > 0 && i + w < raw.len(), "three inside");
        kani::cover!(c == '🦀' && i > 100_000 && k == 3, "long four-byte tail");
    }

    fn window(b: &[u8], i: usize) -> [u8; 7] {
        // Read each position just once. 0xff cannot belong to a UTF-8 scalar.
        let n = b.len() - i;
        [
            if i >= 3 { b[i - 3] } else { 255 },
            if i >= 2 { b[i - 2] } else { 255 },
            if i >= 1 { b[i - 1] } else { 255 },
            b[i],
            if n >= 2 { b[i + 1] } else { 255 },
            if n >= 3 { b[i + 2] } else { 255 },
            if n >= 4 { b[i + 3] } else { 255 },
        ]
    }

    fn valid_at(w: &[u8; 7]) -> bool {
        width(w, 3) > 0 || width(w, 2) > 1 || width(w, 1) > 2 || width(w, 0) > 3
    }

    // Every clipped window is represented by one of these arrays. Padding
    // with FF makes candidates crossing the array ends invalid in both tests.
    #[kani::proof]
    #[kani::unwind(7)]
    fn reference() {
        let w: [u8; 7] = kani::any();
        let ok = |s: &[u8]| std::str::from_utf8(s).is_ok();
        // Non-short-circuit OR keeps all ten independent queries on one path.
        let accepted = ok(&w[3..4])
            | ok(&w[2..4])
            | ok(&w[3..5])
            | ok(&w[1..4])
            | ok(&w[2..5])
            | ok(&w[3..6])
            | ok(&w[0..4])
            | ok(&w[1..5])
            | ok(&w[2..6])
            | ok(&w[3..7]);
        assert_eq!(valid_at(&w), accepted);
        kani::cover!(accepted && w[3] == 0x80, "continuation");
        kani::cover!(!accepted && w[3] == 0xff, "illegal lead");
    }

    #[kani::proof]
    fn validate_byte() {
        let b = bytes();
        let i: usize = kani::any();
        kani::assume(i < b.len());
        assert!(valid_at(&window(b, i)), "invalid output byte");
    }

    fn tail(b: u8) -> bool {
        b & 0xc0 == 0x80
    }

    // Return the number of bytes in a complete scalar starting at j, or zero.
    fn width(b: &[u8], j: usize) -> usize {
        if j >= b.len() {
            return 0;
        }
        let n = b.len() - j;
        let a = b[j];
        if a <= 0x7f {
            return 1;
        }
        if n < 2 {
            return 0;
        }
        let x = b[j + 1];
        if !tail(x) {
            return 0;
        }
        match a {
            0xc2..=0xdf => 2,
            0xe0..=0xef
                if n >= 3
                    && (a != 0xe0 || x >= 0xa0)
                    && (a != 0xed || x < 0xa0)
                    && tail(b[j + 2]) =>
            {
                3
            }
            0xf0..=0xf4
                if n >= 4
                    && (a != 0xf0 || x >= 0x90)
                    && (a != 0xf4 || x < 0x90)
                    && tail(b[j + 2])
                    && tail(b[j + 3]) =>
            {
                4
            }
            _ => 0,
        }
    }
}
