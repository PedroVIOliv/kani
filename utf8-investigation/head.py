# Copyright Kani Contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Same byte workloads for unbounded &[u8] and symbolic &str."""
import argparse
import re

from study import FLAG, HERE, TARGET, measure

CASES = ['suffix', 'lookup', 'three', 'subrange', 'prefix', 'scan', 'extent']


def harness(case, variant):
    generator = ('any_str_ref_unbounded' if variant == 'str'
                 else 'any_slice_ref_unbounded::<u8>')
    arguments = {'lookup': 1, 'subrange': 2, 'three': 3}.get(case, 0)
    return f"""
#[kani::proof]
fn direct() {{
    let s = kani::arbitrary::{generator}();
    {case}(s{', kani::any()' * arguments});
}}
"""


def run(args):
    directory = TARGET / ('utf8-head-bench' if args.auto else 'utf8-head-direct')
    directory.mkdir(exist_ok=True)
    original = (HERE / 'head.rs').read_text()
    for trial in range(1, args.repeats + 1):
        for idx, case in enumerate(CASES + ['load']):
            variants = ['raw', 'str']
            if not args.auto or case in ('extent', 'scan', 'subrange'):
                variants.append('cap')
            if (idx + trial) % 2 == 0:
                variants.reverse()
            for variant in variants:
                tag = f'{case}_{variant}_{trial}'
                if not re.search(args.filter, tag):
                    continue
                flags = []
                source = original
                if variant == 'str':
                    source = source.replace('s: &[u8]', 's: &str').replace('let b = s;', 'let b = s.as_bytes();')
                    flags = FLAG
                elif variant == 'cap':
                    source = source.replace('let b = s;', 'let b = s; kani::assume(b.len() <= 1usize << 47);')
                if case == 'load':
                    flags = flags + ['-Z', 'uninit-checks']
                if args.auto:
                    command = ['autoharness', '-Z', 'autoharness', *flags, '--include-pattern', case]
                else:
                    source += harness(case, variant)
                    command = [*flags, '--exact', '--harness', 'direct']
                (directory / 'head.rs').write_text(source)
                measure(directory, tag, [*command, '--default-unwind', '6', 'head.rs'], args.limit)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--auto', action='store_true', help='Check AutoHarness selection separately')
    parser.add_argument('--filter', default='.')
    parser.add_argument('--repeats', type=int, default=1)
    parser.add_argument('--limit', type=int, default=60)
    run(parser.parse_args())
