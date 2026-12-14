# What symbolic UTF-8 generation covers

The [prototype](../library/kani/src/arbitrary.rs) models the **contents and length of a fresh, immutable `&str`**. Each call chooses a byte length `n` from zero through CBMC's maximum allocation, inclusive, and assumes successful allocation. For each such length every valid UTF-8 byte sequence has a preimage. This is a claim about the generator under the assumptions below. It gives no guarantee that a consuming program can be fully unwound or solved.

## Why the conversion is valid

For an arbitrary byte array `r` of length `n`, keep `r[i]` if a complete valid scalar encoding covers `i`. Otherwise emit ASCII NUL. There are 1 + 2 + 3 + 4 possible placements in the seven-byte window centered on `i`. Candidates must fit entirely in the array.

- ASCII occupies one byte. Longer sequences start with C2–DF, E0–EF or F0–F4, followed by one, two or three continuation bytes in 80–BF. The second byte must be A0–BF after E0, 80–9F after ED, 90–BF after F0 and 80–8F after F4. These restrictions exclude overlong encodings, surrogates and values above U+10FFFF.
- Distinct accepted intervals are disjoint. A lead fixes the width, and an interior continuation cannot start another scalar. All bytes of any accepted interval survive together. Every gap consists of valid one-byte NULs. The empty output is valid too.
- Every valid string is a fixed point. Choosing its bytes as the unconstrained source reproduces it exactly, including embedded NULs. No claim about uniform sampling is necessary.

The safety boundary is `from_utf8_unchecked`. The research observer returns **bytes** before conversion so a faulty projection can be tested without assuming its result is already a valid Rust string.

## Lowering and assumptions

| Review point | Finding |
|---|---|
| Storage | `utf8_storage` checks the Rust size limit, allocates and zeroes `max(n, 1)` bytes, excludes null, then creates the mutable slice. Zero length skips the hook. The nonempty path writes the full projection before exposing the shared reference. The allocation is deliberately leaked. |
| Length and freshness | The hook saves the length once in a fresh unsigned pointer-width local. The symbolic array type serializes that symbol as its size. The cap assumption precedes the raw array declaration. The raw local has no initializer. The optional observer copies that same raw value into distinct storage. The native SSA dump showed separate updates to the two zeroed allocations. |
| Index type | The comprehension contains a tuple with one fresh signed pointer-width symbol and a byte-valued body. The binder has no executable declaration. CBMC defaults an unannotated array's index to signed `c_index_type()`. This matches the binder independently of the unsigned **size**. CBMC's SAT array solver substitutes the observed index with `replace_expr`, which requires matching types. |
| Bounds | For a negative displacement `d` require `i >= -d`, otherwise require `i < n - d`. Each lookup also checks `0 <= i < n` and substitutes index zero on failure. The separate fit test prevents a clamped read from completing a truncated candidate. With `1 <= n <= cap` and displacements from −3 to 3, the signed length conversion, subtraction and selected index sums fit. |
| AutoHarness | Classification and MIR generation call the same resolver. It requires the flag, available allocation model and a direct shared reference to `str`. The return pointee and shared mutability must agree. The actual library signature returns `&'static str`, which can be shortened to the caller's lifetime. The resolver ignores region identity and depends on that signature remaining valid. |

