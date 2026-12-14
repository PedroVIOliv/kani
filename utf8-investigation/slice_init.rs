// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// A one-byte slice rules out both the empty case and large pointer offsets.
#[kani::proof]
fn read_one() {
    let b = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    kani::assume(b.len() == 1);
    kani::cover!(b[0] == b'!', "nonzero byte");
}
