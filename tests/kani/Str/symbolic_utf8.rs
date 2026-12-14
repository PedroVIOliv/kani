// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// kani-flags: -Z symbolic-utf8

// Issue #4890. Check both the empty path and reads far beyond a bounded string.
#[kani::proof]
fn symbolic_utf8() {
    let s = kani::arbitrary::any_str_ref_unbounded();
    let b = s.as_bytes();
    kani::cover!(b.is_empty(), "empty string");
    if let Some(&last) = b.last() {
        // A leading byte of a multibyte scalar can never end a valid string.
        assert!(last < 0xc0);
        kani::cover!(b.len() > 100_000 && last == b'!', "long ASCII suffix");
        kani::cover!(b.len() == 2 && b[0] == 0xc3 && last == 0xa9, "two-byte scalar");
    }
}
