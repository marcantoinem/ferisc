# The sealed draw: results

- **Sealing**: code and rules in commit `6095c03c38f31c97f809cc8df09f334fd2d7150c`,
  committed 2026-12-30T05:53:14Z and pushed at once to `feat/identify`.
- **Seed**: `8db5ae67c2ada3b4d4ae910c7e3df63ada1a8f3b`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-30T06:00:00Z
  (committed 06:02:21Z), read from GitHub's commit search at 06:09Z and
  again at 06:51Z with the same answer.
- **Draw**: `python3 draw.py 8db5ae67c2ada3b4d4ae910c7e3df63ada1a8f3b 200 40`,
  run once, on the sealed commit.

**199 of 200 buses identified, 40 of 40 other signals refused.**

| Bus | Drawn | Right | Bus time, median |
| --- | --- | --- | --- |
| Uart | 25 | 25 | 0.06 s |
| I2c | 28 | 27 | 0.05 s |
| Spi | 21 | 21 | 0.05 s |
| Can | 34 | 34 | 0.06 s |
| OneWire | 24 | 24 | 0.12 s |
| Ps2 | 25 | 25 | 0.38 s |
| Nec | 22 | 22 | 0.71 s |
| Usb | 21 | 21 | 0.07 s |
| **All known** | **200** | **199** | |

| Bus | Drawn | Right | Bus time, median |
| --- | --- | --- | --- |
| Pwm | 3 | 3 | 1.21 s |
| Servo | 7 | 7 | 1.98 s |
| Manchester | 7 | 7 | 0.23 s |
| Ws2812 | 3 | 3 | 0.08 s |
| Sirc | 1 | 1 | 3.67 s |
| Quadrature | 5 | 5 | 1.24 s |
| I2s | 3 | 3 | 0.05 s |
| Noise | 1 | 1 | 0.11 s |
| Dht22 | 4 | 4 | 0.92 s |
| Sent | 4 | 4 | 1.63 s |
| Jtag | 2 | 2 | 0.07 s |
| **All others** | **40** | **40** | |

The time is that of the whole search, recordings and checks included, with
SCK at 10 MHz and 60 µs of host software for each SPI transaction. That
last figure is an assumption, not a measurement.

## The wrong one

Number 195, an I2C bus. Protocol, pins and rate were right, and so were 39
of the 40 bytes; the first was reported as an address although it was a data
byte. The chip had started to listen in the middle of a transaction, with
SDA low and SCL high, which its START detector takes for a START. It counts
as wrong, as the rules say.

`identify.py` was corrected **after** the draw: it now drops everything
before the second START. With that, number 195 and the 27 other I2C buses of
the draw are right. This does not change the score above.

## Found after the draw

40 of 40 was partly luck: only three PWM signals were drawn. The small draw
of `make identify-test` (`ci-0`, number 16) then had one that was taken for
a UART, because its widths passed for a start bit and a stop bit.
`identify.py` now refuses a line that falls at equal intervals. With that,
22 more PWM signals out of 22 are refused and 15 more UARTs out of 15 are
identified (`python3 draw.py fix1 180 200 4 Pwm`, then `Uart`). A UART that
sends nothing but one falling edge per byte, with no pause of varying
length, is now refused too.

## What it does not show

The buses are simulated, by generators that we wrote. sigrok reads the eight
known kinds (`test_buses.py`), so they are the real protocols, but a real
bus has noise, slow edges and habits of its own.

## Every bus

