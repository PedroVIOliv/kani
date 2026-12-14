// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// The assertions should each fail for unbounded generation.
pub fn shared(s: &[u8]) {
    assert!(s.len() <= 16, "shared bound");
}

pub fn permanent(s: &'static [u8]) {
    assert!(s.len() <= 16, "static bound");
}

pub fn exclusive(s: &mut [u8]) {
    assert!(s.len() <= 16, "mutable bound");
}

pub fn owned(s: Vec<u8>) {
    assert!(s.len() <= 16, "vec bound");
}

#[test]
#[should_panic(expected = "shared bound")]
fn native_shared() {
    shared(&[0u8; 17]);
}
