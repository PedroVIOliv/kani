// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// head.py substitutes only the input type and conversion for the UTF-8 arm.
// Both arms run the same byte operations. Keep the byte loads observable.
pub fn suffix(s: &[u8]) {
    let b = s;
    if b.len() > 100_000 {
        assert_ne!(b[b.len() - 1], b'!');
    }
}

pub fn lookup(s: &[u8], i: usize) {
    let b = s;
    if i < b.len() {
        assert_eq!(b.get(i), Some(&b[i]));
    }
}

pub fn three(s: &[u8], i: usize, j: usize, k: usize) {
    let b = s;
    if i < j && j < k && k < b.len() {
        assert_ne!([b[i], b[j], b[k]], *b"abc");
    }
}

pub fn subrange(s: &[u8], i: usize, j: usize) {
    let b = s;
    let part = b.get(i..j);
    assert_eq!(part.is_some(), i <= j && j <= b.len());
    if let Some(part) = part {
        assert_eq!(part.len(), j - i);
        if i < j {
            assert_eq!(part[part.len() - 1], b[j - 1]);
        }
    }
}

pub fn prefix(s: &[u8]) {
    let b = s;
    if let Some(rest) = b.strip_prefix(b"id=") {
        assert_eq!(rest.len(), b.len() - 3);
        assert_eq!(b[2], b'=');
    }
}

pub fn scan(s: &[u8]) {
    let b = s;
    let mut n = 0;
    for &byte in b {
        n += usize::from(byte == b'!');
    }
    assert!(n <= b.len());
}

pub fn extent(s: &[u8]) {
    let b = s;
    let r = b.as_ptr_range();
    assert_eq!(r.start == r.end, b.is_empty());
    assert_eq!(b.iter().len(), b.len());
}

pub fn load(s: &[u8]) {
    let b = s;
    if !b.is_empty() {
        assert_ne!(b[0], b'!');
    }
}
