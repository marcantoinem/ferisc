//! Outside judge: Wireshark's dissectors (`tshark`, in `nix develop .#sim`)
//! read the frames the chip sent and received. They check the Ethernet frame
//! check sequence, which the chip's line coder computes, and the IPv4 and
//! UDP checksums of the frames' contents.

use crate::bench::*;

/// An Ethernet II frame carrying an IPv4 UDP datagram of `payload` bytes,
/// padded to the 60-byte minimum, without its FCS.
fn ip_frame(seed: u8, payload: usize) -> Vec<u8> {
    let mut data = frame(seed, payload + 14)[14..].to_vec();
    data.truncate(payload);
    let (src, dst) = ([192u8, 168, 7, 10], [192u8, 168, 7, 20 + seed]);
    let udp_len = (8 + payload) as u16;
    let mut udp = [5000u16.to_be_bytes(), 6000u16.to_be_bytes(), udp_len.to_be_bytes(), [0, 0]].concat();
    udp.extend(&data);
    let sum = |bytes: &[u8], init: u32| {
        let mut s = bytes.chunks(2).fold(init, |s, c| s + (u32::from(c[0]) << 8 | u32::from(*c.get(1).unwrap_or(&0))));
        while s > 0xFFFF {
            s = (s & 0xFFFF) + (s >> 16);
        }
        !(s as u16)
    };
    let pseudo = [&src[..], &dst[..], &[0, 17], &udp_len.to_be_bytes()[..]].concat();
    let udp_sum = sum(&udp, u32::from(!sum(&pseudo, 0)));
    udp[6..8].copy_from_slice(&udp_sum.to_be_bytes());
    let total = (20 + udp.len()) as u16;
    let mut ip = vec![0x45, 0, total.to_be_bytes()[0], total.to_be_bytes()[1], 0x12, seed, 0x40, 0, 64, 17, 0, 0];
    ip.extend(src);
    ip.extend(dst);
    let ip_sum = sum(&ip, 0);
    ip[10..12].copy_from_slice(&ip_sum.to_be_bytes());
    let mut bytes = vec![0x02, 0x00, 0x5E, 0x10, 0x00, 0x20 + seed];
    bytes.extend([0x02, 0x00, 0x5E, 0x10, 0x00, seed]);
    bytes.extend([0x08, 0x00]);
    bytes.extend(ip);
    bytes.extend(udp);
    bytes.resize(bytes.len().max(60), 0);
    bytes
}

