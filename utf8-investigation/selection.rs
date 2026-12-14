// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Failure at each assertion demonstrates generation beyond the bounded control.
pub fn named<'a>(s: &'a str) -> &'a str {
    assert!(s.len() <= 4, "named length");
    s
}

pub fn permanent(s: &'static str) {
    assert!(s.len() <= 4, "static length");
}

pub fn mixed(s: &str, _other: &std::ffi::CStr) {
    assert!(s.len() <= 4, "mixed length");
}

pub fn mutable(_s: &mut str) {}

pub fn nested(_s: Option<&str>) {}