CBMC 6.11.0 source for review includes [array index fallback](https://github.com/diffblue/cbmc/blob/cbmc-6.11.0/src/util/std_types.cpp), [signed index definition](https://github.com/diffblue/cbmc/blob/cbmc-6.11.0/src/util/c_types.cpp), [comprehension instantiation](https://github.com/diffblue/cbmc/blob/cbmc-6.11.0/src/solvers/flattening/arrays.cpp#L818-L840), [replacement precondition](https://github.com/diffblue/cbmc/blob/cbmc-6.11.0/src/util/replace_expr.cpp) and [allocation limit](https://github.com/diffblue/cbmc/blob/cbmc-6.11.0/src/util/config.cpp#L1692-L1703). This audit relies on correct GOTO, SSA and solver semantics. The generic Kani expression substitution routine also visits the binder and does not rename bound variables to avoid capture. This hook constructs a fresh binder directly. Revisit substitution before reusing the binding for arbitrary rewrites.

## Domain limits

With pointer width `W` and `B` object bits, the cap is `2^(W − B − 1)` bytes. The default 64-bit Kani configuration uses 16 object bits, giving **2⁴⁷ bytes**. At 12 and 20 bits it gives 2⁵¹ and 2⁴³. The exact cap is one past the largest positive signed offset. Last-byte access, end-pointer subtraction, ordering and the empty suffix at the cap passed the targeted checks. These checks do not generalize to all pointer operations. [cap.c](cap.c) also verified CBMC's 32-bit configurations, including 2¹⁵ at 16 object bits. Kani's `check_target` accepts only 64-bit x86 and Arm targets here. The Rust runs were on arm64 macOS.

Independent arguments can have equal contents but cannot represent two views into the same backing allocation. For example, pointer inequality for two nonempty generated strings passes, yet fails when the same string is passed twice. Model aliasing explicitly in a handwritten harness. The driver's “all possible inputs” wording needs qualification before upstream use. Excluded cases include allocation failure, arbitrary provenance or alignment, mutable or owned strings, nested inputs, raw pointers, other encodings, no-alloc configurations and general concrete playback.

## Evidence and reproduction

Use [the branch build](README.md) from the repository root. The study writes logs under `target/`. The study runner appends CSV rows and replaces same-name logs. Inspect the indicated failures as controls.

```sh
export KANI="$PWD/scripts/kani"
mkdir -p target/utf8-proofs
cp utf8-investigation/probe.rs target/utf8-proofs/
(
  cd target/utf8-proofs || exit 1
  for proof in length projection_rule preserve validate_byte; do
    "$KANI" -Z symbolic-utf8 --solver minisat --exact --harness "experiment::$proof" probe.rs || exit 1
  done
  "$KANI" -Z symbolic-utf8 --solver cadical --exact --harness experiment::reference probe.rs
)
python3 -B utf8-investigation/study.py audit
cargo test --locked -p cprover_bindings -p kani_metadata -p kani-driver -p kani-compiler
```

- [Byte proofs](probe.rs) compare the projected byte at an arbitrary index with a separately written classifier, check each byte of a symbolic Rust `char` encoding survives and check an arbitrary output byte belongs to a valid scalar. All three passed after the storage change, with all six requested covers. The independent `reference` check compared the classifier to ten Rust `from_utf8` calls on arbitrary windows.
- [Audit](audit.rs) recorded 25 successes, five intended failures and one timeout. Direct `from_utf8(out)` for lengths 0–5 reached the 60-second limit. `padded_validity` copies every byte at constant indices and pads to five with NULs. This preserves validity in both directions because NUL cannot supply a continuation. Rust verified this equivalent check in 6.59 s with 6/6 length covers and unwinding assertions enabled. This finite check complements the arbitrary-index argument.
- CaDiCaL, MiniSat and Z3 each caught the long suffix failure. Public reads passed with sanity, pointer, valid-value and uninitialized-memory checks in separate runs. A deliberately uninitialized read and the shared-pointer control failed as expected. The backing object extent matched `max(n, 1)` with both extremes reachable.
- In a separate local experiment, mutation checks detected all three faults at the intended assertions, covering an overlong lead, lost U+10FFFF and a shortened public length. Locked tests passed 325 unit tests and two doctests with one doctest ignored.

For independent width and [selection controls](selection.rs), run the following. The last two commands intentionally fail the four-byte assertions. Without flags neither direct argument is eligible. Symbolic generation selects named and static references. With both flags the mixed function also fails its string assertion and retains a bounded caveat for `&CStr`. Mutable and nested inputs remain skipped.

```sh
for width in 32 64; do
  for bits in 12 16 20; do
    cbmc --"$width" --object-bits "$bits" -DBITS="$bits" -DWIDTH="$width" utf8-investigation/cap.c
  done
done
mkdir -p target/utf8-selection
cp utf8-investigation/selection.rs target/utf8-selection/
cd target/utf8-selection
"$KANI" autoharness -Z autoharness --jobs 1 selection.rs
"$KANI" autoharness -Z autoharness -Z symbolic-utf8 --jobs 1 selection.rs
"$KANI" autoharness -Z autoharness -Z symbolic-utf8 --bounded-arguments --string-bound 4 --jobs 1 selection.rs
```
