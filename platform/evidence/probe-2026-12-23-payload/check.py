#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the payload's console run (payload.txt, written by probe.c): a zero
total beside a small pool, which the plain call takes from whatever the end of
the search, and ForApp refused with no application open."""
from pathlib import Path

lines = (Path(__file__).resolve().parent / 'payload.txt').read_text().splitlines()
assert lines[0] == 'direct_total=0' and lines[-1] == 'done', lines
assert lines[1].startswith('available end=0x0 code=0x8002000c'), lines[1]
assert lines[2].startswith('available end=0x7fffffffffffffff code=0x00000000'), lines[2]
largest = int(lines[2].rsplit('bytes=', 1)[1])
plain = [l for l in lines if l.startswith('plain ')]
for_app = [l for l in lines if l.startswith('for_app ')]
assert len(plain) == len(for_app) == 4 and len(lines) == 12
assert all(' code=0x00000000 ' in l and l.endswith('release=0x00000000') for l in plain), plain
assert all(l.endswith('code=0x80020002') for l in for_app), for_app
print(f'PASS: total 0, largest free range {largest / 2**20:.0f} MiB; 4 plain blocks given and '
      'released, 4 ForApp blocks refused')
