//! 10BASE-T programs of `ferisc::programs::ethernet` on the whole chip at
//! 60 MHz: the transmitter's line against the 802.3 encoding, the receiver
//! on a generated line, and the two wired together.

mod bench;

mod bridge;
mod line;
mod usb;
mod wireshark;
