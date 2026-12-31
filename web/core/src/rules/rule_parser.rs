use super::edge::{Edge, EdgeKind};
use super::limit_parser::LimitParser;
use super::name_joiner::NameJoiner;
use super::operator::Operator;
use super::quantity::QuantityKind;
use super::rule::{Measure, Rule, Selection};
use super::token::Token;
use super::token_reader::TokenReader;
use super::tokenizer::Tokenizer;
use crate::trace::Row;

/// The words that say what of a pin is measured.
const MEASURES: [&str; 6] = ["high", "low", "period", "edges", "rises", "falls"];

/// Parses the rules of a check.
pub struct RuleParser {
    /// The check's own pin, for a rule that names none.
    own_row: Option<Row>,
}

impl RuleParser {
    pub fn new(own_row: Option<Row>) -> Self {
        RuleParser { own_row }
    }

    /// One rule a line, or between `;`; `#` starts a comment.
    ///
    /// # Errors
    ///
    /// At the first rule that does not read, by its number.
    pub fn parse(&self, text: &str) -> Result<Vec<Rule>, String> {
        let without_comment = |line: &str| line.split('#').next().unwrap_or_default().to_string();
        let lines = text.split(['\n', ';']).map(without_comment).enumerate();
        lines
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(index, line)| {
                self.parse_rule(line.trim())
                    .map_err(|error| format!("rule {}: {error}", index + 1))
            })
            .collect()
    }
}

impl RuleParser {
    fn parse_rule(&self, line: &str) -> Result<Rule, String> {
        let (name, body) = split_name(line);
        let mut reader =
            TokenReader::new(NameJoiner::new(&Tokenizer::new(body).tokenize()?).join());
        let selection = parse_selection(&mut reader);
        let measure = self.parse_measure(&mut reader)?;
        let kind = measure.quantity_kind();
        if selection != Selection::Each && kind == QuantityKind::Count {
            return Err("longest and shortest are for times, not counts".into());
        }
        let limit = LimitParser::new(&mut reader, kind).parse()?;
        Ok(Rule {
            name: name.to_string(),
            selection,
            measure,
            limit,
        })
    }

    fn required_own_row(&self) -> Result<Row, String> {
        self.own_row
            .ok_or_else(|| "say which pin: gpio8 high >= 4us".into())
    }

    fn parse_measure(&self, reader: &mut TokenReader) -> Result<Measure, String> {
        match reader.read() {
            Some(Token::Word(word)) if MEASURES.contains(&word.as_str()) => {
                measure_of(self.required_own_row()?, &word)
            }
            Some(Token::Word(pin)) => parse_measure_of_pin(row_of(&pin)?, reader),
            Some(edge @ Token::Edge(..)) => parse_interval(&edge, reader),
            Some(other) => Err(format!("a rule starts with a pin or an edge, not {other}")),
            None => Err("an empty rule".into()),
        }
    }
}

/// The name before `:`, unless what is there compares.
fn split_name(line: &str) -> (&str, &str) {
    let is_name = |name: &str| !name.trim().is_empty() && !name.contains(['<', '>', '=', '±']);
    match line.split_once(':') {
        Some((name, body)) if is_name(name) => (name.trim(), body),
        _ => ("", line),
    }
}

fn parse_selection(reader: &mut TokenReader) -> Selection {
    let selection = match reader.next_token() {
        Some(Token::Word(word)) if word == "longest" || word == "max" => Selection::Longest,
        Some(Token::Word(word)) if word == "shortest" || word == "min" => Selection::Shortest,
        _ => return Selection::Each,
    };
    reader.read();
    selection
}

fn parse_measure_of_pin(row: Row, reader: &mut TokenReader) -> Result<Measure, String> {
    match reader.read() {
        Some(Token::Word(word)) => measure_of(row, &word),
        _ => Err("say what of the pin: high, low, period or edges".into()),
    }
}

