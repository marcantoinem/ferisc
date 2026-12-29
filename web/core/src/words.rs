//! Words from text, as the console and the devices take them: numbers
//! (`66`, `-1`, `0x41`, `0b1010`, `_` allowed) and strings (`'hi'`, `"hi"`:
//! one word per character).

pub fn parse(text: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == '\'' || c == '"' {
            for (_, d) in chars.by_ref() {
                if d == c {
                    break;
                }
                out.push(d as u32);
            }
        } else if c.is_ascii_digit() || (c == '-' && chars.peek().is_some_and(|(_, d)| d.is_ascii_digit())) {
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = chars.peek() {
                if d.is_ascii_alphanumeric() || d == '_' {
                    end = j + d.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            if let Some(v) = number(&text[i..end]) {
                out.push(v);
            }
        }
    }
    out
}

/// One number: decimal (maybe negative), `0x..` or `0b..`.
pub fn number(text: &str) -> Option<u32> {
    let t = text.trim().replace('_', "").to_ascii_lowercase();
    if let Some(h) = t.strip_prefix("0x") {
        u32::from_str_radix(h, 16).ok()
    } else if let Some(b) = t.strip_prefix("0b") {
        u32::from_str_radix(b, 2).ok()
    } else if let Some(n) = t.strip_prefix('-') {
        n.parse::<u32>().ok().map(|v| v.wrapping_neg())
    } else {
        t.parse().ok()
    }
}

/// `0x0000002a`, with `digits` hex digits.
pub fn hex(v: u32, digits: usize) -> String {
    format!("0x{v:0digits$x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_strings() {
        assert_eq!(parse("0x41, 66 'hi' -1 0b1010 1_000"), [0x41, 66, 104, 105, u32::MAX, 10, 1000]);
        assert_eq!(parse("\"A\""), [65]);
        assert_eq!(parse("set pins"), Vec::<u32>::new());
        assert_eq!(hex(42, 8), "0x0000002a");
    }
}
