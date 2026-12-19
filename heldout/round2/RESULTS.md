# Held-out round 2: results

## The draw

- Sealing: the pool and the rules were pushed in commit
  `978587cff4bf6aa06a8d405ea9612a18770705d6` (committed 2026-12-19T20:56:47Z,
  pushed 20:56:49Z) on branch `feat/heldout-2`. The branch was rebased on
  `master` afterwards, so the same files now sit in a commit with another
  hash; `pool.txt` and `draw.py` are unchanged (same SHA-256 as in the
  README).

- Seed: `cd967ebfea5ed70d34bf5d05497a7128a32788bd`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-19T21:45:00Z
  (committed 21:48:08Z), read from GitHub's commit search at 21:58Z (at
  21:51Z the index did not list any commit after 21:37Z yet).
- `python3 draw.py cd967ebfea5ed70d34bf5d05497a7128a32788bd`:

| # | Protocol | sigrok decoder |
| --- | --- | --- |
| 1 | Maxim DS28EA00 1-Wire thermometer commands | `ds28ea00` |
| 2 | AVR in-system programming | `avr_isp` |
| 3 | 24xx I2C EEPROM page writes and reads | `eeprom24xx` |
| 4 | NXP SIPI transactions over LFAST | `sipi` (on `lfast`) |
| 5 | STM32 JTAG debug and boundary scan | `jtag_stm32` |
| 6 | Xicor X2444M serial NOVRAM | `x2444m` |
| 7 | Zilog Z80 CPU bus cycles | `z80` |
| 8 | 93xx Microwire EEPROM write, erase and read | `eeprom93xx` |

## Results

Pending.
