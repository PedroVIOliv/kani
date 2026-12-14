// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Hold the allocation and code fixed. Only CBMC's --object-bits changes.
const LEN: usize = 1 << 24;

fn same_end(b: &[u8]) -> bool {
    b.as_ptr().wrapping_add(b.len()) == b.as_ptr()
}

#[cfg(kani)]
#[kani::proof]
fn wrong_end() {
    let b = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    kani::assume(b.len() == LEN);
    kani::cover!(b.len() == LEN, "16 MiB reachable");
    assert!(same_end(b), "wrong end equality");
}

#[cfg(kani)]
#[kani::proof]
fn right_end() {
    let b = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    kani::assume(b.len() == LEN);
    kani::cover!(b.len() == LEN, "16 MiB reachable");
    assert!(!same_end(b), "end must differ");
}

#[test]
fn native_end() {
    let b = vec![0u8; LEN];
    assert!(!same_end(&b));
    assert_eq!(b.as_ptr_range().end, b.as_ptr().wrapping_add(b.len()));
}

// No slice generator involved. Check the same expression on initialized memory.
#[cfg(kani)]
#[kani::proof]
fn initialized() {
    let b = vec![0u8; LEN];
    kani::cover!(b.len() == LEN, "initialized 16 MiB");
    assert!(same_end(&b), "wrong end equality");
}

// Keep the length symbolic through allocation as in the slice generator.
#[cfg(kani)]
#[kani::proof]
fn initialized_symbolic() {
    let len: usize = kani::any();
    kani::assume(len <= isize::MAX as usize);
    let b = vec![0u8; len];
    kani::assume(b.len() == LEN);
    kani::cover!(b.len() == LEN, "initialized symbolic 16 MiB");
    assert!(same_end(&b), "wrong end equality");
}
