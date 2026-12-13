# Held-out round: results

## The draw

- Seed: `4407e2a2e8805ccbadb3b7210f96211e7644140d`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-13T16:15:00Z
  (committed 16:18:57Z), read from GitHub's commit search at 16:26Z and
  again at 16:35Z (same answer).
- `python3 draw.py 4407e2a2e8805ccbadb3b7210f96211e7644140d`:

| # | Protocol | sigrok decoder |
| --- | --- | --- |
| 1 | PJON PJDL single-wire link | `pjdl` |
| 2 | Atmel AVR PDI programming and debug interface | `avr_pdi` |
| 3 | TI SDQ single-wire | `sdq` |
| 4 | Siemens SDA 2506 serial EEPROM | `sda2506` |
| 5 | EM4305 RFID tag downlink | `em4305` |
| 6 | Gray-code absolute encoder | `graycode` |
| 7 | Digital caliper output | `caliper` |
| 8 | Atmel T55x7 RFID tag downlink | `t55xx` |

Results follow as each is written.