```text
ok   1 UART 40654 baud 8E1 -> UART 8E1 40907 baud, TX = uio[2]: 40 frames, every parity and stop bit right  [0.09 s of bus, 10 s]
ok   2 PS/2 10742 Hz, keyboard -> PS/2 10742 Hz, DATA = uio[7], CLK = uio[5]: 10 frames, every start, parity and stop bit right  [0.38 s of bus, 44 s]
ok   3 I2C 22690 Hz -> I2C 22690 Hz, SDA = uio[3], SCL = uio[4]: 38 bytes, 8 of 8 addresses acknowledged  [0.08 s of bus, 11 s]
ok   4 SPI mode 0 716201 Hz, 4 lines -> SPI mode 0 716292 Hz, CS = uio[5], SCK = uio[4], data A = uio[0], data B = uio[1]: 8 transfers, all of whole bytes  [0.05 s of bus, 8 s]
ok   5 PS/2 15683 Hz, mouse -> PS/2 15683 Hz, DATA = uio[5], CLK = uio[6]: 10 frames, every start, parity and stop bit right  [0.15 s of bus, 17 s]
ok   6 SPI mode 3 2868502 Hz, 4 lines -> SPI mode 3 2869565 Hz, CS = uio[4], SCK = uio[1], data A = uio[0], data B = uio[5]: 8 transfers, all of whole bytes  [0.04 s of bus, 5 s]
ok   7 1-Wire -> 1-Wire, DQ = uio[4]: 6 resets, 2 serial numbers with the right CRC-8  [0.16 s of bus, 19 s]
ok   8 1-Wire -> 1-Wire, DQ = uio[4]: 4 resets, 2 serial numbers with the right CRC-8  [0.12 s of bus, 18 s]
ok   9 USB low speed -> USB low speed 1500000 bit/s, D- = uio[7], D+ = uio[6]: 9 packets, 6 with the right CRC  [0.05 s of bus, 6 s]
ok   10 USB low speed -> USB low speed 1500000 bit/s, D- = uio[2], D+ = uio[3]: 9 packets, 6 with the right CRC  [0.06 s of bus, 9 s]
ok   11 1-Wire -> 1-Wire, DQ = uio[6]: 3 resets, 3 serial numbers with the right CRC-8  [0.13 s of bus, 15 s]
ok   12 1-Wire -> 1-Wire, DQ = uio[2]: 3 resets, 2 serial numbers with the right CRC-8  [0.12 s of bus, 14 s]
ok   13 SPI mode 3 263142 Hz, 4 lines -> SPI mode 3 263124 Hz, CS = uio[1], SCK = uio[7], data A = uio[3], data B = uio[4]: 8 transfers, all of whole bytes  [0.04 s of bus, 5 s]
ok   14 CAN 100000 bit/s -> CAN 100058 bit/s, RX = uio[7]: 10 frames with the right CRC-15  [0.07 s of bus, 8 s]
ok   15 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[3], SCL = uio[7]: 40 bytes, 9 of 9 addresses acknowledged  [0.05 s of bus, 6 s]
ok   16 I2C 511436 Hz -> I2C 511364 Hz, SDA = uio[0], SCL = uio[2]: 42 bytes, 9 of 9 addresses acknowledged  [0.05 s of bus, 6 s]
ok   17 1-Wire -> 1-Wire, DQ = uio[6]: 3 resets, 1 serial numbers with the right CRC-8  [0.10 s of bus, 11 s]
ok   18 PS/2 15107 Hz, mouse -> PS/2 15107 Hz, DATA = uio[0], CLK = uio[3]: 10 frames, every start, parity and stop bit right  [0.15 s of bus, 22 s]
ok   19 CAN 83333 bit/s -> CAN 83115 bit/s, RX = uio[6]: 9 frames with the right CRC-15  [0.07 s of bus, 8 s]
ok   20 PS/2 12832 Hz, mouse -> PS/2 12832 Hz, DATA = uio[5], CLK = uio[2]: 10 frames, every start, parity and stop bit right  [0.16 s of bus, 21 s]
ok   21 NEC -> NEC, OUT = uio[7]: 1 frames, command and its inverse agree, 2 repeat codes  [0.72 s of bus, 81 s]
ok   22 PS/2 16365 Hz, keyboard -> PS/2 16365 Hz, DATA = uio[2], CLK = uio[6]: 10 frames, every start, parity and stop bit right  [0.44 s of bus, 59 s]
ok   23 CAN 100000 bit/s -> CAN 100244 bit/s, RX = uio[4]: 9 frames with the right CRC-15  [0.07 s of bus, 10 s]
ok   24 I2C 69929 Hz -> I2C 69927 Hz, SDA = uio[1], SCL = uio[7]: 36 bytes, 7 of 7 addresses acknowledged  [0.05 s of bus, 6 s]
ok   25 CAN 125000 bit/s -> CAN 124996 bit/s, RX = uio[3]: 8 frames with the right CRC-15  [0.06 s of bus, 7 s]
ok   26 NEC -> NEC, OUT = uio[6]: 2 frames, command and its inverse agree, 1 repeat codes  [0.79 s of bus, 100 s]
ok   27 CAN 125000 bit/s -> CAN 124636 bit/s, RX = uio[1]: 10 frames with the right CRC-15  [0.06 s of bus, 7 s]
ok   28 CAN 50000 bit/s -> CAN 50015 bit/s, RX = uio[3]: 9 frames with the right CRC-15  [0.09 s of bus, 10 s]
ok   29 UART 230400 baud 8N1 -> UART 8N1 230238 baud, TX = uio[2]: 43 frames, every stop bit right  [0.06 s of bus, 7 s]
ok   30 CAN 83333 bit/s -> CAN 83575 bit/s, RX = uio[6]: 11 frames with the right CRC-15  [0.07 s of bus, 9 s]
ok   31 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[2]: 11 packets, 7 with the right CRC  [0.06 s of bus, 7 s]
ok   32 PS/2 14548 Hz, keyboard -> PS/2 14549 Hz, DATA = uio[6], CLK = uio[5]: 10 frames, every start, parity and stop bit right  [0.39 s of bus, 50 s]
ok   33 USB low speed -> USB low speed 1500000 bit/s, D- = uio[3], D+ = uio[2]: 5 packets, 3 with the right CRC  [0.09 s of bus, 13 s]
ok   34 1-Wire -> 1-Wire, DQ = uio[0]: 3 resets, 3 serial numbers with the right CRC-8  [0.13 s of bus, 20 s]
ok   35 CAN 125000 bit/s -> CAN 125271 bit/s, RX = uio[1]: 11 frames with the right CRC-15  [0.06 s of bus, 7 s]
ok   36 UART 57600 baud 8N2 -> UART 8N1 57877 baud, TX = uio[0]: 40 frames, every stop bit right  [0.07 s of bus, 8 s]
ok   37 1-Wire -> 1-Wire, DQ = uio[4]: 3 resets, 1 serial numbers with the right CRC-8  [0.11 s of bus, 12 s]
ok   38 SPI mode 0 175888 Hz, 4 lines -> SPI mode 0 175908 Hz, CS = uio[3], SCK = uio[5], data A = uio[1], data B = uio[6]: 8 transfers, all of whole bytes  [0.05 s of bus, 6 s]
ok   39 CAN 83333 bit/s -> CAN 83373 bit/s, RX = uio[7]: 8 frames with the right CRC-15  [0.06 s of bus, 7 s]
ok   40 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[6], SCL = uio[0]: 40 bytes, 9 of 10 addresses acknowledged  [0.06 s of bus, 7 s]
ok   41 CAN 500000 bit/s -> CAN 499851 bit/s, RX = uio[5]: 9 frames with the right CRC-15  [0.05 s of bus, 6 s]
ok   42 1-Wire -> 1-Wire, DQ = uio[2]: 4 resets, 2 serial numbers with the right CRC-8  [0.11 s of bus, 13 s]
ok   43 1-Wire -> 1-Wire, DQ = uio[4]: 8 resets, 3 serial numbers with the right CRC-8  [0.09 s of bus, 10 s]
ok   44 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[1], SCL = uio[0]: 40 bytes, 10 of 10 addresses acknowledged  [0.05 s of bus, 6 s]
ok   45 PS/2 13193 Hz, keyboard -> PS/2 13192 Hz, DATA = uio[1], CLK = uio[7]: 10 frames, every start, parity and stop bit right  [0.30 s of bus, 35 s]
ok   46 NEC -> NEC, OUT = uio[5]: 2 frames, command and its inverse agree, 1 repeat codes  [0.80 s of bus, 91 s]
ok   47 NEC -> NEC, OUT = uio[7]: 1 frames, command and its inverse agree, 2 repeat codes  [0.88 s of bus, 99 s]
ok   48 NEC -> NEC, OUT = uio[5]: 1 frames, command and its inverse agree, 2 repeat codes  [0.89 s of bus, 99 s]
ok   49 I2C 1000000 Hz -> I2C 1000000 Hz, SDA = uio[4], SCL = uio[5]: 40 bytes, 10 of 12 addresses acknowledged  [0.06 s of bus, 7 s]
ok   50 SPI mode 0 2609681 Hz, 4 lines -> SPI mode 0 2608696 Hz, CS = uio[1], SCK = uio[3], data A = uio[4], data B = uio[7]: 8 transfers, all of whole bytes  [0.05 s of bus, 6 s]
ok   51 USB low speed -> USB low speed 1500000 bit/s, D- = uio[3], D+ = uio[2]: 8 packets, 5 with the right CRC  [0.06 s of bus, 7 s]
ok   52 1-Wire -> 1-Wire, DQ = uio[3]: 3 resets, 2 serial numbers with the right CRC-8  [0.12 s of bus, 13 s]
ok   53 PS/2 12527 Hz, keyboard -> PS/2 12527 Hz, DATA = uio[5], CLK = uio[7]: 10 frames, every start, parity and stop bit right  [0.39 s of bus, 46 s]
ok   54 UART 38400 baud 8E1 -> UART 8E1 38365 baud, TX = uio[7]: 40 frames, every parity and stop bit right  [0.08 s of bus, 9 s]
ok   55 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[6], SCL = uio[0]: 40 bytes, 8 of 8 addresses acknowledged  [0.04 s of bus, 5 s]
ok   56 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[0]: 11 packets, 7 with the right CRC  [0.05 s of bus, 5 s]
ok   57 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[0]: 8 packets, 5 with the right CRC  [0.06 s of bus, 7 s]
ok   58 CAN 50000 bit/s -> CAN 49865 bit/s, RX = uio[4]: 9 frames with the right CRC-15  [0.09 s of bus, 11 s]
ok   59 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[0]: 9 packets, 6 with the right CRC  [0.06 s of bus, 7 s]
ok   60 UART 49302 baud 8E1 -> UART 8E1 49387 baud, TX = uio[5]: 40 frames, every parity and stop bit right  [0.11 s of bus, 12 s]
ok   61 SPI mode 0 85466 Hz, 4 lines -> SPI mode 0 85456 Hz, CS = uio[3], SCK = uio[1], data A = uio[0], data B = uio[4]: 8 transfers, all of whole bytes  [0.06 s of bus, 7 s]
ok   62 NEC -> NEC, OUT = uio[4]: 1 frames, command and its inverse agree, 2 repeat codes  [0.63 s of bus, 75 s]
ok   63 PS/2 15089 Hz, keyboard -> PS/2 15089 Hz, DATA = uio[4], CLK = uio[1]: 10 frames, every start, parity and stop bit right  [0.43 s of bus, 54 s]
ok   64 USB low speed -> USB low speed 1500000 bit/s, D- = uio[2], D+ = uio[3]: 8 packets, 5 with the right CRC  [0.07 s of bus, 8 s]
ok   65 SPI mode 3 100884 Hz, 4 lines -> SPI mode 3 100880 Hz, CS = uio[4], SCK = uio[6], data A = uio[0], data B = uio[3]: 8 transfers, all of whole bytes  [0.05 s of bus, 7 s]
ok   66 NEC -> NEC, OUT = uio[3]: 2 frames, command and its inverse agree, 1 repeat codes  [0.68 s of bus, 116 s]
ok   67 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[0]: 7 packets, 5 with the right CRC  [0.07 s of bus, 9 s]
ok   68 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[3], SCL = uio[7]: 39 bytes, 9 of 9 addresses acknowledged  [0.05 s of bus, 6 s]
ok   69 CAN 500000 bit/s -> CAN 501783 bit/s, RX = uio[1]: 9 frames with the right CRC-15  [0.04 s of bus, 6 s]
ok   70 UART 2400 baud 7O1 -> UART 7O1 2424 baud, TX = uio[5]: 40 frames, every parity and stop bit right  [0.42 s of bus, 49 s]
ok   71 1-Wire -> 1-Wire, DQ = uio[0]: 6 resets, 3 serial numbers with the right CRC-8  [0.17 s of bus, 20 s]
ok   72 UART 96799 baud 8N2 -> UART 8N1 97632 baud, TX = uio[3]: 40 frames, every stop bit right  [0.08 s of bus, 10 s]
ok   73 UART 57600 baud 7O1 -> UART 7O1 57580 baud, TX = uio[7]: 40 frames, every parity and stop bit right  [0.07 s of bus, 12 s]
ok   74 1-Wire -> 1-Wire, DQ = uio[4]: 3 resets, 3 serial numbers with the right CRC-8  [0.12 s of bus, 24 s]
ok   75 PS/2 11697 Hz, keyboard -> PS/2 11696 Hz, DATA = uio[1], CLK = uio[6]: 10 frames, every start, parity and stop bit right  [0.42 s of bus, 52 s]
ok   76 USB low speed -> USB low speed 1500000 bit/s, D- = uio[0], D+ = uio[1]: 13 packets, 9 with the right CRC  [0.03 s of bus, 7 s]
ok   77 CAN 125000 bit/s -> CAN 125290 bit/s, RX = uio[3]: 9 frames with the right CRC-15  [0.06 s of bus, 12 s]
ok   78 NEC -> NEC, OUT = uio[5]: 3 frames, command and its inverse agree, 0 repeat codes  [0.72 s of bus, 94 s]
ok   79 SPI mode 3 63413 Hz, 4 lines -> SPI mode 3 63412 Hz, CS = uio[6], SCK = uio[2], data A = uio[0], data B = uio[4]: 8 transfers, all of whole bytes  [0.05 s of bus, 10 s]
ok   80 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[5], SCL = uio[4]: 40 bytes, 10 of 10 addresses acknowledged  [0.05 s of bus, 10 s]
ok   81 NEC -> NEC, OUT = uio[5]: 2 frames, command and its inverse agree, 1 repeat codes  [0.68 s of bus, 87 s]
ok   82 CAN 100000 bit/s -> CAN 100124 bit/s, RX = uio[3]: 11 frames with the right CRC-15  [0.07 s of bus, 13 s]
ok   83 PS/2 13361 Hz, keyboard -> PS/2 13361 Hz, DATA = uio[2], CLK = uio[6]: 10 frames, every start, parity and stop bit right  [0.45 s of bus, 59 s]
ok   84 PS/2 10473 Hz, keyboard -> PS/2 10473 Hz, DATA = uio[1], CLK = uio[2]: 10 frames, every start, parity and stop bit right  [0.45 s of bus, 73 s]
ok   85 I2C 1000000 Hz -> I2C 1000000 Hz, SDA = uio[3], SCL = uio[6]: 41 bytes, 10 of 10 addresses acknowledged  [0.04 s of bus, 5 s]
ok   86 CAN 500000 bit/s -> CAN 500685 bit/s, RX = uio[3]: 9 frames with the right CRC-15  [0.05 s of bus, 5 s]
ok   87 NEC -> NEC, OUT = uio[6]: 1 frames, command and its inverse agree, 2 repeat codes  [0.67 s of bus, 80 s]
ok   88 PS/2 13990 Hz, keyboard -> PS/2 13990 Hz, DATA = uio[4], CLK = uio[0]: 10 frames, every start, parity and stop bit right  [0.42 s of bus, 53 s]
ok   89 CAN 50000 bit/s -> CAN 49949 bit/s, RX = uio[6]: 8 frames with the right CRC-15  [0.09 s of bus, 10 s]
ok   90 UART 2528 baud 8N1 -> UART 8N1 2505 baud, TX = uio[1]: 40 frames, every stop bit right  [0.49 s of bus, 56 s]
ok   91 SPI mode 1 226064 Hz, 4 lines -> SPI mode 1 226084 Hz, CS = uio[2], SCK = uio[1], data A = uio[4], data B = uio[6]: 8 transfers, all of whole bytes  [0.07 s of bus, 8 s]
ok   92 NEC -> NEC, OUT = uio[2]: 2 frames, command and its inverse agree, 1 repeat codes  [0.71 s of bus, 87 s]
ok   93 UART 921600 baud 8O1 -> UART 8O1 916031 baud, TX = uio[6]: 47 frames, every parity and stop bit right  [0.05 s of bus, 6 s]
ok   94 I2C 647622 Hz -> I2C 647680 Hz, SDA = uio[2], SCL = uio[0]: 40 bytes, 8 of 8 addresses acknowledged  [0.04 s of bus, 6 s]
ok   95 PS/2 16064 Hz, mouse -> PS/2 16063 Hz, DATA = uio[3], CLK = uio[5]: 10 frames, every start, parity and stop bit right  [0.14 s of bus, 17 s]
ok   96 NEC -> NEC, OUT = uio[5]: 2 frames, command and its inverse agree, 1 repeat codes  [0.68 s of bus, 78 s]
ok   97 CAN 250000 bit/s -> CAN 250602 bit/s, RX = uio[5]: 8 frames with the right CRC-15  [0.05 s of bus, 5 s]
ok   98 SPI mode 2 1198383 Hz, 3 lines -> SPI mode 2 1198288 Hz, CS = uio[0], SCK = uio[2], data A = uio[7]: 8 transfers, all of whole bytes  [0.04 s of bus, 5 s]
ok   99 PS/2 16093 Hz, mouse -> PS/2 16092 Hz, DATA = uio[7], CLK = uio[1]: 10 frames, every start, parity and stop bit right  [0.14 s of bus, 17 s]
ok   100 CAN 83333 bit/s -> CAN 83462 bit/s, RX = uio[6]: 9 frames with the right CRC-15  [0.06 s of bus, 7 s]
ok   101 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[4], SCL = uio[3]: 40 bytes, 7 of 7 addresses acknowledged  [0.05 s of bus, 6 s]
ok   102 UART 2400 baud 8N1 -> UART 8N1 2410 baud, TX = uio[0]: 40 frames, every stop bit right  [0.79 s of bus, 89 s]
ok   103 NEC -> NEC, OUT = uio[2]: 1 frames, command and its inverse agree, 2 repeat codes  [0.60 s of bus, 65 s]
ok   104 CAN 1000000 bit/s -> CAN 1001517 bit/s, RX = uio[2]: 10 frames with the right CRC-15  [0.05 s of bus, 7 s]
ok   105 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[7], SCL = uio[2]: 40 bytes, 10 of 10 addresses acknowledged  [0.06 s of bus, 7 s]
ok   106 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[0]: 9 packets, 6 with the right CRC  [0.06 s of bus, 7 s]
ok   107 UART 921600 baud 7E1 -> UART 7E1 918187 baud, TX = uio[4]: 47 frames, every parity and stop bit right  [0.04 s of bus, 4 s]
ok   108 1-Wire -> 1-Wire, DQ = uio[3]: 7 resets, 3 serial numbers with the right CRC-8  [0.12 s of bus, 14 s]
ok   109 USB low speed -> USB low speed 1500000 bit/s, D- = uio[2], D+ = uio[1]: 14 packets, 9 with the right CRC  [0.03 s of bus, 4 s]
ok   110 1-Wire -> 1-Wire, DQ = uio[7]: 8 resets, 3 serial numbers with the right CRC-8  [0.18 s of bus, 21 s]
ok   111 UART 230400 baud 8N2 -> UART 8N1 229709 baud, TX = uio[2]: 47 frames, every stop bit right  [0.05 s of bus, 5 s]
ok   112 NEC -> NEC, OUT = uio[1]: 1 frames, command and its inverse agree, 2 repeat codes  [0.72 s of bus, 89 s]
ok   113 UART 2000000 baud 8E1 -> UART 8E1 2004175 baud, TX = uio[2]: 45 frames, every parity and stop bit right  [0.05 s of bus, 6 s]
ok   114 CAN 500000 bit/s -> CAN 500379 bit/s, RX = uio[7]: 9 frames with the right CRC-15  [0.05 s of bus, 6 s]
ok   115 SPI mode 2 57038 Hz, 4 lines -> SPI mode 2 57039 Hz, CS = uio[1], SCK = uio[2], data A = uio[0], data B = uio[4]: 8 transfers, all of whole bytes  [0.06 s of bus, 10 s]
ok   116 UART 373377 baud 7O1 -> UART 7O1 375368 baud, TX = uio[0]: 42 frames, every parity and stop bit right  [0.04 s of bus, 5 s]
ok   117 USB low speed -> USB low speed 1500000 bit/s, D- = uio[5], D+ = uio[4]: 5 packets, 3 with the right CRC  [0.10 s of bus, 12 s]
ok   118 USB low speed -> USB low speed 1500000 bit/s, D- = uio[5], D+ = uio[4]: 5 packets, 3 with the right CRC  [0.08 s of bus, 9 s]
ok   119 UART 277501 baud 8N1 -> UART 8N1 279819 baud, TX = uio[6]: 40 frames, every stop bit right  [0.04 s of bus, 5 s]
ok   120 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[0]: 6 packets, 4 with the right CRC  [0.10 s of bus, 12 s]
ok   121 NEC -> NEC, OUT = uio[6]: 1 frames, command and its inverse agree, 2 repeat codes  [0.68 s of bus, 78 s]
ok   122 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[2]: 5 packets, 4 with the right CRC  [0.10 s of bus, 12 s]
ok   123 CAN 500000 bit/s -> CAN 499772 bit/s, RX = uio[2]: 10 frames with the right CRC-15  [0.05 s of bus, 6 s]
ok   124 UART 318913 baud 8E1 -> UART 8E1 317873 baud, TX = uio[7]: 42 frames, every parity and stop bit right  [0.05 s of bus, 6 s]
ok   125 SPI mode 2 60595 Hz, 4 lines -> SPI mode 2 60594 Hz, CS = uio[1], SCK = uio[4], data A = uio[0], data B = uio[7]: 8 transfers, all of whole bytes  [0.05 s of bus, 6 s]
ok   126 I2C 618860 Hz -> I2C 618812 Hz, SDA = uio[2], SCL = uio[4]: 46 bytes, 10 of 10 addresses acknowledged  [0.05 s of bus, 6 s]
ok   127 1-Wire -> 1-Wire, DQ = uio[5]: 4 resets, 2 serial numbers with the right CRC-8  [0.10 s of bus, 11 s]
ok   128 CAN 83333 bit/s -> CAN 83475 bit/s, RX = uio[2]: 8 frames with the right CRC-15  [0.06 s of bus, 6 s]
ok   129 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[7], SCL = uio[6]: 41 bytes, 8 of 8 addresses acknowledged  [0.05 s of bus, 6 s]
ok   130 UART 672942 baud 8N1 -> UART 8N1 677419 baud, TX = uio[7]: 46 frames, every stop bit right  [0.05 s of bus, 6 s]
ok   131 UART 2400 baud 8N2 -> UART 8N1 2402 baud, TX = uio[0]: 40 frames, every stop bit right  [0.48 s of bus, 56 s]
ok   132 USB low speed -> USB low speed 1500000 bit/s, D- = uio[5], D+ = uio[6]: 8 packets, 5 with the right CRC  [0.07 s of bus, 8 s]
ok   133 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[0], SCL = uio[4]: 46 bytes, 10 of 10 addresses acknowledged  [0.04 s of bus, 5 s]
ok   134 UART 250000 baud 8N1 -> UART 8N1 248998 baud, TX = uio[7]: 40 frames, every stop bit right  [0.06 s of bus, 7 s]
ok   135 PS/2 14396 Hz, keyboard -> PS/2 14396 Hz, DATA = uio[2], CLK = uio[0]: 10 frames, every start, parity and stop bit right  [0.41 s of bus, 45 s]
ok   136 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[6], SCL = uio[7]: 42 bytes, 10 of 10 addresses acknowledged  [0.05 s of bus, 6 s]
ok   137 1-Wire -> 1-Wire, DQ = uio[2]: 3 resets, 3 serial numbers with the right CRC-8  [0.15 s of bus, 17 s]
ok   138 CAN 50000 bit/s -> CAN 49891 bit/s, RX = uio[1]: 10 frames with the right CRC-15  [0.08 s of bus, 9 s]
ok   139 1-Wire -> 1-Wire, DQ = uio[3]: 4 resets, 4 serial numbers with the right CRC-8  [0.11 s of bus, 12 s]
ok   140 1-Wire -> 1-Wire, DQ = uio[0]: 4 resets, 4 serial numbers with the right CRC-8  [0.11 s of bus, 12 s]
ok   141 USB low speed -> USB low speed 1500000 bit/s, D- = uio[1], D+ = uio[2]: 7 packets, 5 with the right CRC  [0.07 s of bus, 8 s]
ok   142 CAN 50000 bit/s -> CAN 50138 bit/s, RX = uio[2]: 10 frames with the right CRC-15  [0.09 s of bus, 10 s]
ok   143 USB low speed -> USB low speed 1500000 bit/s, D- = uio[4], D+ = uio[5]: 6 packets, 4 with the right CRC  [0.09 s of bus, 10 s]
ok   144 PS/2 15340 Hz, keyboard -> PS/2 15340 Hz, DATA = uio[6], CLK = uio[2]: 10 frames, every start, parity and stop bit right  [0.43 s of bus, 48 s]
ok   145 NEC -> NEC, OUT = uio[2]: 2 frames, command and its inverse agree, 1 repeat codes  [0.89 s of bus, 98 s]
ok   146 1-Wire -> 1-Wire, DQ = uio[7]: 3 resets, 2 serial numbers with the right CRC-8  [0.11 s of bus, 12 s]
ok   147 1-Wire -> 1-Wire, DQ = uio[4]: 3 resets, 3 serial numbers with the right CRC-8  [0.12 s of bus, 14 s]
ok   148 1-Wire -> 1-Wire, DQ = uio[2]: 3 resets, 2 serial numbers with the right CRC-8  [0.13 s of bus, 14 s]
ok   149 SPI mode 1 2089338 Hz, 4 lines -> SPI mode 1 2086231 Hz, CS = uio[4], SCK = uio[1], data A = uio[0], data B = uio[2]: 8 transfers, all of whole bytes  [0.06 s of bus, 7 s]
ok   150 I2C 1000000 Hz -> I2C 1000000 Hz, SDA = uio[7], SCL = uio[0]: 40 bytes, 10 of 10 addresses acknowledged  [0.05 s of bus, 5 s]
ok   151 CAN 125000 bit/s -> CAN 125277 bit/s, RX = uio[1]: 8 frames with the right CRC-15  [0.05 s of bus, 6 s]
ok   152 I2C 241136 Hz -> I2C 241090 Hz, SDA = uio[6], SCL = uio[5]: 40 bytes, 9 of 9 addresses acknowledged  [0.05 s of bus, 6 s]
ok   153 CAN 1000000 bit/s -> CAN 999670 bit/s, RX = uio[6]: 9 frames with the right CRC-15  [0.04 s of bus, 4 s]
ok   154 SPI mode 0 851983 Hz, 3 lines -> SPI mode 0 851927 Hz, CS = uio[6], SCK = uio[4], data A = uio[7]: 8 transfers, all of whole bytes  [0.04 s of bus, 5 s]
ok   155 SPI mode 3 3709955 Hz, 4 lines -> SPI mode 3 3708609 Hz, CS = uio[5], SCK = uio[3], data A = uio[2], data B = uio[6]: 8 transfers, all of whole bytes  [0.04 s of bus, 5 s]
ok   156 CAN 83333 bit/s -> CAN 83194 bit/s, RX = uio[1]: 10 frames with the right CRC-15  [0.08 s of bus, 9 s]
ok   157 CAN 100000 bit/s -> CAN 99831 bit/s, RX = uio[0]: 10 frames with the right CRC-15  [0.08 s of bus, 8 s]
ok   158 PS/2 16385 Hz, keyboard -> PS/2 16384 Hz, DATA = uio[0], CLK = uio[3]: 10 frames, every start, parity and stop bit right  [0.36 s of bus, 41 s]
ok   159 SPI mode 2 2865227 Hz, 4 lines -> SPI mode 2 2870544 Hz, CS = uio[2], SCK = uio[4], data A = uio[6], data B = uio[7]: 8 transfers, all of whole bytes  [0.06 s of bus, 8 s]
ok   160 NEC -> NEC, OUT = uio[0]: 1 frames, command and its inverse agree, 2 repeat codes  [0.65 s of bus, 71 s]
ok   161 CAN 1000000 bit/s -> CAN 1000278 bit/s, RX = uio[1]: 9 frames with the right CRC-15  [0.04 s of bus, 5 s]
ok   162 NEC -> NEC, OUT = uio[1]: 1 frames, command and its inverse agree, 2 repeat codes  [0.61 s of bus, 67 s]
ok   163 1-Wire -> 1-Wire, DQ = uio[6]: 4 resets, 2 serial numbers with the right CRC-8  [0.15 s of bus, 17 s]
ok   164 CAN 50000 bit/s -> CAN 49900 bit/s, RX = uio[4]: 9 frames with the right CRC-15  [0.07 s of bus, 8 s]
ok   165 1-Wire -> 1-Wire, DQ = uio[4]: 3 resets, 2 serial numbers with the right CRC-8  [0.09 s of bus, 10 s]
ok   166 UART 2000000 baud 8N2 -> UART 8N1 1998552 baud, TX = uio[6]: 40 frames, every stop bit right  [0.05 s of bus, 6 s]
ok   167 USB low speed -> USB low speed 1500000 bit/s, D- = uio[2], D+ = uio[3]: 6 packets, 4 with the right CRC  [0.09 s of bus, 10 s]
ok   168 SPI mode 3 1221698 Hz, 3 lines -> SPI mode 3 1223529 Hz, CS = uio[0], SCK = uio[3], data A = uio[6]: 8 transfers, all of whole bytes  [0.06 s of bus, 8 s]
ok   169 SPI mode 3 465794 Hz, 4 lines -> SPI mode 3 465761 Hz, CS = uio[1], SCK = uio[3], data A = uio[5], data B = uio[6]: 8 transfers, all of whole bytes  [0.04 s of bus, 5 s]
ok   170 I2C 326376 Hz -> I2C 326292 Hz, SDA = uio[0], SCL = uio[1]: 43 bytes, 11 of 11 addresses acknowledged  [0.05 s of bus, 6 s]
ok   171 NEC -> NEC, OUT = uio[3]: 1 frames, command and its inverse agree, 2 repeat codes  [0.68 s of bus, 74 s]
ok   172 UART 2841002 baud 7E1 -> UART 7E1 2843327 baud, TX = uio[7]: 44 frames, every parity and stop bit right  [0.05 s of bus, 6 s]
ok   173 NEC -> NEC, OUT = uio[5]: 3 frames, command and its inverse agree, 0 repeat codes  [0.73 s of bus, 82 s]
ok   174 PS/2 16143 Hz, mouse -> PS/2 16143 Hz, DATA = uio[0], CLK = uio[5]: 10 frames, every start, parity and stop bit right  [0.16 s of bus, 18 s]
ok   175 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[6], SCL = uio[3]: 46 bytes, 11 of 11 addresses acknowledged  [0.04 s of bus, 5 s]
ok   176 CAN 83333 bit/s -> CAN 83134 bit/s, RX = uio[7]: 9 frames with the right CRC-15  [0.07 s of bus, 8 s]
ok   177 PS/2 11993 Hz, keyboard -> PS/2 11993 Hz, DATA = uio[3], CLK = uio[0]: 10 frames, every start, parity and stop bit right  [0.43 s of bus, 48 s]
ok   178 PS/2 16037 Hz, mouse -> PS/2 16037 Hz, DATA = uio[0], CLK = uio[3]: 10 frames, every start, parity and stop bit right  [0.14 s of bus, 16 s]
ok   179 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[5], SCL = uio[0]: 40 bytes, 9 of 9 addresses acknowledged  [0.05 s of bus, 6 s]
ok   180 I2C 294973 Hz -> I2C 294982 Hz, SDA = uio[4], SCL = uio[1]: 43 bytes, 11 of 11 addresses acknowledged  [0.05 s of bus, 6 s]
ok   181 CAN 500000 bit/s -> CAN 499769 bit/s, RX = uio[3]: 8 frames with the right CRC-15  [0.04 s of bus, 5 s]
ok   182 CAN 250000 bit/s -> CAN 250053 bit/s, RX = uio[1]: 9 frames with the right CRC-15  [0.06 s of bus, 7 s]
ok   183 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[6], SCL = uio[5]: 40 bytes, 10 of 10 addresses acknowledged  [0.06 s of bus, 7 s]
ok   184 I2C 100000 Hz -> I2C 100000 Hz, SDA = uio[2], SCL = uio[4]: 40 bytes, 9 of 9 addresses acknowledged  [0.05 s of bus, 6 s]
ok   185 UART 38400 baud 7O1 -> UART 7O1 38767 baud, TX = uio[0]: 40 frames, every parity and stop bit right  [0.11 s of bus, 14 s]
ok   186 PS/2 13743 Hz, mouse -> PS/2 13743 Hz, DATA = uio[4], CLK = uio[5]: 10 frames, every start, parity and stop bit right  [0.17 s of bus, 19 s]
ok   187 UART 3000000 baud 8E1 -> UART 8E1 2977566 baud, TX = uio[7]: 40 frames, every parity and stop bit right  [0.04 s of bus, 5 s]
ok   188 SPI mode 3 220245 Hz, 4 lines -> SPI mode 3 220244 Hz, CS = uio[7], SCK = uio[0], data A = uio[2], data B = uio[3]: 8 transfers, all of whole bytes  [0.04 s of bus, 6 s]
ok   189 PS/2 14675 Hz, mouse -> PS/2 14675 Hz, DATA = uio[3], CLK = uio[0]: 10 frames, every start, parity and stop bit right  [0.15 s of bus, 17 s]
ok   190 PS/2 14996 Hz, keyboard -> PS/2 14996 Hz, DATA = uio[7], CLK = uio[1]: 10 frames, every start, parity and stop bit right  [0.43 s of bus, 48 s]
ok   191 CAN 100000 bit/s -> CAN 99836 bit/s, RX = uio[5]: 8 frames with the right CRC-15  [0.06 s of bus, 6 s]
ok   192 I2C 400000 Hz -> I2C 400000 Hz, SDA = uio[1], SCL = uio[4]: 47 bytes, 10 of 10 addresses acknowledged  [0.05 s of bus, 6 s]
ok   193 SPI mode 1 107444 Hz, 4 lines -> SPI mode 1 107441 Hz, CS = uio[0], SCK = uio[5], data A = uio[2], data B = uio[4]: 8 transfers, all of whole bytes  [0.05 s of bus, 6 s]
ok   194 UART 6215 baud 8O1 -> UART 8O1 6195 baud, TX = uio[6]: 40 frames, every parity and stop bit right  [0.33 s of bus, 38 s]
FAIL 195 I2C 25998 Hz -> I2C 25997 Hz, SDA = uio[1], SCL = uio[3]: 40 bytes, 11 of 11 addresses acknowledged (wrong data: [(1, 114, True), (1, 26, True), (0, 139, True)])  [0.08 s of bus, 10 s]
ok   196 SPI mode 3 137811 Hz, 3 lines -> SPI mode 3 137817 Hz, CS = uio[1], SCK = uio[2], data A = uio[5]: 8 transfers, all of whole bytes  [0.05 s of bus, 6 s]
ok   197 NEC -> NEC, OUT = uio[2]: 1 frames, command and its inverse agree, 2 repeat codes  [0.59 s of bus, 65 s]
ok   198 PS/2 10993 Hz, mouse -> PS/2 10993 Hz, DATA = uio[6], CLK = uio[7]: 10 frames, every start, parity and stop bit right  [0.16 s of bus, 20 s]
ok   199 1-Wire -> 1-Wire, DQ = uio[4]: 6 resets, 3 serial numbers with the right CRC-8  [0.15 s of bus, 17 s]
ok   200 NEC -> NEC, OUT = uio[4]: 1 frames, command and its inverse agree, 2 repeat codes  [0.75 s of bus, 86 s]
ok   201 Servo -> nothing  [1.98 s of bus, 220 s]
ok   202 Servo -> nothing  [1.98 s of bus, 222 s]
ok   203 Dht22 -> nothing  [0.87 s of bus, 98 s]
ok   204 Sent -> nothing  [2.06 s of bus, 228 s]
ok   205 Manchester -> nothing  [1.11 s of bus, 122 s]
ok   206 Manchester -> nothing  [0.08 s of bus, 9 s]
ok   207 Quadrature -> nothing  [0.29 s of bus, 34 s]
ok   208 Dht22 -> nothing  [0.92 s of bus, 102 s]
ok   209 Sent -> nothing  [1.11 s of bus, 122 s]
ok   210 Jtag -> nothing  [0.07 s of bus, 9 s]
ok   211 Quadrature -> nothing  [3.45 s of bus, 383 s]
ok   212 Servo -> nothing  [1.98 s of bus, 221 s]
ok   213 Pwm -> nothing  [2.19 s of bus, 243 s]
ok   214 Servo -> nothing  [1.98 s of bus, 223 s]
ok   215 Sirc -> nothing  [3.67 s of bus, 403 s]
ok   216 Sent -> nothing  [1.63 s of bus, 179 s]
ok   217 Servo -> nothing  [1.98 s of bus, 219 s]
ok   218 Noise -> nothing  [0.11 s of bus, 13 s]
ok   219 Manchester -> nothing  [0.23 s of bus, 25 s]
ok   220 Dht22 -> nothing  [0.99 s of bus, 109 s]
ok   221 Manchester -> nothing  [0.11 s of bus, 13 s]
ok   222 Quadrature -> nothing  [2.76 s of bus, 302 s]
ok   223 Sent -> nothing  [0.78 s of bus, 87 s]
ok   224 I2s -> nothing  [0.05 s of bus, 6 s]
ok   225 Manchester -> nothing  [1.62 s of bus, 178 s]
ok   226 Quadrature -> nothing  [0.29 s of bus, 33 s]
ok   227 Ws2812 -> nothing  [0.07 s of bus, 8 s]
ok   228 Servo -> nothing  [1.98 s of bus, 219 s]
ok   229 I2s -> nothing  [0.05 s of bus, 6 s]
ok   230 Dht22 -> nothing  [0.85 s of bus, 93 s]
ok   231 Pwm -> nothing  [0.08 s of bus, 9 s]
ok   232 Manchester -> nothing  [0.07 s of bus, 8 s]
ok   233 Jtag -> nothing  [0.07 s of bus, 8 s]
ok   234 Pwm -> nothing  [1.21 s of bus, 133 s]
ok   235 Ws2812 -> nothing  [1.09 s of bus, 124 s]
ok   236 Servo -> nothing  [1.98 s of bus, 224 s]
ok   237 I2s -> nothing  [0.05 s of bus, 6 s]
ok   238 Manchester -> nothing  [0.29 s of bus, 32 s]
ok   239 Quadrature -> nothing  [1.24 s of bus, 142 s]
ok   240 Ws2812 -> nothing  [0.08 s of bus, 9 s]
```
