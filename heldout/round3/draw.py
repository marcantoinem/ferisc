#!/usr/bin/env python3
"""Draw the held-out protocols from pool.txt with a public seed.

    python3 draw.py <seed> [count]

The seed is fixed by README.md before anyone can know it. Draw i takes
sha256(f"{seed}:{i}") as an integer, modulo the number of protocols left,
and removes that protocol from the pool. The first 18 draws (or the count given) are the round.
"""
import hashlib, sys

pool = [l.split(None, 2) for l in open(__file__.rsplit('/', 1)[0] + '/pool.txt') if l.strip()]
seed = sys.argv[1].strip().lower()
left = list(pool)
for i in range(int(sys.argv[2]) if len(sys.argv) > 2 else 18):
    h = int(hashlib.sha256(f"{seed}:{i}".encode()).hexdigest(), 16)
    num, name, what = left.pop(h % len(left))
    print(f"{i + 1}. {name:14} (pool #{num}) {what.strip()}")
