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
    let words: Vec<_> = text.split_whitespace().map(word_levels).collect();
    words.join(&[false; 7][..])
}

fn word_levels(word: &str) -> Vec<bool> {
    let letters: Vec<_> = word.chars().map(letter_levels).collect();
    letters.join(&[false; 3][..])
}

fn letter_levels(letter: char) -> Vec<bool> {
    let entry = TABLE.iter().find(|e| e.0 == letter.to_ascii_uppercase());
    let (_, code) = entry.unwrap_or_else(|| panic!("morse: no code for {letter:?}"));
    let symbols: Vec<_> = code.chars().map(|symbol| vec![true; if symbol == '-' { 3 } else { 1 }]).collect();
    symbols.join(&false)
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
    for &(on, length) in runs {
        let half_units = length * 2 / unit;
        match (on, half_units) {
            (true, ..4) => letter.push('.'),
            (true, _) => letter.push('-'),
            (false, ..4) => {}
            (false, ..10) => end_letter(&mut letter, &mut text),
            (false, _) => end_word(&mut letter, &mut text),
        }
    }
    end_letter(&mut letter, &mut text);
    text.trim_end().to_string()
}

/// Moves the `letter` read, if any, to `text`; `?` for an unknown code.
fn end_letter(letter: &mut String, text: &mut String) {
    if letter.is_empty() {
        return;
    }
    text.push(TABLE.iter().find(|e| e.1 == letter.as_str()).map_or('?', |e| e.0));
    letter.clear();
}

fn end_word(letter: &mut String, text: &mut String) {
    end_letter(letter, text);
    if !text.is_empty() {
        text.push(' ');
    }
}
