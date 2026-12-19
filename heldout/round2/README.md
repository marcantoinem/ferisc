# Held-out round 2: protocols drawn at random

A second round, run like the [first](../README.md): eight protocols are
drawn at random from a pool fixed in advance, then written as programs for
the frozen chip and judged by a decoder that shares no code with ferisc.

## Rules (fixed before the draw)

- **Pool**: [`pool.txt`](pool.txt), 24 protocols that ferisc has no program
  for on `master` 95824e8, each with a protocol decoder shipped with sigrok
  (libsigrokdecode, the version in `nix develop .#sim`). Every decoder in
  the pool was checked to load in that sigrok before the pool was sealed.
  The eight protocols of round 1 are out, and so is every protocol that got
  a program since; protocols of the round 1 pool that were not drawn and
  still have no program are back in.
  `sha256(pool.txt) = 9bfcc0d72d3ab2b1cd3ccc48b6b59d13c6b2d84d2f38b8505c9a6d0289190d7b`.
- **Seed**: the full SHA-1 of the first commit on the default branch of
  [NixOS/nixpkgs](https://github.com/NixOS/nixpkgs) whose committer date is
  at or after **2026-12-19T21:45:00Z**, as listed by GitHub's commit search
  (`repo:NixOS/nixpkgs committer-date:>=2026-12-19T21:45:00Z`, sorted by
  committer date, ascending; on a tie, the smallest SHA). This commit is
  pushed before that time, so the seed could not be known when the pool
  and the rules were written.
- **Draw**: `python3 draw.py <seed>`, the same script as round 1
  (`sha256(draw.py) = 5fb059ec35dd9c6ad1925069e52f6409ba5e707d82025fd8a9cd008f9e51e213`):
  draw i takes `sha256("<seed>:<i>")` modulo the protocols left; the first
  8 draws are the round.
- **No RTL change.** Each drawn protocol is written as a ferisc program
  (Rust frontend) for the chip as frozen, tested on the whole chip through
  its pads, and its recorded pins are decoded by the sigrok decoder named
  in the pool. Programs that cannot be written, or that sigrok does not
  read correctly, are reported as such, with the reason.
- **All results are published** in [RESULTS.md](RESULTS.md), the ones that
  fail included.
