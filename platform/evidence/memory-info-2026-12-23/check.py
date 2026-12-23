#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check ps5_memory_info_query's console runs. payload.txt (probe.c): a zero
total beside free ranges that follow one 2 MiB block taken and released.
title.txt (rust/suite/native/memory-probe): a title's 12 GiB pool."""
import re
from pathlib import Path

here = Path(__file__).resolve().parent
lines = (here / 'payload.txt').read_text().splitlines()
assert lines[-1] == 'done', lines[-1]


def read(when):
    direct = next(l for l in lines if l.startswith(when + ' direct '))
    assert f'{when} complete=1' in ' '.join(lines) and ' status=0 result=0x00000000 ' in direct, direct
    return {k: int(v) for k, v in re.findall(r'(total|free|largest|ranges)=(\d+)', direct)}


before, held, after = read('before'), read('held'), read('after')
assert before['total'] == held['total'] == 0 and before == after, (before, after)
assert before['free'] - held['free'] == 2 << 20, (before, held)

title = (here / 'title.txt').read_text()
value = lambda name: int(re.search(rf'\b{name}=(\d+)', title)[1])
assert value('direct_total') == 12 << 30 and value('largest') <= value('direct_free') <= value('direct_total')
print(f"PASS: payload total 0, {before['free']} bytes free in {before['ranges']} ranges; title total "
      f"{value('direct_total')}, {value('direct_free')} free")
