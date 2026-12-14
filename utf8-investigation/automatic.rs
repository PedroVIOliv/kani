// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

pub fn split(s: &str) -> &str {
    if s.is_empty() { "" } else { &s[..1] }
}

pub fn fixed(s: &str) -> &str {
    match s.char_indices().nth(1) {
        Some((end, _)) => &s[..end],
        None => s,
    }
}

pub fn long_only(s: &str) {
    if s.len() > 100_000 {
        assert!(s.as_bytes()[s.len() - 1] != b'!');
    }
}
