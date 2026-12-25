//! A view spread over the program's streams (ROADMAP III item 8, design record §73), as Lanes and
//! Orbit are. Each stream that counts is passed to the view by name, as `running(f, a_t)` takes
//! `f` (README V.E). The passing is done by a stream VISN adds after the program and the view,
//! whose inputs are the spread's names: the names are bound only inside it, so they neither
//! shadow nor capture a name of the program.

use crate::family::is_name;
use crate::scene::{Cx, Member, Reason, Request, SceneStream, after, entry_from, heads, no_value};
use crate::span::{error, warning};
use crate::vocabulary::{did_you_mean, suggestions};
use isn::api::{Coordinate, Diagnostic, Model, Number, Reading, Severity, StreamOutline, Value};
use num_rational::BigRational;

/// The names a view reads a stream and its index by, and the streams that count, when the
/// request lists them.
pub(crate) struct Over<'a> {
    pub stream: &'a str,
    pub index: Option<&'a str>,
    pub selection: Option<&'a [String]>,
}

pub(crate) fn spread(cx: &mut Cx, model: &Model, req: &Request, over: &Over, at: &Coordinate) {
    if !names(cx, over) {
        return;
    }
    let texts = cx.texts;
    let outline = model.outline();
    let program: Vec<&str> = outline
        .streams
        .iter()
        .filter(|s| s.name_span.start < cx.program)
        .map(|s| s.name.as_str())
        .collect();
    let selection = over.selection.map(|names| {
        let mut chosen: Vec<&str> = Vec::new();
        for name in names {
            if chosen.contains(&name.as_str()) {
                continue;
            }
            if outline.streams.iter().any(|s| s.name == *name) {
                chosen.push(name);
            } else {
                let near = suggestions(name, program.iter().copied());
                cx.push(error(
                    "unknown-stream",
                    format!("`{name}` is not a stream in the program"),
                    None,
                    did_you_mean(&near).into_iter().collect(),
                ));
            }
        }
        chosen
    });
    let view = view_name(&req.query);
    let taken = [
        texts.source,
        &req.query,
        over.stream,
        over.index.unwrap_or(""),
    ];
    let wrapper = Wrapper::new(&taken, over, &req.query);
    let inputs = view_inputs(req, &wrapper, &taken, at);
    let mut counted: Vec<&StreamOutline> = Vec::new();
    let mut rest: Vec<(&StreamOutline, Reason)> = Vec::new();
    for s in &outline.streams {
        let reason = if s.name_span.start >= cx.program || view.head == Some(s.name.as_str()) {
            Some(Reason::View)
        } else if inputs.contains(&s.name) {
            Some(Reason::ViewInput)
        } else {
            inputs_of(s)
        };
        match (reason, &selection) {
            (Some(r), _) => rest.push((s, r)),
            (None, Some(chosen)) if !chosen.contains(&s.name.as_str()) => {
                rest.push((s, Reason::NotSelected))
            }
            (None, _) => counted.push(s),
        }
    }
    if let Some(chosen) = &selection {
        counted.sort_by_key(|s| chosen.iter().position(|n| *n == s.name));
    }
    if counted.is_empty() {
        let mut notes: Vec<String> = rest.iter().map(|(s, r)| note(&s.name, *r)).collect();
        if notes.is_empty() {
            notes.push("note: the program defines no streams".into());
        }
        cx.push(error(
            "no-streams",
            format!("{} has nothing to draw: no eligible streams", view.shown),
            Some((texts.query(), "no streams")),
            notes,
        ));
    } else {
        let members = Model::compile(&after(texts.source, &wrapper.text));
        for d in members.diagnostics() {
            if !model.diagnostics().contains(d) {
                cx.push(d.clone());
            }
        }
        let read = Read {
            model,
            members: &members,
            req,
            at,
            view: &view.shown,
        };
        for (i, s) in counted.iter().enumerate() {
            let call = wrapper.call(&s.name, &i.to_string());
            let reason = read.member(cx, s, i, &call);
            cx.streams.push(SceneStream {
                name: s.name.clone(),
                index: Some(i),
                reason,
                from: Some(s.name_span),
                endpoints: endpoints(model, texts.source, s, req.budget),
            });
        }
    }
    for (s, r) in rest {
        cx.streams.push(SceneStream {
            name: s.name.clone(),
            index: None,
            reason: Some(r),
            from: Some(s.name_span),
            endpoints: None,
        });
    }
}

