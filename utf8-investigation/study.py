# Copyright Kani Contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Run isolated native experiments, retaining command lines and unfiltered output."""
import argparse
import csv
import os
from pathlib import Path
import re
import shlex
import signal
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
TARGET = HERE.parent / 'target'
KANI = Path(os.environ.get('KANI', HERE.parent / 'scripts/kani')).resolve()
FLAG = ['-Z', 'symbolic-utf8']
EXTRA = ['-Z', 'unstable-options']


def measure(directory, tag, args, limit):
    log = directory / (tag + '.log')
    cmd = [str(KANI), *args]
    start = time.monotonic()
    timeout = False
    with log.open('w') as out:
        print(shlex.join(cmd), file=out, flush=True)
        proc = subprocess.Popen(cmd, stdout=out, stderr=subprocess.STDOUT, cwd=directory,
                                start_new_session=True)
        try:
            while True:
                pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
                if pid:
                    break
                if time.monotonic() - start > limit:
                    timeout = True
                    os.killpg(proc.pid, signal.SIGKILL)
                    _, status, usage = os.wait4(proc.pid, 0)
                    break
                time.sleep(0.05)
        except BaseException:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()
            raise
        proc.returncode = os.waitstatus_to_exitcode(status)
    wall = time.monotonic() - start
    text = log.read_text(errors='replace')
    rss = usage.ru_maxrss / (1024**2 if sys.platform == 'darwin' else 1024)
    seconds = re.search(r'Verification Time: ([\d.]+)s', text)
    covers = re.search(r'(\d+) of (\d+) cover properties satisfied', text)
    result = 'error'
    if timeout:
        result = 'timeout'
    elif 'VERIFICATION:- SUCCESSFUL' in text and proc.returncode == 0:
        result = 'pass'
        if covers and covers[1] != covers[2]:
            result = 'missed-cover'
    elif 'VERIFICATION:- FAILED' in text and proc.returncode != 0:
        result = 'failed'
    row = [tag, result, proc.returncode, f'{wall:.2f}', seconds[1] if seconds else '',
           f'{rss:.1f}', '/'.join(covers.groups()) if covers else '']
    path = directory / 'results.csv'
    new = not path.exists()
    with path.open('a') as output:
        writer = csv.writer(output, lineterminator='\n')
        if new:
            writer.writerow(['case','result','exit','wall_s','verification_s','maxrss_MiB','covers'])
        writer.writerow(row)
    print(*row, flush=True)


def audit():
    yield 'allocation_extent', 'mem', ['-Z', 'mem-predicates'], 16
    yield 'uninit_control', 'uninit', ['-Z', 'uninit-checks'], 16
    yield 'alias_control', 'base', [], 16
    for name in ['invalid_lead', 'max_scalar', 'short_validity', 'padded_validity']:
        yield name, 'base', [], 16
    for solver in ['cadical', 'minisat', 'z3']:
        yield 'suffix_control', solver, ['--solver', solver], 16
    for solver in ['minisat', 'z3']:
        yield 'public_read', solver, ['--solver', solver], 16
    for name, flags in [
        ('sanity', EXTRA + ['--run-sanity-checks']),
        ('uninit', ['-Z', 'uninit-checks']),
        ('valid', ['-Z', 'valid-value-checks']),
        ('pointer', EXTRA + ['--extra-pointer-checks']),
    ]:
        yield 'public_read', name, flags, 16
    for bits in [16, 20, 12]:
        flags = EXTRA + ['--cbmc-args', '--object-bits', str(bits)]
        for case in ['pointer_order', 'cap_domain', 'endpoint', 'before_endpoint']:
            yield case, str(bits), flags, bits
    yield 'endpoint', 'extra', EXTRA + ['--extra-pointer-checks'], 16
    for case in ['separate', 'public_read']:
        yield case, 'base', [], 16


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=['audit', 'bench', 'scan'])
    parser.add_argument('--filter', default='.')
    parser.add_argument('--limit', type=int, default=60)
    args = parser.parse_args()
    directory = TARGET / ('utf8-study-' + args.suite)
    directory.mkdir(exist_ok=True, parents=True)
    if args.suite == 'scan':
        source = (HERE / 'bench.rs').read_text()
        (directory / 'bench.rs').write_text(source)
        (directory / 'witness.rs').write_text(source + """
#[kani::proof]
fn six_ascii() {
    scan("abcdef");
}
""")
        for bound in [2, 3, 6, 7]:
            if bound < 6:
                tag = f'scan_symbolic_u{bound}'
                command = ['autoharness', '-Z', 'autoharness', *FLAG,
                           '--include-pattern', 'scan', 'bench.rs']
            else:
                tag = f'six_ascii_u{bound}'
                command = ['witness.rs', '--exact', '--harness', 'six_ascii']
            if re.search(args.filter, tag):
                measure(directory, tag, [*command, '--default-unwind', str(bound)], args.limit)
        return
    if args.suite == 'bench':
        (directory / 'bench.rs').write_bytes((HERE / 'bench.rs').read_bytes())
        for case in ['suffix', 'first', 'split', 'strip', 'read_one', 'read_two', 'read_three',
                     'two_strings', 'scan', 'edges', 'get_range', 'delimiter']:
            for mode, flags in [('symbolic', FLAG), ('bounded', ['--bounded-arguments', '--string-bound', '4'])]:
                tag = case + '_' + mode
                if not re.search(args.filter, tag):
                    continue
                measure(directory, tag, ['autoharness', '-Z', 'autoharness', *flags,
                                         '--include-pattern', case,
                                         '--default-unwind', '6', 'bench.rs'], args.limit)
        return
    for case, variant, flags, bits in audit():
        tag = case + '_' + variant
        if not re.search(args.filter, tag):
            continue
        source = (HERE / 'audit.rs').read_text().replace('usize::BITS - 16', f'usize::BITS - {bits}')
        (directory / 'audit.rs').write_text(source)
        measure(directory, tag, [*FLAG, 'audit.rs', '--exact', '--harness', case, *flags], args.limit)


if __name__ == '__main__':
    main()