/// Writes `frames` (with their FCS) to a pcap file and returns one line of
/// tshark's fields per frame: destination, source, EtherType, FCS status,
/// IPv4 and UDP checksum status, UDP payload.
fn tshark(name: &str, frames: &[Vec<u8>]) -> Vec<String> {
    let mut pcap = Vec::new();
    for w in [0xA1B2_C3D4u32] {
        pcap.extend(w.to_le_bytes());
    }
    pcap.extend(2u16.to_le_bytes());
    pcap.extend(4u16.to_le_bytes());
    pcap.extend([0u8; 8]);
    pcap.extend(65535u32.to_le_bytes());
    pcap.extend(1u32.to_le_bytes()); // LINKTYPE_ETHERNET
    for (i, f) in frames.iter().enumerate() {
        pcap.extend((i as u32).to_le_bytes());
        pcap.extend(0u32.to_le_bytes());
        pcap.extend((f.len() as u32).to_le_bytes());
        pcap.extend((f.len() as u32).to_le_bytes());
        pcap.extend(f);
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tshark");
    std::fs::create_dir_all(&dir).expect("pcap directory");
    let file = dir.join(format!("{name}.pcap"));
    std::fs::write(&file, pcap).expect("pcap file");
    let out = std::process::Command::new("tshark")
        .arg("-r")
        .arg(&file)
        .args(["-o", "eth.fcs:Always", "-o", "eth.check_fcs:TRUE", "-o", "ip.check_checksum:TRUE", "-o", "udp.check_checksum:TRUE"])
        .args(["-T", "fields", "-E", "separator=,"])
        .args(["-e", "eth.dst", "-e", "eth.src", "-e", "eth.type", "-e", "eth.fcs.status", "-e", "ip.checksum.status", "-e", "udp.checksum.status", "-e", "data.data"])
        .output()
        .expect("tshark: run the tests in `nix develop .#sim`");
    assert!(out.status.success(), "tshark: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("UTF-8").lines().map(String::from).collect()
}

/// What tshark should say of a good frame from [`ip_frame`].
fn tshark_good(frame: &[u8]) -> String {
    let mac = |m: &[u8]| m.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(":");
    let payload_len = usize::from(u16::from_be_bytes([frame[38], frame[39]])) - 8;
    let payload: String = frame[42..42 + payload_len].iter().map(|b| format!("{b:02x}")).collect();
    format!("{},{},0x0800,{GOOD},{GOOD},{GOOD},{payload}", mac(&frame[..6]), mac(&frame[6..12]))
}

/// tshark's values for a checksum it verified and found good or bad
/// (`PROTO_CHECKSUM_E_GOOD`, `_BAD`).
const GOOD: &str = "1";

const BAD: &str = "0";

/// Decodes the transmitter's pair as a receiver would, from the 802.3 rules
/// alone: half bits of `HALF` clocks from the first one off idle, a bit
/// being the level of its second half (TD+ high: 1), up to the end of
/// transmission; then the bytes after the start frame delimiter, least
/// significant bit first.
fn decode_pair(samples: &[u8]) -> Vec<u8> {
    let first = samples.iter().position(|&s| s != 0).expect("a frame");
    let half = |k: usize| samples.get(first + k * HALF + HALF / 2).copied().unwrap_or(0);
    let mut bits = Vec::new();
    for k in 0.. {
        let (a, b) = (half(2 * k), half(2 * k + 1));
        if a == 0 || b == 0 || a == b {
            break;
        }
        bits.push(b == HIGH);
    }
    let sfd = bits.windows(2).position(|w| w[0] && w[1]).expect("start frame delimiter") + 2;
    bits[sfd..].chunks_exact(8).map(|c| c.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x))).collect()
}

#[test]
fn tshark_reads_sent_and_received_frames() -> TestResult {
    let frames: Vec<Vec<u8>> = [(1u8, 18usize), (2, 100), (3, 400), (4, 1472)].iter().map(|&(s, n)| ip_frame(s, n)).collect();
    // Sent: the transmitter's line, decoded by the rules of 802.3.
    let mut sent = Vec::new();
    {
        let mut h = new_chip()?;
        let pair = transmitter(&mut h);
        h.enable(0b0001);
        h.ticks(100);
        for f in &frames {
            let start = pair.borrow().len();
            send(&mut h, &pair, f);
            h.ticks((64 + 8 * (f.len() + 4)) * 2 * HALF + 1200);
            sent.push(decode_pair(&pair.borrow()[start..]));
        }
    }
    let got = tshark("ethernet_tx", &sent);
    assert_eq!(got, frames.iter().map(|f| tshark_good(f)).collect::<Vec<_>>());
    // The judge is not blind: one bit off in a frame, and its FCS (and the
    // UDP checksum) are bad.
    let mut broken = sent[1].clone();
    broken[50] ^= 0x10;
    let verdict = tshark("ethernet_tx_broken", &[broken]);
    let fields: Vec<&str> = verdict[0].split(',').collect();
    assert_eq!((fields[3], fields[5]), (BAD, BAD), "{verdict:?}");
    // Received: what the receiver hands the host, from a line it decodes.
    let (levels, data_starts) = line(&frames, 0, 0);
    let mut h = new_chip()?;
    receiver(&mut h);
    h.set_quad(true);
    let origin = Rc::new(RefCell::new(None::<u64>));
    let at = origin.clone();
    drive_line(&mut h, move |_, cycle| {
        let start = *at.borrow_mut().get_or_insert(cycle);
        levels.get((cycle - start) as usize).copied().unwrap_or(false)
    });
    h.enable(0b0010);
    let origin = origin.borrow().unwrap_or(h.cycle());
    let received: Vec<Vec<u8>> = (0..frames.len()).map(|i| receive(&mut h, Some(origin + data_starts[i])).0).collect();
    let got = tshark("ethernet_rx", &received);
    assert_eq!(got, frames.iter().map(|f| tshark_good(f)).collect::<Vec<_>>());
    Ok(())
}
