# Held-out round: protocols drawn at random

The protocol programs in `crates/` were chosen by us. This round tests the
chip on protocols that nobody chose: eight are drawn at random from a pool
of 24 fixed in advance, then written as programs for the frozen RTL.

## Rules (fixed before the draw)

- **Pool**: [`pool.txt`](pool.txt), 24 protocols that ferisc has no program
  for, each with a protocol decoder in sigrok (libsigrokdecode), which
  shares no code with ferisc and judges the result.
  `sha256(pool.txt) = 857ce498ff11126d608fcad914e438aada6fc5149fcc0076a2392104a14ce301`.
- **Seed**: the full SHA-1 of the first commit on the default branch of
  [NixOS/nixpkgs](https://github.com/NixOS/nixpkgs) whose committer date is
  at or after **2026-12-13T16:15:00Z**, as listed by GitHub's commit search
  (`repo:NixOS/nixpkgs committer-date:>=2026-12-13T16:15:00Z`, sorted by
  committer date, ascending; on a tie, the smallest SHA). This commit is
  pushed before that time, so the seed could not be known when the pool
  and the rules were written.
- **Draw**: `python3 draw.py <seed>`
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