/// The stream that passes each stream to the view: its inputs are the spread's names, and its
/// one entry reads the query. Its own name is in no text, so it shadows and captures nothing.
struct Wrapper {
    name: String,
    /// Whether it takes an index as well as the stream.
    indexed: bool,
    text: String,
}

impl Wrapper {
    fn new(taken: &[&str], over: &Over, query: &str) -> Wrapper {
        let name = fresh("member", taken);
        let params = match over.index {
            Some(index) => format!("{}, {index}", over.stream),
            None => over.stream.to_string(),
        };
        // The query goes on lines of its own, so a comment at its end cannot hide the `)`.
        let text = format!("{name}({params}) {{\n    [=>] : ({query}\n    ),\n}}\n");
        Wrapper {
            name,
            indexed: over.index.is_some(),
            text,
        }
    }

    /// The call that reads the view for `stream`, at `index` when the view takes one.
    fn call(&self, stream: &str, index: &str) -> String {
        match self.indexed {
            true => format!("{}({stream}, {index})", self.name),
            false => format!("{}({stream})", self.name),
        }
    }
}

/// What every member is read with.
struct Read<'a> {
    model: &'a Model,
    /// The program, the view and the wrapper.
    members: &'a Model,
    req: &'a Request,
    at: &'a Coordinate,
    /// The view, as messages name it.
    view: &'a str,
}

impl Read<'_> {
    /// Reads the view for one stream that counts, and says why it draws nothing, if it does not.
    fn member(&self, cx: &mut Cx, s: &StreamOutline, index: usize, call: &str) -> Option<Reason> {
        let (at, budget) = (self.at, self.req.budget);
        let reading = self.model.query(&s.name).ok().map(|q| q.read(at, budget));
        // Arithmetic on no value is an error (README II.D), so a stream with no value here is
        // left out before the view reads it: a gap in the stream is a gap in the view.
        if reading.as_ref().is_some_and(no_value) {
            return Some(Reason::NoValue);
        }
        let (diagnostics, marks) = cx.apart(|cx| match self.members.query(call) {
            Ok(q) => cx.view(
                &q.read(at, budget),
                Some(Member::Stream {
                    stream: s.name.clone(),
                    index,
                }),
            ),
            Err(ds) => ds.into_iter().for_each(|d| cx.push(d)),
        });
        let block = matches!(
            reading,
            Some(Reading::Value {
                value: Value::Block { .. },
                ..
            })
        );
        let errors: Vec<&Diagnostic> = diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        if !block || errors.is_empty() {
            cx.keep(diagnostics, marks);
            return None;
        }
        let mut notes: Vec<String> = Vec::new();
        for d in errors {
            let n = format!("note: {}", d.message);
            if !notes.contains(&n) {
                notes.push(n);
            }
        }
        let label = reading.as_ref().and_then(entry_from).unwrap_or(s.name_span);
        cx.push(warning(
            "stream-not-a-number",
            format!(
                "`{}` reads a block at {}, and {} places numbers",
                s.name,
                at.number().display,
                self.view
            ),
            Some((label, "a block")),
            notes,
        ));
        Some(Reason::NotANumber)
    }
}

/// Checks the spread's names: each one a program could bind, and not the same name twice.
fn names(cx: &mut Cx, over: &Over) -> bool {
    for name in [Some(over.stream), over.index].into_iter().flatten() {
        if !is_name(name) {
            cx.push(error(
                "spread-name",
                format!("`{name}` is not a name a program can bind, so it cannot be spread"),
                None,
                Vec::new(),
            ));
            return false;
        }
    }
    if over.index == Some(over.stream) {
        cx.push(error(
            "spread-name",
            format!(
                "`{}` cannot name both the stream and its index",
                over.stream
            ),
            None,
            Vec::new(),
        ));
        return false;
    }
    true
}

