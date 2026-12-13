//! Morse code (CW keying of a transmitter, a buzzer or a lamp): the host
//! turns text into levels for [`parallel::out`](super::parallel::out),
//! one sample per unit (a dot); [`decode`] reads the runs that
//! [`pulse::levels`](super::pulse::levels) measures on a keyed line.

const TABLE: [(char, &str); 36] = [
    ('A', ".-"), ('B', "-..."), ('C', "-.-."), ('D', "-.."), ('E', "."), ('F', "..-."), ('G', "--."),
    ('H', "...."), ('I', ".."), ('J', ".---"), ('K', "-.-"), ('L', ".-.."), ('M', "--"), ('N', "-."),
    ('O', "---"), ('P', ".--."), ('Q', "--.-"), ('R', ".-."), ('S', "..."), ('T', "-"), ('U', "..-"),
    ('V', "...-"), ('W', ".--"), ('X', "-..-"), ('Y', "-.--"), ('Z', "--.."), ('0', "-----"),
    ('1', ".----"), ('2', "..---"), ('3', "...--"), ('4', "....-"), ('5', "....."), ('6', "-...."),
    ('7', "--..."), ('8', "---.."), ('9', "----."),
];

/// Key levels, one per unit, of `text` (letters, digits and spaces): a dot
/// is 1 unit on, a dash 3, with 1 unit off between them, 3 between
/// letters and 7 between words.
pub fn encode(text: &str) -> Vec<bool> {
    let mut levels: Vec<bool> = Vec::new();
    for (w, word) in text.split_whitespace().enumerate() {
        if w > 0 {
            levels.extend([false; 7]);
        }
        for (l, c) in word.chars().enumerate() {
            let code = TABLE.iter().find(|e| e.0 == c.to_ascii_uppercase()).unwrap_or_else(|| panic!("morse: no code for {c:?}")).1;
            if l > 0 {
                levels.extend([false; 3]);
            }
            for (s, symbol) in code.chars().enumerate() {
                if s > 0 {
                    levels.push(false);
                }
                levels.extend(std::iter::repeat_n(true, if symbol == '-' { 3 } else { 1 }));
            }
        }
    }
    levels
}

/// Words for [`parallel::out`](super::parallel::out) with a width of 1,
/// the key off before and after.
pub fn words(text: &str) -> Vec<u32> {
    let mut levels = vec![0u32; 7];
    levels.extend(encode(text).into_iter().map(u32::from));
    levels.extend([0; 7]);
    super::parallel::pack(1, &levels)
}

/// Text from key runs, as (on, length), with a unit of `unit` (the same
/// time base): runs under 2 units are dots or gaps between symbols,
/// under 5 dashes or gaps between letters, longer ones gaps between words.
pub fn decode(runs: &[(bool, u32)], unit: u32) -> String {
    let mut text = String::new();
    let mut letter = String::new();
    let flush = |letter: &mut String, text: &mut String| {
        if !letter.is_empty() {
            text.push(TABLE.iter().find(|e| e.1 == letter.as_str()).map_or('?', |e| e.0));
            letter.clear();
        }
    };
    for &(on, length) in runs {
        let units = length * 2 / unit; // in half units
        if on {
            letter.push(if units < 4 { '.' } else { '-' });
        } else if units >= 4 {
            flush(&mut letter, &mut text);
            if units >= 10 && !text.is_empty() {
                text.push(' ');
            }
        }
    }
    flush(&mut letter, &mut text);
    text.trim_end().to_string()
}
