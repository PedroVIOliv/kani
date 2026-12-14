# Symbolic UTF-8 and unbounded byte slices

**For code that accepts arbitrary bytes, the byte generator costs less.** On eight byte workloads, symbolic `&str` took **2.29–4.60×** the median wall time of a byte slice with the same length limit. Both found the long-suffix bug. The extra work buys a valid UTF-8 input for APIs requiring `&str`. Arbitrary bytes alone cannot satisfy that contract.

[Three baseline findings](README.md#three-findings-in-unmodified-kani) affect this comparison. AutoHarness silently used at most 16 bytes for the slice arguments we tried. Calling the unbounded generator directly reached lengths beyond CBMC's allocation domain, where even a false pointer equality could verify. Initialization checks also flagged reads from a [one-byte slice](slice_init.rs). The string prototype limits lengths to the allocation domain and initializes storage before creating a reference.

## Matched workloads

[head.py](head.py) calls each generator directly and runs the same [byte operations](head.rs). The three modes differ in their input domains.

| Mode | Generator and restrictions |
|---|---|
| Raw | `kani::arbitrary::any_slice_ref_unbounded::<u8>()` admits lengths through `isize::MAX`. |
| Capped | Same call, then `kani::assume(b.len() <= 1usize << 47)`. Arbitrary byte contents remain possible. |
| UTF-8 | `kani::arbitrary::any_str_ref_unbounded()` with `-Z symbolic-utf8`, viewed via `as_bytes()`. Valid UTF-8 through the configured allocation limit, here 2⁴⁷ bytes. |

All three trials per cell agreed on the exact failed checks. “Pass” refers to the modeled domain and enabled checks. An intended failure means the harness deliberately asserts a false property.

| Workload | Raw | Capped | UTF-8 |
|---|---|---|---|
| `suffix` rejects final `!` above 100,000 bytes | Intended failure | Intended failure | Intended failure |
| `lookup` compares `get(i)` with indexing | Equality failed | Pass | Pass |
| `three` forbids ordered bytes `a`, `b`, `c` | Intended failure | Intended failure | Intended failure |
| `subrange` checks range, length and final byte | Offset check and final-byte equality failed | Pass | Pass |
| `prefix` checks stripping `id=` | Pass | Pass | Pass |
| `scan` counts `!` bytes | Offset and unwind checks failed | Unwind check failed | Unwind check failed |
| `extent` checks end pointer and iterator length | Offset check failed | Pass | Pass |
| `load` forbids first byte `!` with initialization checks | Intended failure + 2 initialization failures | Intended failure + 2 initialization failures | Intended failure only |

The raw `lookup` failure was an equality assertion alone. The offset diagnostic appeared in three other workloads. The cap removed both kinds of discrepancy here. These observations do not identify the internal cause of every failing check. A full scan still needs enough loop unwinding.

Only `load` enabled `-Z uninit-checks`. Both byte modes reported uninitialized reads at `slice::from_raw_parts` and `b[0]`. The [byte generator](../library/kani/src/arbitrary.rs) uses `alloc` and the validity hook imposes no bit-pattern restriction on `u8`. The [prototype](../library/kani/src/arbitrary.rs) uses `alloc_zeroed` before constructing a reference, then writes the projection of an independent symbolic array. The failing `!` assertion confirms the resulting first byte can be nonzero.

## Cost across 72 runs

Each cell shows the median and observed range of three runs. [Trial data](head-results.csv) include Kani's reported verification time. The ratios above divide each workload's UTF-8 wall median by its capped median. This comparison includes initialization, projection and differences in the checks reached. It does not isolate the cost of the projection alone.

### Wall seconds including compilation

| Workload | Raw | Capped | UTF-8 |
|---|---:|---:|---:|
| `suffix` | 1.02 (0.97–1.36) | 0.97 (0.97–1.03) | 3.76 (3.67–3.87) |
| `lookup` | 1.03 (1.03–1.08) | 1.03 (1.02–1.07) | 4.74 (4.52–4.84) |
| `three` | 1.13 (1.08–1.47) | 1.13 (1.09–1.28) | 5.06 (5.06–5.15) |
| `subrange` | 1.45 (1.35–1.62) | 1.73 (1.69–1.73) | 5.60 (5.39–5.64) |
| `prefix` | 1.14 (1.13–1.18) | 1.17 (1.13–1.18) | 3.50 (3.39–3.56) |
| `scan` | 1.30 (1.25–1.34) | 1.24 (1.19–1.30) | 4.57 (4.42–4.59) |
| `extent` | 1.19 (1.13–1.20) | 1.14 (1.13–1.19) | 3.03 (2.92–3.03) |
| `load` | 1.67 (1.66–1.71) | 1.67 (1.62–1.67) | 3.83 (3.76–3.99) |

### Maximum resident memory in MiB

| Workload | Raw | Capped | UTF-8 |
|---|---:|---:|---:|
| `suffix` | 176.9 (176.2–178.2) | 177.0 (176.2–177.5) | 181.6 (181.3–182.2) |
| `lookup` | 179.1 (179.1–179.5) | 178.4 (178.1–178.7) | 200.0 (193.4–218.1) |
| `three` | 178.5 (177.6–178.5) | 178.5 (177.8–178.7) | 283.3 (279.9–285.4) |
| `subrange` | 179.1 (178.8–179.4) | 178.3 (178.0–179.9) | 268.8 (265.4–280.8) |
| `prefix` | 178.1 (177.9–178.5) | 178.6 (178.2–179.9) | 184.0 (183.1–184.4) |
| `scan` | 176.7 (176.4–176.9) | 178.0 (176.8–178.9) | 231.2 (225.6–242.9) |
| `extent` | 177.4 (177.2–178.6) | 177.0 (176.5–178.4) | 183.2 (182.3–184.0) |
| `load` | 198.9 (198.5–201.9) | 200.5 (199.7–202.4) | 204.8 (204.3–206.2) |

[study.py](study.py) records `wait4` maximum RSS for the command. This metric does not sum concurrent processes. All timings used the same [prototype build](README.md) on arm64 macOS, Kani 0.68.0 at `2ab619d52` plus the patch, CBMC 6.11.0, default solver, 16 object bits, unwind 6 and a 60-second external limit. The feature was off for both byte modes. The runner alternated the order of the byte modes around UTF-8. No run timed out. Three trials give a local comparison with limited precision.

## Why the length limit matters

The remaining controls used **clean Kani at `2ab619d52`**. With 64-bit pointers and `B` object bits, the [allocation limit](SOUNDNESS.md) is `2^(64 − B − 1)` bytes. The offset field has `64 − B` bits, so a full offset period is twice that limit.

At 16 object bits, [slice_cap.rs](slice_cap.rs) reached all seven lengths around 2⁴⁷, 2⁴⁸ and `isize::MAX`. The exact cap passed last-byte and end-pointer checks. Even a distance check one byte above the cap passed. At 2⁴⁸ the checked end-pointer path failed Kani's offset guard, while safe `p.wrapping_add(b.len()) == p` **verified for a nonempty slice**. The opposite assertion failed. One byte below that period the pointers differed. Restricting length to the cap verified that equality holds exactly for an empty slice, with the cap reachable.

### Replay at a native allocation size

[slice_replay.rs](slice_replay.rs) holds the length at 16 MiB (2²⁴ bytes). Native Rust confirmed distinct pointers and agreement with `as_ptr_range().end`. The table shows whether Kani verified the deliberately wrong equality. CaDiCaL and MiniSAT agreed in every cell. The complementary generated-slice assertion always gave the opposite verdict.

| Object bits | Offset bits | Allocation limit | Generated slice | Zeroed Vec, symbolic length | Zeroed Vec, literal length |
|---:|---:|---:|---|---|---|
| 16 | 48 | 2⁴⁷ bytes | Rejected | Rejected | Rejected |
| 39 | 25 | 16 MiB | Rejected | Rejected | Rejected |
| 40 | 24 | 8 MiB | **Verified** | **Verified** | Rejected |
| 41 | 23 | 4 MiB | **Verified** | **Verified** | Rejected |

The symbolic vector uses `vec![0u8; len]` and constrains the resulting length to 16 MiB. It reproduced the flip without the slice generator. Repeating it with `-Z uninit-checks` on CaDiCaL at 16 and 40 object bits gave the same results with no initialization diagnostics. All [32 matrix runs and two instrumented runs](replay-results.csv) hit their length covers.

The discrepancy tracks the offset width for symbolic lengths and occurs outside the configured allocation domain. The literal-length result shows why a constant alone can miss it. These controls do not establish which lowering or simplification causes the difference. Keep the allocation limit explicit when reporting what a proof covers.

## What AutoHarness selected

Each [selection probe](slice_selection.rs) asserted `len() <= 16`. Clean AutoHarness printed “all possible inputs” for all four. I matched the calls in the generated GOTO harness to the corresponding pretty-name maps.

| Function | Argument | Generator called | Result |
|---|---|---|---|
| `shared` | `&[u8]` | `kani::any_slice_ref::<u8, 16>` | Pass |
| `permanent` | `&'static [u8]` | `kani::any_slice_ref::<u8, 16>` | Pass |
| `exclusive` | `&mut [u8]` | `kani::any_slice_ref::<u8, 16>` | Pass |
| `owned` | `Vec<u8>` | `kani::arbitrary::any_vec_unbounded::<u8>` | Failed at “vec bound” |

Native `shared` panicked on 17 bytes. The bounded slice selection also explains why the AutoHarness suffix control passed while the direct generator found a counterexample. The 19 preliminary AutoHarness runs are excluded from the timing tables. The [eligibility check](../kani-compiler/src/kani_middle/codegen_units.rs) and [generator selection](../kani-compiler/src/kani_middle/transform/automatic.rs) are separate. The latter requires an exact return-type match before using an unbounded model. The observed call sites establish the fallback, without diagnosing why it occurred.

## Reproduction

Run the direct trials once in a fresh results directory from the repository root. The runner appends rows and replaces logs, so this command skips an existing CSV.

```sh
export KANI="$PWD/scripts/kani"
test -f target/utf8-head-direct/results.csv || python3 -B utf8-investigation/head.py --repeats 3
```

For the controls, use an unpatched build of the same revision. The following examples run independently in a scratch directory. Some commands intentionally return failure.

```sh
clean="${CLEAN_KANI:?Set CLEAN_KANI to the absolute path of the clean scripts/kani}"
scratch=$(mktemp -d "$PWD/target/utf8-controls.XXXXXX")
cp utf8-investigation/slice_{cap,replay,selection}.rs "$scratch/"
cd "$scratch"
rustc --test slice_replay.rs -o replay && ./replay
rustc --test slice_selection.rs -o selection && ./selection
"$clean" autoharness -Z autoharness --include-pattern shared --keep-temps --verbose slice_selection.rs
goto-instrument --show-goto-functions slice_selection_*_autoharness.out
"$clean" slice_cap.rs --exact --harness capped_wrapping
"$clean" slice_replay.rs --exact --harness initialized_symbolic --solver cadical \
  -Z unstable-options --cbmc-args --object-bits 40
```

For the matrix, substitute `wrong_end`, `right_end`, `initialized` and `initialized_symbolic`, both solvers and the four widths above. Put `-Z uninit-checks` before `--cbmc-args` for the two extra controls. Inspect one AutoHarness function per scratch directory and resolve its call using the matching `.pretty_name_map.json`. The direct runner writes logs under `target/utf8-head-direct/`.
