# Held-out round 3: results

## The draw

- Sealing: pool, draw script and rules pushed in commit
  `6ba06060d3577b837683255bb5eaa72a2afaa467` (2026-12-29T02:57:49Z, pushed
  02:57:52Z) on branch `feat/heldout-3`.
- Seed: `c48635dafb9acf47732601f07cb14f3e09658d54`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-29T03:30:00Z
  (committed 03:43:15Z), read from GitHub's commit search at 03:49Z and again
  at 04:02Z (same answer; at 03:36Z the index listed nothing after 03:11Z yet).
- `python3 draw.py c48635dafb9acf47732601f07cb14f3e09658d54`:

| # | Protocol | Judge |
| --- | --- | --- |
| 1 | IEEE-488 (GPIB) talker, 8 data lines and 3-wire handshake (`ieee488`) | sigrok ieee488 |
| 2 | Kansas City standard cassette FSK, 300 baud (`kansas_city`) | device model |
| 3 | Commodore 64 tape pulse encoding of a header block (`c64_tape`) | device model |
| 4 | Apple Desktop Bus talk and listen commands, host side (`adb`) | device model |
| 5 | Microchip UPDI break, SYNCH, LDCS and STCS, programmer side (`updi`) | device model |
| 6 | WS2801 RGB LED strip (`rgb_led_spi`) | sigrok rgb_led_spi |
| 7 | Sony LANC camera control, controller side (`lanc`) | device model |
| 8 | IEEE 1284 compatibility mode (Centronics), host side (`centronics`) | device model |
| 9 | Multiplexed seven-segment display drive (`seven_segment`) | sigrok seven_segment |
| 10 | MFM floppy track encoding with A1 sync marks (`mfm`) | device model |
| 11 | TI HDQ battery gauge register read, host side (`hdq`) | device model |
| 12 | ARM TPIU formatted trace frames over SWO (`arm_tpiu`) | sigrok arm_tpiu |
| 13 | IEEE 1149.7 compact JTAG, OScan1, probe side (`cjtag`) | sigrok cjtag |
| 14 | Avago ADNS-5020 3-wire serial port, host side (`adns5020`) | sigrok adns5020 |
| 15 | SAE J1850 PWM (41.6 kbit/s, two wires) frame, node transmitter (`j1850_pwm`) | device model |
| 16 | Sensirion SHT1x two-wire measurement read, host side (`sht1x`) | device model |
| 17 | SLE 4442 memory card, reader side (`sle44xx`) | sigrok sle44xx |
| 18 | Microchip UNI/O single-wire EEPROM read, master side (`unio`) | device model |
