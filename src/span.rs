//! Places in the text, and diagnostics in the shape of `isn::api`, so a host shows VISN's
//! diagnostics exactly as it shows the core's.

use isn::api::{Diagnostic, Label, Origin, Severity, Span};

/// The texts a span can point into: the program, the query and the coordinate.
#[derive(Clone, Copy)]
pub(crate) struct Texts<'a> {
    pub source: &'a str,
    pub query: &'a str,
    pub at: &'a str,
}

impl<'a> Texts<'a> {
    fn text(&self, origin: Origin) -> &'a str {
        match origin {
            Origin::Source => self.source,
            Origin::Query => self.query,
            Origin::At => self.at,
        }
    }

    /// The part of `span` that is the word `word` at its start, as the key `fill` at the start of
    /// the entry `fill: mint`. `None` when the span does not start with that word.
    pub fn head(&self, span: &Span, word: &str) -> Option<Span> {
        let text = self.text(span.origin).get(span.start..span.end)?;
        let rest = text.strip_prefix(word)?;
        if rest.chars().next().is_some_and(word_char) {
            return None;
        }
        Some(Span {
            end: span.start + word.len(),
            end_line: span.line,
            end_col: span.col + word.encode_utf16().count(),
            ..*span
        })
    }

    /// The part of `span` that is the word `word` at its end, as `dto` at the end of `mark: dto`.
    pub fn tail(&self, span: &Span, word: &str) -> Option<Span> {
        let text = self.text(span.origin).get(span.start..span.end)?;
        let rest = text.strip_suffix(word)?;
        if word.is_empty() || rest.chars().next_back().is_some_and(word_char) {
            return None;
        }
        Some(Span {
            start: span.end - word.len(),
            line: span.end_line,
            col: span.end_col - word.encode_utf16().count(),
            ..*span
        })
    }

    /// All of the query: where a problem with the view as a whole is shown when no entry is to blame.
    pub fn query(&self) -> Span {
        whole(Origin::Query, self.query)
    }

    /// The name written after `mark:` in `span`, as `dot` in the entry `mark: dot` or in a block
    /// that holds it, with the span of that name.
    pub fn mark_word(&self, span: &Span) -> Option<(Span, &'a str)> {
        let text = self.text(span.origin);
        let part = text.get(span.start..span.end)?;
        let mut from = 0;
        while let Some(i) = part[from..].find("mark") {
            let start = from + i;
            from = start + "mark".len();
            if part[..start].chars().next_back().is_some_and(word_char) {
                continue;
            }
            let Some(after) = part[from..].trim_start().strip_prefix(':') else {
                continue;
            };
            let value = after.trim_start();
            let len = value.find(|c| !word_char(c)).unwrap_or(value.len());
            if len == 0 {
                continue;
            }
            let begin = span.start + part.len() - value.len();
            return Some((locate(span.origin, text, begin, begin + len), &value[..len]));
        }
        None
    }
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The span from `start` to `end` of `text`, with 1-based lines and UTF-16 columns, as
/// `isn::api` counts them.
fn locate(origin: Origin, text: &str, start: usize, end: usize) -> Span {
    let (line, col) = position(text, start);
    let (end_line, end_col) = position(text, end);
    Span {
        origin,
        start,
        end,
        line,
        col,
        end_line,
        end_col,
    }
}

fn position(text: &str, at: usize) -> (usize, usize) {
    let before = &text[..at];
    let last = before.rfind('\n').map_or(before, |i| &before[i + 1..]);
    (
        1 + before.matches('\n').count(),
        last.encode_utf16().count() + 1,
    )
}

/// A span over all of `text`.
fn whole(origin: Origin, text: &str) -> Span {
    locate(origin, text, 0, text.len())
}

/// An error with one primary label, or none when nothing in the text is to blame.
pub(crate) fn error(
    code: &str,
    message: String,
    at: Option<(Span, &str)>,
    notes: Vec<String>,
) -> Diagnostic {
    diagnostic(Severity::Error, code, message, at, notes)
}

/// A warning: the scene is drawn as it is, but the view may not say what was meant.
pub(crate) fn warning(
    code: &str,
    message: String,
    at: Option<(Span, &str)>,
    notes: Vec<String>,
) -> Diagnostic {
    diagnostic(Severity::Warning, code, message, at, notes)
}

fn diagnostic(
    severity: Severity,
    code: &str,
    message: String,
    at: Option<(Span, &str)>,
    notes: Vec<String>,
) -> Diagnostic {
    Diagnostic {
        severity,
        code: code.into(),
        message,
        labels: at
            .into_iter()
            .map(|(span, text)| Label {
                span,
                text: text.into(),
                primary: true,
            })
            .collect(),
        notes,
        fixes: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(origin: Origin, start: usize, end: usize, col: usize, end_col: usize) -> Span {
        Span {
            origin,
            start,
            end,
            line: 2,
            col,
            end_line: 2,
            end_col,
        }
    }

    #[test]
    fn head_and_tail_find_whole_words_and_count_utf16() {
        let texts = Texts {
            source: "v() {\n    [⇒] : { fill: mint },\n}\n",
            query: "v",
            at: "0",
        };
        // `fill: mint` starts 3 + 9 bytes into line 2, after `⇒`, which is 3 bytes and one UTF-16 unit.
        let entry = span(Origin::Source, 20, 30, 13, 23);
        assert_eq!(&texts.source[20..30], "fill: mint");
        assert_eq!(
            texts.head(&entry, "fill"),
            Some(span(Origin::Source, 20, 24, 13, 17))
        );
        assert_eq!(
            texts.tail(&entry, "mint"),
            Some(span(Origin::Source, 26, 30, 19, 23))
        );
        assert_eq!(texts.head(&entry, "fil"), None);
        assert_eq!(texts.tail(&entry, "int"), None);
        let texts = Texts {
            source: "v() {\n    [⇒] : { marker: 1, mark: dot },\n}\n",
            ..texts
        };
        let block = span(Origin::Source, 10, 43, 5, 36);
        assert_eq!(&texts.source[10..43], "[⇒] : { marker: 1, mark: dot },");
        assert_eq!(
            texts.mark_word(&block),
            Some((span(Origin::Source, 37, 40, 30, 33), "dot"))
        );
        assert_eq!(texts.mark_word(&span(Origin::Source, 10, 29, 5, 22)), None);
        assert_eq!(
            whole(Origin::Query, "a\nbc"),
            Span {
                origin: Origin::Query,
                start: 0,
                end: 4,
                line: 1,
                col: 1,
                end_line: 2,
                end_col: 3
            }
        );
    }
}
