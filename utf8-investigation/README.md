# Generating symbolic UTF-8 for Kani

This branch explores [Kani #4890](https://github.com/model-checking/kani/issues/4890). The goal is to verify functions taking an immutable `&str` without choosing a small maximum string length in advance. The experimental `-Z symbolic-utf8` flag enables the same generator in handwritten proofs and AutoHarness.

Consider a function that reads one byte, but only on a very long input.

```rust
pub fn long_only(s: &str) {
    if s.len() > 100_000 {
        assert!(s.as_bytes()[s.len() - 1] != b'!');
    }
}
```

A four-byte bound excludes the entire branch. Symbolic generation finds the failing assertion. One concrete witness is 100,000 ASCII letters followed by `!`.

## Try the prototype

Use the repository's [development setup](../CONTRIBUTING.md). Build from this branch and run the following from the repository root. The last command should report the assertion failure above.

```sh
cargo build-dev
export KANI="$PWD/scripts/kani"
mkdir -p target/utf8-demo
cp tests/kani/Str/symbolic_utf8.rs utf8-investigation/automatic.rs target/utf8-demo/
cd target/utf8-demo
"$KANI" -Z symbolic-utf8 symbolic_utf8.rs
"$KANI" autoharness -Z autoharness --bounded-arguments --string-bound 4 --include-pattern long_only automatic.rs
"$KANI" autoharness -Z autoharness -Z symbolic-utf8 --include-pattern long_only automatic.rs
```

In a [handwritten proof](../tests/kani/Str/symbolic_utf8.rs), call `kani::arbitrary::any_str_ref_unbounded()`. The [library](../library/kani/src/arbitrary.rs) allocates initialized storage. The [compiler hook](../kani-compiler/src/codegen_cprover_gotoc/overrides/hooks/utf8.rs) builds a CBMC array comprehension over fresh symbolic bytes. It keeps complete UTF-8 scalar encodings and fills the gaps with ASCII NUL. Every valid string survives unchanged. The expression for one byte uses at most seven positions, so generating the input requires no length-sized validation loop.

**What a proof covers.** Each input has fresh storage. Two inputs can have equal contents but cannot share a backing allocation. The maximum length is CBMC's configured allocation limit, 2⁴⁷ bytes on the tested 64-bit configuration with 16 object bits. Full scans still require sufficient loop unwinding. This prototype covers direct shared strings with allocation support. Concrete playback is rejected with the flag enabled.

- [Soundness argument and byte-level proofs](SOUNDNESS.md) explain the conversion and the limits of the evidence.
- [AutoHarness benchmarks](BENCHMARKS.md) compare symbolic generation with a four-byte bound. Two full scans timed out.
- [Direct byte-slice comparison](COMPARISON.md) records 72 trials. Median wall time for symbolic strings was 2.29–4.60× that of byte slices with the same length cap, depending on the workload.

## Three findings in unmodified Kani

These are separate baseline findings, reproduced on `2ab619d52` with CBMC 6.11.0 on arm64 macOS. The branch implements the string experiment and leaves the existing slice models unchanged. The observations are specific to this revision. The underlying causes still need investigation.

Build an unmodified checkout of `2ab619d52` with `cargo build-dev` and set `CLEAN_KANI` to the absolute path of that checkout's `scripts/kani`. From the root of this branch, prepare a scratch directory.

```sh
mkdir -p target/utf8-baseline
cp utf8-investigation/slice_*.rs target/utf8-baseline/
cd target/utf8-baseline
```

### 1. AutoHarness reports unrestricted inputs for bounded byte slices

[Selection probes](slice_selection.rs) assert that the length is at most 16. Default AutoHarness reported “all possible inputs” and verified the assertion for `&[u8]`, `&'static [u8]` and `&mut [u8]`. The generated calls used `any_slice_ref::<u8, 16>`. Native Rust panicked at 17 bytes. The `Vec<u8>` control used the unbounded generator and correctly failed the assertion.

```sh
"$CLEAN_KANI" autoharness -Z autoharness --include-pattern shared --keep-temps --verbose slice_selection.rs
rustc --test slice_selection.rs -o selection && ./selection
```

The reported domain should match the generator actually called. [Call-site evidence](COMPARISON.md#what-autoharness-selected) explains why the timings use direct calls.

### 2. A false pointer equality verifies outside the allocation domain

For a live 16 MiB byte slice, `p.wrapping_add(b.len())` should differ from `p = b.as_ptr()`. The [replay](slice_replay.rs) verified equality with 40 object bits and rejected it with 39. The corresponding allocation limits are 8 MiB and 16 MiB. Both length covers were reached. Native Rust confirmed distinct pointers.

```sh
rustc --test slice_replay.rs -o replay && ./replay
"$CLEAN_KANI" slice_replay.rs --exact --harness wrong_end -Z unstable-options --cbmc-args --object-bits 40
"$CLEAN_KANI" slice_replay.rs --exact --harness wrong_end -Z unstable-options --cbmc-args --object-bits 39
```

CaDiCaL and MiniSAT agreed. A zeroed vector with symbolic length reproduced the effect, even with initialization checks enabled. A literal-length vector did not. The [width controls](COMPARISON.md#replay-at-a-native-allocation-size) show an interaction with the backend model. They leave open where a fix belongs. The string generator explicitly constrains the domain.

### 3. The unbounded slice generator trips initialization checks

The [one-byte reproducer](slice_init.rs) generates a slice, assumes length one and covers a nonzero first byte. The cover succeeds. Kani reports two uninitialized reads, one in `slice::from_raw_parts` and one at `b[0]`. There is no deliberately failing assertion in this probe.

```sh
"$CLEAN_KANI" slice_init.rs -Z uninit-checks
```

The byte generator uses `alloc`. All bit patterns are valid for `u8`, but the instrumentation still tracks initialization. The string experiment starts from zeroed storage and writes independently generated contents. Its [load control](COMPARISON.md#matched-workloads) still reaches a nonzero byte without these diagnostics.

## Open design questions

Before upstream integration, decide how to describe fresh storage and the length limit in verification summaries, how to handle playback, and where to keep the research-only byte observer. The full Kani regression suite and broader validation with the flag disabled remain outstanding.
