// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// AutoHarness supplies all inputs. The split and suffix assertions are intentionally wrong.
pub fn split(s: &str) {
    if !s.is_empty() {
        let _ = &s[..1];
    }
}

pub fn suffix(s: &str) {
    if s.len() > 100_000 {
        assert_ne!(s.as_bytes()[s.len() - 1], b'!');
    }
}

pub fn first(s: &str) {
    let head = match s.char_indices().nth(1) {
        Some((end, _)) => &s[..end],
        None => s,
    };
    assert_eq!(head.is_empty(), s.is_empty());
    assert!(head.len() <= 4);
}

pub fn strip(s: &str) {
    if let Some(rest) = s.strip_prefix("id=") {
        assert_eq!(rest.len(), s.len() - 3);
        assert!(s.is_char_boundary(3));
    }
}

pub fn two_strings(a: &str, b: &str) {
    if let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) {
        if x == y {
            assert_eq!(a.as_bytes()[0], b.as_bytes()[0]);
        }
    }
}

pub fn scan(s: &str) {
    let mut bytes = 0;
    for c in s.chars() {
        bytes += c.len_utf8();
    }
    assert_eq!(bytes, s.len());
}

fn legal(byte: u8) -> bool {
    byte <= 0xf4 && byte != 0xc0 && byte != 0xc1
}

pub fn read_one(s: &str, i: usize) {
    if i < s.len() {
        assert!(legal(s.as_bytes()[i]));
    }
}

pub fn read_two(s: &str, i: usize, j: usize) {
    if i < s.len() && j < s.len() {
        assert!(legal(s.as_bytes()[i]) & legal(s.as_bytes()[j]));
    }
}

pub fn read_three(s: &str, i: usize, j: usize, k: usize) {
    if i < s.len() && j < s.len() && k < s.len() {
        assert!(legal(s.as_bytes()[i]) & legal(s.as_bytes()[j]) & legal(s.as_bytes()[k]));
    }
}

pub fn edges(s: &str) {
    if s.starts_with("é") && s.ends_with("!") {
        assert!(s.len() >= 3);
        assert!(s.is_char_boundary(2));
        assert!(s.is_char_boundary(s.len() - 1));
    }
}

pub fn get_range(s: &str, i: usize, j: usize) {
    let part = s.get(i..j);
    assert_eq!(part.is_some(), i <= j && s.is_char_boundary(i) && s.is_char_boundary(j));
    if let Some(part) = part {
        assert_eq!(part.len(), j - i);
    }
}

pub fn delimiter(s: &str) {
    if let Some(i) = s.find(':') {
        assert_eq!(s.as_bytes()[i], b':');
        assert!(s.is_char_boundary(i + 1));
    }
}
