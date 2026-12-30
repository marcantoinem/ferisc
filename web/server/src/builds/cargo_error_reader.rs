//! rustc's errors.

use serde_json::{Value, json};

/// The page's source in a worker crate.
const SOURCE_FILE: &str = "src/program.rs";

/// The longest edit that the label of its fix quotes.
const QUOTED_EDIT_BYTES: usize = 40;

/// Reads rustc's errors in cargo's JSON messages.
pub struct CargoErrorReader<'a> {
    /// Lines of the page's source: those after are the appended call.
    source_line_count: usize,
    call: &'a str,
}

impl<'a> CargoErrorReader<'a> {
    pub fn new(source_line_count: usize, call: &'a str) -> Self {
        CargoErrorReader {
            source_line_count,
            call,
        }
    }

    /// The errors in the page's source by line, those in the appended call at
    /// line 0. Each is `{line, column, message}` and what the page needs to
    /// show it as a terminal does: `title` and `code`, `marks` (spans to
    /// underline, the primary first), `fixes` (rustc's suggestions, as edits
    /// of the source) and `rendered` (rustc's own text, with ANSI colours).
    pub fn read(&self, messages: &str) -> Vec<Value> {
        let messages = messages
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok());
        messages
            .filter(is_error)
            .map(|message| self.to_error(&message["message"]))
            .collect()
    }
}

impl CargoErrorReader<'_> {
    fn to_error(&self, message: &Value) -> Value {
        let title = message["message"].as_str().unwrap_or_default();
        let primary = items(&message["spans"])
            .find(|span| span["is_primary"] == true && span["file_name"] == SOURCE_FILE);
        let label = primary
            .and_then(|span| span["label"].as_str())
            .unwrap_or_default();
        let place = primary.map_or((0, 0), |span| {
            (number(&span["line_start"]), number(&span["column_start"]))
        });
        let mut lines = vec![with_label(title, label)];
        lines.extend(items(&message["children"]).filter_map(note));
        let text = lines.join("\n");
        let ((line, column), text) = match place.0 > self.source_line_count as u64 {
            true => ((0, 0), format!("in the call `{}`: {text}", self.call)),
            false => (place, text),
        };
        let rendered = message["rendered"].as_str().unwrap_or_default();
        let fixes: Vec<Value> = items(&message["children"])
            .filter_map(|child| self.fix(child))
            .collect();
        json!({
            "line": line,
            "column": column,
            "message": text,
            "title": title,
            "code": message["code"]["code"].as_str().unwrap_or_default(),
            "marks": self.marks(message),
            "fixes": fixes,
            "rendered": rendered.replace(SOURCE_FILE, "program.rs"),
        })
    }

    fn is_in_source(&self, span: &Value) -> bool {
        let ends_in = |line: u64| line <= self.source_line_count as u64;
        span["file_name"] == SOURCE_FILE && span["line_end"].as_u64().is_some_and(ends_in)
    }

    fn marks(&self, message: &Value) -> Vec<Value> {
        let spans = items(&message["spans"]).filter(|span| self.is_in_source(span));
        let mut marks: Vec<Value> = spans.map(mark).collect();
        marks.sort_by_key(|mark| mark["primary"] != true);
        marks
    }

    /// One fix for each suggestion that rustc would apply: every edit is
    /// inside the source.
    fn fix(&self, child: &Value) -> Option<Value> {
        let text = child["message"].as_str()?;
        let spans: Vec<&Value> = items(&child["spans"])
            .filter(|span| span["suggested_replacement"].is_string())
            .collect();
        if spans.is_empty() || !spans.iter().all(|span| self.is_in_source(span)) {
            return None;
        }
        let edits: Vec<Value> = spans.into_iter().map(edit).collect();
        Some(json!({ "label": fix_label(text, &edits), "edits": edits }))
    }
}

/// The message of an error, but the last one, which only counts them.
fn is_error(message: &Value) -> bool {
    let title = message["message"]["message"].as_str().unwrap_or_default();
    message["reason"] == "compiler-message"
        && message["message"]["level"] == "error"
        && !title.starts_with("aborting due to")
}