/// Why a stream with inputs does not count: a stream that counts is read at the coordinate with
/// nothing else given.
fn inputs_of(s: &StreamOutline) -> Option<Reason> {
    let anchors = s.params.iter().filter(|p| p.anchor).count();
    match (anchors, s.params.len()) {
        (_, 0) => None,
        (a, n) if a == n => Some(Reason::Anchored),
        (0, _) => Some(Reason::Family),
        _ => Some(Reason::TakesInputs),
    }
}

/// The names the view's own text reads and does not define: its inputs, such as Orbit's `r` and
/// `turn`. The view is read without the program, through the wrapper, for a stand-in stream whose
/// value and index are free names of its own; the core lists what is left free, and the
/// stand-in's names are taken out. A view that is part of the program has no text of its own,
/// and so no inputs apart from the program.
fn view_inputs(req: &Request, wrapper: &Wrapper, taken: &[&str], at: &Coordinate) -> Vec<String> {
    let Some(view) = &req.view else {
        return Vec::new();
    };
    let mut taken = taken.to_vec();
    taken.push(&wrapper.text);
    let stand = fresh("stream", &taken);
    taken.push(&stand);
    let value = fresh("value", &taken);
    taken.push(&value);
    let index = fresh("index", &taken);
    let text = after(&after(view, &format!("{stand}: {value}\n")), &wrapper.text);
    let Ok(q) = Model::compile(&text).query(&wrapper.call(&stand, &index)) else {
        return Vec::new();
    };
    let mut atoms = Vec::new();
    free(&q.read(at, req.budget), &mut atoms);
    let mut names = heads(&atoms);
    names.retain(|n| ![&stand, &value, &index].contains(&n));
    names
}

/// The free atoms of a reading, as `isn::api` lists them, in every key of a block and every case.
fn free(r: &Reading, atoms: &mut Vec<String>) {
    match r {
        Reading::Value {
            value: Value::Expression(e),
            ..
        } => atoms.extend(e.names.iter().cloned()),
        Reading::Value {
            value: Value::Block { entries },
            ..
        } => entries.iter().for_each(|e| free(&e.reading, atoms)),
        Reading::Depends { names } => atoms.extend(names.iter().cloned()),
        Reading::Cases { cases } => {
            for c in cases {
                atoms.extend(c.when.iter().map(|w| w.name.clone()));
                free(&c.reading, atoms);
            }
        }
        _ => {}
    }
}

fn note(name: &str, reason: Reason) -> String {
    let why = match reason {
        Reason::Anchored => "takes an anchor",
        Reason::Family => "takes value inputs",
        Reason::TakesInputs => "takes inputs",
        Reason::View => "is part of the view",
        Reason::ViewInput => "is an input of the view",
        Reason::NotSelected => "is not in the request's `streams`",
        Reason::NoValue | Reason::NotANumber => unreachable!("only a stream that counts"),
    };
    format!("note: `{name}` {why}")
}

/// How messages name the view: the stream the query calls, as `orbit` in `orbit(f)`, or the
/// whole query when it calls none.
struct ViewName<'a> {
    head: Option<&'a str>,
    shown: String,
}

fn view_name(query: &str) -> ViewName<'_> {
    let q = query.trim();
    let end = q
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(q.len());
    let head = q[..end].strip_suffix("_t").unwrap_or(&q[..end]);
    if head.is_empty() || head.starts_with(|c: char| c.is_numeric()) {
        return ViewName {
            head: None,
            shown: format!("`{q}`"),
        };
    }
    ViewName {
        head: Some(head),
        shown: format!("`{head}`"),
    }
}

/// `base`, or `base` with the first number that makes it appear in none of `texts`: a name in
/// none of them can neither shadow nor capture one of theirs.
fn fresh(base: &str, texts: &[&str]) -> String {
    (0u64..)
        .map(|n| match n {
            0 => base.to_string(),
            n => format!("{base}{n}"),
        })
        .find(|name| texts.iter().all(|t| !t.contains(name.as_str())))
        .expect("a name in no text")
}

