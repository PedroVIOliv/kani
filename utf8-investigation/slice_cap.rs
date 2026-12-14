// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

extern crate kani;
use kani::arbitrary::any_slice_ref_unbounded as input;

const CAP: usize = 1usize << (usize::BITS - 16 - 1);
const SPAN: usize = 2 * CAP;

#[kani::proof]
fn lengths() {
    let b = input::<u8>();
    kani::cover!(b.len() == CAP - 1, "below");
    kani::cover!(b.len() == CAP, "cap");
    kani::cover!(b.len() == CAP + 1, "above");
    kani::cover!(b.len() == SPAN - 1, "before wrap");
    kani::cover!(b.len() == SPAN, "wrap");
    kani::cover!(b.len() == SPAN + 1, "after wrap");
    kani::cover!(b.len() == isize::MAX as usize, "Rust limit");
}

#[kani::proof]
fn distance() {
    let b = input::<u8>();
    kani::assume(b.len() == CAP + 1);
    let r = b.as_ptr_range();
    kani::cover!(b.len() == CAP + 1, "reached");
    // SAFETY: both pointers belong to the same slice, including its one-past end.
    assert_eq!(unsafe { r.end.offset_from(r.start) }, b.len() as isize);
}

#[kani::proof]
fn distinct() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN + 1);
    kani::cover!(b.len() == SPAN + 1, "reached");
    assert!(!std::ptr::eq(&b[0], &b[SPAN]), "distinct elements");
}

#[kani::proof]
fn equality() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN + 1);
    kani::cover!(b.len() == SPAN + 1, "reached");
    assert!(b[0] == b[SPAN], "independent bytes");
}

#[kani::proof]
fn endpoint() {
    let b = input::<u8>();
    kani::assume(b.len() == CAP);
    let r = b.as_ptr_range();
    assert!(r.start < r.end);
    // SAFETY: both pointers belong to the same slice, including its one-past end.
    assert_eq!(unsafe { r.end.offset_from(r.start) }, CAP as isize);
    assert_eq!(b.last(), Some(&b[CAP - 1]));
    kani::cover!(b[CAP - 1] == 42, "last byte");
}

#[kani::proof]
fn symbolic_extent() {
    let b = input::<u8>();
    let r = b.as_ptr_range();
    assert_eq!(r.start == r.end, b.is_empty(), "pointer extent");
    assert_eq!(b.iter().len(), b.len(), "iterator length");
}

#[kani::proof]
fn wrap_extent() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN);
    kani::cover!(!b.is_empty(), "nonempty");
    let r = b.as_ptr_range();
    assert_ne!(r.start, r.end, "nonempty pointer extent");
    assert!(b.iter().next().is_some(), "nonempty iterator");
}

#[kani::proof]
fn wrap_negative() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN);
    kani::cover!(!b.is_empty(), "nonempty");
    // Deliberately wrong for every nonempty slice.
    assert!(b.iter().next().is_none(), "unexpectedly empty iterator");
}

#[kani::proof]
fn small_negative() {
    let b = input::<u8>();
    kani::assume(b.len() == 8);
    assert!(b.iter().next().is_none(), "unexpectedly empty iterator");
}

#[kani::proof]
fn capped_extent() {
    let b = input::<u8>();
    kani::assume(b.len() <= CAP);
    let r = b.as_ptr_range();
    assert_eq!(r.start == r.end, b.is_empty(), "pointer extent");
    assert_eq!(b.iter().len(), b.len(), "iterator length");
    kani::cover!(b.len() == CAP, "cap");
}

// Safe pointer operation. For a live nonempty u8 slice the one-past
// address cannot equal the first element's address.
#[kani::proof]
fn wrapping_end() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN);
    let p = b.as_ptr();
    kani::cover!(!b.is_empty(), "nonempty");
    assert_ne!(p.wrapping_add(b.len()), p, "end distinct");
}

#[kani::proof]
fn wrapping_negative() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN);
    let p = b.as_ptr();
    kani::cover!(!b.is_empty(), "nonempty");
    assert_eq!(p.wrapping_add(b.len()), p, "wrong equality");
}

#[kani::proof]
fn before_wrap() {
    let b = input::<u8>();
    kani::assume(b.len() == SPAN - 1);
    let p = b.as_ptr();
    assert_ne!(p.wrapping_add(b.len()), p, "end distinct");
    kani::cover!(!b.is_empty(), "nonempty");
}

#[kani::proof]
fn capped_wrapping() {
    let b = input::<u8>();
    kani::assume(b.len() <= CAP);
    let p = b.as_ptr();
    assert_eq!(p.wrapping_add(b.len()) == p, b.is_empty());
    kani::cover!(b.len() == CAP, "cap");
}

#[kani::proof]
fn lookup() {
    let b = input::<u8>();
    let i: usize = kani::any();
    kani::assume(i < b.len());
    assert_eq!(b.get(i), Some(&b[i]));
}