fn items(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

fn number(value: &Value) -> u64 {
    value.as_u64().unwrap_or(0)
}

fn with_label(title: &str, label: &str) -> String {
    match label {
        "" => title.to_string(),
        _ => format!("{title}: {label}"),
    }
}

/// A note or a help that follows an error.
fn note(child: &Value) -> Option<String> {
    let text = child["message"].as_str()?;
    Some(format!(
        "{}: {text}",
        child["level"].as_str().unwrap_or("note")
    ))
}

fn mark(span: &Value) -> Value {
    json!({
        "line": span["line_start"], "column": span["column_start"],
        "end_line": span["line_end"], "end_column": span["column_end"],
        "label": span["label"].as_str().unwrap_or_default(),
        "primary": span["is_primary"] == true,
    })
}

fn edit(span: &Value) -> Value {
    json!({
        "line": span["line_start"], "column": span["column_start"],
        "end_line": span["line_end"], "end_column": span["column_end"],
        "text": span["suggested_replacement"],
    })
}

/// rustc's text, and what the edits write when it is short and the text does
/// not quote it.
fn fix_label(text: &str, edits: &[Value]) -> String {
    let written = edits
        .iter()
        .map(|edit| edit["text"].as_str().unwrap_or_default().trim());
    let written = written
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if written.is_empty()
        || written.len() > QUOTED_EDIT_BYTES
        || text.contains(&format!("`{written}`"))
    {
        return text.to_string();
    }
    format!("{text}: `{written}`")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One error at `line`, with a help that would write `replacement` there.
    fn read(line: u32, replacement: &str) -> Vec<Value> {
        let span = json!({
            "is_primary": true, "file_name": "src/program.rs", "line_start": line,
            "line_end": line, "column_start": 9, "column_end": 10, "label": "not found",
        });
        let mut edit = span.clone();
        edit["suggested_replacement"] = json!(replacement);
        let error = json!({"reason": "compiler-message", "message": {
            "level": "error", "message": "cannot find value `q`", "spans": [span],
            "rendered": "--> src/program.rs:4:9", "code": {"code": "E0425"},
            "children": [{"level": "help", "message": "a similar name exists", "spans": [edit]}],
        }});
        let count = json!({"reason": "compiler-message", "message": {
            "level": "error", "message": "aborting due to 1 previous error",
        }});
        let finished = json!({"reason": "build-finished"});
        let messages = format!("{error}\n   Compiling\n{count}\n{finished}\n");
        CargoErrorReader::new(10, "tx(8)").read(&messages)
    }

    #[test]
    fn an_error_is_at_its_line() {
        let errors = read(4, "p");
        assert_eq!(errors.len(), 1);
        assert_eq!(
            (&errors[0]["line"], &errors[0]["column"]),
            (&json!(4), &json!(9))
        );
        let message = "cannot find value `q`: not found\nhelp: a similar name exists";
        assert_eq!(errors[0]["message"], message);
        assert_eq!(errors[0]["rendered"], "--> program.rs:4:9");
    }

    #[test]
    fn an_error_in_the_call_is_on_no_line() {
        let errors = read(30, "p");
        assert_eq!(errors[0]["line"], 0);
        assert_eq!(
            (&errors[0]["marks"], &errors[0]["fixes"]),
            (&json!([]), &json!([]))
        );
        let message = errors[0]["message"].as_str().expect("a message");
        assert!(
            message.starts_with("in the call `tx(8)`: cannot find"),
            "{message}"
        );
    }

    #[test]
    fn a_fix_quotes_a_short_edit() {
        let label = |replacement| read(4, replacement)[0]["fixes"][0]["label"].clone();
        assert_eq!(label("p"), "a similar name exists: `p`");
        assert_eq!(label(" "), "a similar name exists");
        assert_eq!(label(&"p".repeat(41)), "a similar name exists");
    }
}
