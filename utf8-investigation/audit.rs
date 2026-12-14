// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

extern crate kani;
use kani::arbitrary::{any_str_ref_unbounded as input, any_utf8_bytes_with_source as pair};

const CAP: usize = 1usize << (usize::BITS - 16 - 1);

#[kani::proof]
fn endpoint() {
    let s = input();
    kani::assume(s.len() == CAP);
    let b = s.as_bytes();
    kani::cover!(b[CAP - 1] == b'!', "final byte");
    let end = b.as_ptr_range().end;
    assert_eq!(unsafe { end.offset_from(b.as_ptr()) }, CAP as isize);
    assert_eq!(unsafe { *end.sub(1) }, b[CAP - 1]);
    assert_eq!(s.get(CAP..).unwrap().len(), 0);
}

#[kani::proof]
fn before_endpoint() {
    let s = input();
    kani::assume(s.len() == CAP - 1);
    let b = s.as_bytes();
    kani::cover!(b[CAP - 2] == b'!', "final byte");
    let end = b.as_ptr_range().end;
    assert_eq!(unsafe { end.offset_from(b.as_ptr()) }, (CAP - 1) as isize);
    assert_eq!(unsafe { *end.sub(1) }, b[CAP - 2]);
}

#[kani::proof]
fn separate() {
    let a = input();
    let b = input();
    kani::assume(!a.is_empty() && !b.is_empty());
    assert_ne!(a.as_ptr(), b.as_ptr());
    kani::cover!(
        a.len() == 1 && b.len() > 100_000 && a.as_bytes()[0] == 65 && b.as_bytes()[0] == 66,
        "independent"
    );
    kani::cover!(
        a.len() == b.len() && a.as_bytes()[0] == 65 && b.as_bytes()[0] == 65,
        "equal prefix"
    );
}

#[kani::proof]
fn public_read() {
    let s = input();
    kani::assume(!s.is_empty());
    let i: usize = kani::any();
    kani::assume(i < s.len());
    let b = s.as_bytes()[i];
    assert!(b <= 0xf4 && b != 0xc0 && b != 0xc1);
    kani::cover!(i > 100_000 && b == 0xf4, "long lead");
}

#[kani::proof]
fn cap_domain() {
    let s = input();
    assert!(s.len() <= CAP);
    kani::cover!(s.is_empty(), "empty");
    kani::cover!(s.len() == CAP, "cap");
    kani::cover!(
        s.len() == CAP
            && s.as_bytes()[CAP - 4] == 0xf0
            && s.as_bytes()[CAP - 3] == 0x9f
            && s.as_bytes()[CAP - 2] == 0xa6
            && s.as_bytes()[CAP - 1] == 0x80,
        "cap scalar"
    );
}

#[kani::proof]
fn pointer_order() {
    let s = input();
    kani::assume(s.len() == CAP);
    let r = s.as_bytes().as_ptr_range();
    assert!(r.start < r.end, "ordering of pointers within an allocation");
    kani::cover!(s.len() == CAP, "at limit");
}

// Compare the public string's metadata with CBMC's backing object, independently of the observer.
#[kani::proof]
fn allocation_extent() {
    let s = input();
    let n = s.len().max(1);
    let bytes = |size| std::ptr::slice_from_raw_parts(s.as_ptr(), size);
    assert!(kani::mem::is_inbounds(bytes(n)), "storage too short");
    assert!(!kani::mem::is_inbounds(bytes(n + 1)), "storage too long");
    kani::cover!(s.len() == 0, "empty allocation");
    kani::cover!(s.len() == CAP, "full allocation");
}

#[kani::proof]
fn invalid_lead() {
    let (src, out) = pair();
    kani::assume(src.len() == 2 && src[0] == 0xc0 && src[1] == 0x80);
    assert!(out[0] == 0 && out[1] == 0, "overlong retained");
    kani::cover!(src[0] == 0xc0, "overlong source");
}

#[kani::proof]
fn max_scalar() {
    let (src, out) = pair();
    kani::assume(
        src.len() == 4 && src[0] == 0xf4 && src[1] == 0x8f && src[2] == 0xbf && src[3] == 0xbf,
    );
    assert!(out[0] == 0xf4 && out[1] == 0x8f && out[2] == 0xbf && out[3] == 0xbf, "lost U+10FFFF");
    kani::cover!(src[0] == 0xf4, "maximum source");
}

#[kani::proof]
fn uninit_control() {
    let s = input();
    kani::assume(s.len() == 1 && s.as_bytes()[0] == 65);
    let p = unsafe { std::alloc::alloc(std::alloc::Layout::new::<u8>()) };
    kani::assume(!p.is_null());
    // Intentional UB to verify the detector remains active on unrelated storage.
    let _value = unsafe { p.read() };
}

#[kani::proof]
fn alias_control() {
    let a = input();
    kani::assume(!a.is_empty());
    let b = a;
    assert_ne!(a.as_ptr(), b.as_ptr(), "shared pointer");
}

// Constrain only the length, then let Rust validate the entire projected slice.
#[kani::proof]
#[kani::unwind(7)]
fn short_validity() {
    let (_, out) = pair();
    kani::assume(out.len() <= 5);
    assert!(std::str::from_utf8(out).is_ok(), "invalid UTF-8");
    kani::cover!(out.len() == 5 && out[1] == 0xf0, "four-byte suffix");
}

// Keep the same input domain as short_validity. ASCII NUL padding cannot
// complete a truncated scalar, so validation is equivalent on this fixed buffer.
#[kani::proof]
#[kani::unwind(6)]
fn padded_validity() {
    let (_, out) = pair();
    kani::assume(out.len() <= 5);
    let byte = |i: usize| if i < out.len() { out[i] } else { 0 };
    let bytes = [byte(0), byte(1), byte(2), byte(3), byte(4)];
    assert!(std::str::from_utf8(&bytes).is_ok(), "invalid UTF-8");
    kani::cover!(out.is_empty(), "empty");
    kani::cover!(out.len() == 1, "one");
    kani::cover!(out.len() == 2 && bytes[0] == 0xc2, "two");
    kani::cover!(out.len() == 3 && bytes[0] == 0xed, "three");
    kani::cover!(out.len() == 4 && bytes[0] == 0xf4, "four");
    kani::cover!(out.len() == 5 && bytes[1] == 0xf0, "four-byte suffix");
}

#[kani::proof]
fn suffix_control() {
    let s = input();
    if s.len() > 100_000 {
        assert_ne!(s.as_bytes()[s.len() - 1], b'!');
    }
}
