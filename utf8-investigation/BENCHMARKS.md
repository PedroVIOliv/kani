# AutoHarness with symbolic UTF-8 and a four-byte bound

**The useful case is a small number of reads anywhere in a long string.** Symbolic generation caught a bug gated on length above 100,000 in 3.92 seconds. The four-byte model cannot reach that branch. Both modes caught a UTF-8 boundary panic and verified eight other functions. Searching and scanning the whole input remained expensive.

## Results

Each cell gives **outcome · wall seconds · max RSS in MiB**. Pass applies within that mode's [input domain](SOUNDNESS.md) and the enabled verification checks. Bug means the expected failure site was observed. Timeout is inconclusive.

| [Function](bench.rs) | Operation | Symbolic | Bounded to 4 bytes |
|---|---|---:|---:|
| `suffix` | Reject final `!` only past 100,000 bytes | Bug · 3.92 · 181.0 | Pass · 4.05 · 302.0 |
| `split` | Slice through byte 1 of any nonempty string | Bug · 6.64 · 302.0 | Bug · 5.80 · 300.8 |
| `first` | First character via `char_indices().nth(1)` | Pass · 13.83 · 460.4 | Pass · 7.03 · 301.2 |
| `strip` | Strip `id=`, check remaining length and boundary | Pass · 8.46 · 303.2 | Pass · 9.30 · 304.5 |
| `edges` | `starts_with("é")` and `ends_with("!")` | Pass · 8.53 · 311.2 | Pass · 4.14 · 305.7 |
| `get_range` | Check `get(i..j)` against order and character boundaries | Pass · 10.53 · 358.1 | Pass · 4.09 · 301.8 |
| `read_one` | Exclude illegal bytes at one arbitrary offset | Pass · 7.71 · 182.1 | Pass · 8.57 · 304.4 |
| `read_two` | Two arbitrary offsets | Pass · 9.83 · 231.8 | Pass · 6.70 · 301.7 |
| `read_three` | Three arbitrary offsets | Pass · 9.95 · 349.8 | Pass · 6.59 · 303.6 |
| `two_strings` | Compare first scalars and leading bytes | Pass · 14.79 · 256.6 | Pass · 13.52 · 281.0 |
| `scan` | Sum `len_utf8()` over `chars()` | Timeout · 60.05 · 171.3* | Pass · 6.01 · 300.4 |
| `delimiter` | Check position returned by `find(':')` | Timeout · 60.01 · 303.4* | Pass · 18.71 · 1007.8 |

The `suffix` assertion fails on 100,000 ASCII letters followed by `!`. The bounded pass is correct for its declared domain. Both `split` failures reached `SliceIndex<str>`. The string `"é"` reproduces the panic. The [standalone replay tests](probe.rs) include both examples.

These are single observations on arm64 macOS with the Kani 0.68.0 development snapshot at `2ab619d52` plus [the symbolic UTF-8 changes](README.md), pinned nightly and stock CBMC 6.11.0. Each invocation selected one function. Both used unwind 6, the default solver, unwinding assertions and a 60-second external wall limit. Wall time includes compilation. The delimiter measurements overlapped separate selection tests. Small timing differences carry little weight.

\* RSS is the maximum reported by `wait4` for the Kani command, not total concurrent memory. When the process group is killed, child usage may be missing. Do not use the two timeout RSS values to estimate peak solver memory.

## Why a full scan is different

One ASCII byte can cost one loop iteration. The iterator also needs to observe the end. A bound sufficient for four bytes can therefore fail on a six-byte input. The same `scan` body was used in all four controls.

| Input | Unwind | Result | Wall s | Max RSS MiB |
|---|---:|---|---:|---:|
| Symbolic AutoHarness | 2 | Unwinding assertion in `scan` | 6.16 | 334.9 |
| Symbolic AutoHarness | 3 | Unwinding assertion in `scan` | 9.72 | 504.9 |
| Literal `"abcdef"` | 6 | Unwinding assertion in `scan` | 0.60 | 124.0 |
| Literal `"abcdef"` | 7 | Pass | 0.59 | 123.7 |

This establishes that unwind 6 is insufficient for `scan` even if the solver gets more time. It does not identify which phase consumed the 60 seconds. The `find` timeout also gives no verdict. Retain bounded generation for short exhaustive scans or use a separate argument about the loop. Disabling unwinding assertions would weaken the check.

## Reproduce

With the [branch build](README.md), run from the repository root.

```sh
export KANI="$PWD/scripts/kani"
python3 -B utf8-investigation/study.py bench
python3 -B utf8-investigation/study.py scan
```

[study.py](study.py) passes `-Z symbolic-utf8` or `--bounded-arguments --string-bound 4` to the same AutoHarness command. Use `bench --filter '^(edges|get_range|delimiter)_'` for just the three extensions. Each `target/utf8-study-{bench,scan}/results.csv` records status, exit code, wall and verification time, RSS and cover counts. The accompanying logs start with the exact command. Reruns append rows and replace logs. The runner records expected failures and timeouts without failing the batch.