fn measure_of(row: Row, word: &str) -> Result<Measure, String> {
    let edge = |kind| Edge { row, kind };
    match word {
        "high" => Ok(Measure::Between(edge(EdgeKind::Rise), edge(EdgeKind::Fall))),
        "low" => Ok(Measure::Between(edge(EdgeKind::Fall), edge(EdgeKind::Rise))),
        "period" => Ok(Measure::Between(edge(EdgeKind::Rise), edge(EdgeKind::Rise))),
        "edges" => Ok(Measure::Count(edge(EdgeKind::Any))),
        "rises" => Ok(Measure::Count(edge(EdgeKind::Rise))),
        "falls" => Ok(Measure::Count(edge(EdgeKind::Fall))),
        other => Err(format!(
            "'{other}': say high, low, period, edges, or an interval cs- -> sck+"
        )),
    }
}

fn parse_interval(first: &Token, reader: &mut TokenReader) -> Result<Measure, String> {
    let from = edge_of(first)?;
    if !reader.read_if(&Token::Operator(Operator::Arrow)) {
        return Err("an interval is two edges with -> between them: cs- -> sck+".into());
    }
    let second = reader.read().ok_or("the second edge is missing")?;
    Ok(Measure::Between(from, edge_of(&second)?))
}

fn edge_of(token: &Token) -> Result<Edge, String> {
    match token {
        Token::Edge(pin, kind) => Ok(Edge {
            row: row_of(pin)?,
            kind: *kind,
        }),
        other => Err(format!("an edge should be here (cs-, sck+), not {other}")),
    }
}

fn row_of(pin: &str) -> Result<Row, String> {
    Row::from_name(pin)
        .ok_or_else(|| format!("'{pin}' is not a pin (gpio8, in8, sck, cs, mosi, miso, irq0)"))
}

#[cfg(test)]
mod tests {
    use super::super::limit::Limit;
    use super::*;

    fn parse(text: &str) -> Result<Vec<Rule>, String> {
        RuleParser::new(Some(Row::from_id(12))).parse(text)
    }

    fn edge(row: i64, kind: EdgeKind) -> Edge {
        Edge {
            row: Row::from_id(row),
            kind,
        }
    }

    #[test]
    fn a_rule_names_its_pin_its_measure_and_its_limit() {
        let rule = Rule {
            name: "t_low".into(),
            selection: Selection::Shortest,
            measure: Measure::Between(edge(9, EdgeKind::Fall), edge(9, EdgeKind::Rise)),
            limit: Limit::between(6.0, 60.0),
        };
        assert_eq!(
            parse("t_low: shortest gpio9 low 100ns..1us # setup"),
            Ok(vec![rule])
        );
    }

    #[test]
    fn an_interval_goes_from_pin_to_pin() {
        let rules = parse("GPIO 8 in+ -> gpio 9- >= 2us").expect("it reads");
        let measure = Measure::Between(edge(108, EdgeKind::Rise), edge(9, EdgeKind::Fall));
        assert_eq!(rules[0].measure, measure);
    }

    #[test]
    fn a_rule_with_no_pin_is_about_the_check_s_own() {
        let rules = parse("edges = 16").expect("it reads");
        assert_eq!(rules[0].measure, Measure::Count(edge(12, EdgeKind::Any)));
        let error = RuleParser::new(None).parse("edges = 16");
        assert_eq!(
            error,
            Err("rule 1: say which pin: gpio8 high >= 4us".to_string())
        );
    }

    #[test]
    fn an_empty_line_counts_but_is_no_rule() {
        let error = parse("high > 1;; # nothing\nbogus").expect_err("no such pin");
        assert!(error.starts_with("rule 4: 'bogus' is not a pin"), "{error}");
    }

    #[test]
    fn what_does_not_read_is_said() {
        let cases = [
            ("scl low >= 4.7us", "'scl' is not a pin"),
            ("gpio8 >= 3", "say what of the pin"),
            ("gpio8 wide >= 3", "'wide': say high, low"),
            (">= 3", "a rule starts with a pin or an edge, not '>='"),
            ("cs- sck+ > 1", "two edges with -> between"),
            ("cs- ->", "the second edge is missing"),
            (
                "cs- -> sck > 1",
                "an edge should be here (cs-, sck+), not 'sck'",
            ),
            ("longest edges = 3", "are for times, not counts"),
            ("name:", "an empty rule"),
        ];
        for (text, says) in cases {
            let error = parse(text).expect_err(text);
            assert!(error.contains(says), "{text}: {error}");
        }
    }
}