/// The finite ends of `s`'s scopes, in order, each read by the core: where the stream starts,
/// stops or changes entry. `None` when an end does not read as a number. An end at ∞ bounds
/// nothing, and is left out.
fn endpoints(
    model: &Model,
    text: &str,
    s: &StreamOutline,
    budget: Option<u64>,
) -> Option<Vec<Number>> {
    let mut ends: Vec<(BigRational, Number)> = Vec::new();
    for e in &s.entries {
        for end in scope_ends(text.get(e.scope.start..e.scope.end)?) {
            let n = model.coordinate(end, budget).ok()?.number();
            if matches!(n.key.as_str(), "inf" | "-inf") || ends.iter().any(|(_, m)| m.key == n.key)
            {
                continue;
            }
            // The float is for rendering; distinct exact coordinates can round to the same float.
            let order = if n.exact {
                Some(
                    n.key
                        .parse::<BigRational>()
                        .expect("ISN's canonical rational key"),
                )
            } else {
                BigRational::from_float(n.float)
            };
            if let Some(order) = order {
                ends.push((order, n));
            }
        }
    }
    ends.sort_by(|(a, _), (b, _)| a.cmp(b));
    Some(ends.into_iter().map(|(_, n)| n).collect())
}

/// The written ends of a scope (README VII.B, `scope ::= '[' ( sum ( '=>' sum? )? | '=>' sum? )
/// ']'`): `0_t` and `5_t` in `[0_t => 5_t]`, and `3_t` in `[3_t]`. An end left out, as in `[=>]`,
/// is unbounded. A shorthand entry has no scope text, so it covers everything. The catcher
/// `[undefined_t]` covers no coordinate (README II.D), so it has no ends.
fn scope_ends(scope: &str) -> Vec<&str> {
    let Some(inner) = scope.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Vec::new();
    };
    let mut depth = 0usize;
    let mut split = None;
    let mut chars = inner.char_indices();
    while let Some((i, c)) = chars.next() {
        let rest = &inner[i..];
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '/' if rest.starts_with("//") => {
                for (_, c) in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '=' if depth == 0 && rest.starts_with("=>") => {
                split = Some((i, "=>".len()));
                break;
            }
            '⇒' if depth == 0 => {
                split = Some((i, c.len_utf8()));
                break;
            }
            _ => {}
        }
    }
    let ends = match split {
        Some((i, arrow)) => vec![&inner[..i], &inner[i + arrow..]],
        None => {
            let point: String = inner
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .replace('ₜ', "_t");
            if point == "undefined_t" {
                return Vec::new();
            }
            vec![inner]
        }
    };
    ends.into_iter()
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scope_has_the_ends_it_writes() {
        assert_eq!(scope_ends("[0_t => 5_t]"), ["0_t", "5_t"]);
        assert_eq!(scope_ends("[0ₜ ⇒ 5ₜ]"), ["0ₜ", "5ₜ"]);
        assert_eq!(scope_ends("[3_t]"), ["3_t"]);
        assert_eq!(scope_ends("[=>]"), [] as [&str; 0]);
        assert_eq!(scope_ends("[⇒ -1_t]"), ["-1_t"]);
        assert_eq!(scope_ends("[a_t =>]"), ["a_t"]);
        assert_eq!(scope_ends(""), [] as [&str; 0]);
        assert_eq!(scope_ends("[undefinedₜ]"), [] as [&str; 0]);
        assert_eq!(
            scope_ends("[f({ k: [0_t => 1_t] : 2 }) => 4_t]"),
            ["f({ k: [0_t => 1_t] : 2 })", "4_t"]
        );
        assert_eq!(
            scope_ends("[1_t // from => here\n => 2_t]"),
            ["1_t // from => here", "2_t"]
        );
    }

    #[test]
    fn a_fresh_name_is_in_no_text() {
        assert_eq!(fresh("member", &["height", "lane(f, row)"]), "member");
        assert_eq!(fresh("member", &["member: 1\nmember1: 2", "f"]), "member2");
    }
}
