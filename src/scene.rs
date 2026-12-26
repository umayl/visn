//! Scenes: what a view reads as at one coordinate, in a shape a renderer draws without knowing
//! ISN (docs/scene.md).

use crate::span::{Texts, error, warning};
use crate::vocabulary::{Dimension, Key, Mark, did_you_mean, either, suggestions};
use crate::{family, fill, streams};
use isn::api::{
    Coordinate, Diagnostic, Keyed, Label, Model, Number, Origin, Reading, Severity, Span, Value,
};
use serde::{Deserialize, Serialize};

/// The version of the scene shape. It changes when a field is renamed or removed, or changes
/// meaning, and when a new `kind` of key appears.
pub const SCENE_VERSION: u32 = 0;

/// One request: a program, a view to read and a coordinate to read it at.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub source: String,
    /// The view's own text, such as `views/lanes.isn`, read after the program. Without it, the
    /// view is a stream of the program.
    #[serde(default)]
    pub view: Option<String>,
    /// The view, such as `ball_view(0_t, 2)` or `star(k, 2)`.
    pub query: String,
    /// The coordinate, itself a value that must read as a number, as in `isn json`.
    pub at: String,
    /// The step budget for the coordinate and for each read; none means unlimited.
    #[serde(default)]
    pub budget: Option<u64>,
    /// Read the view more than once: for each point of a list, or for each stream.
    #[serde(default)]
    pub spread: Option<Spread>,
}

/// How a view is read more than once.
#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "SpreadFields")]
pub enum Spread {
    /// A family spread over a value input: `name` takes each point of the list `over` in turn,
    /// as star `k` takes each point of `sx`.
    Points { name: String, over: String },
    /// A view spread over the program's streams: `stream` takes each stream by name, and
    /// `index`, when given, its place among them, as Lanes' `f` and `row` do. `streams`, when
    /// given, is the streams that count, in order; otherwise every stream without inputs counts.
    Streams {
        stream: String,
        index: Option<String>,
        streams: Option<Vec<String>>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpreadFields {
    name: Option<String>,
    over: Option<String>,
    stream: Option<String>,
    index: Option<String>,
    streams: Option<Vec<String>>,
}

impl TryFrom<SpreadFields> for Spread {
    type Error = &'static str;

    fn try_from(f: SpreadFields) -> Result<Spread, Self::Error> {
        match f {
            SpreadFields {
                name: Some(name),
                over: Some(over),
                stream: None,
                index: None,
                streams: None,
            } => Ok(Spread::Points { name, over }),
            SpreadFields {
                name: None,
                over: None,
                stream: Some(stream),
                index,
                streams,
            } => Ok(Spread::Streams {
                stream,
                index,
                streams,
            }),
            _ => Err(
                "a spread has `name` and `over`, or `stream` with `index` and `streams` optional",
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scene {
    pub visn_scene: u32,
    /// The program's diagnostics, then the query's and the coordinate's, then VISN's.
    pub diagnostics: Vec<Diagnostic>,
    /// The coordinate the view was read at; `null` when it could not be read.
    pub at: Option<Number>,
    /// The dimensions the view uses: those some mark writes a position along, in x, y, z order.
    pub dimensions: Vec<Dimension>,
    /// With a spread over streams, every stream of the program and whether it counts; empty
    /// otherwise.
    pub streams: Vec<SceneStream>,
    pub marks: Vec<SceneMark>,
}

/// What a mark was read for.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Member {
    /// A member of a family: `k` = 1.
    Point { name: String, value: Number },
    /// A stream the view was read for, and its place among the streams that count.
    Stream { stream: String, index: usize },
}

/// One stream of the program, in a spread over streams.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SceneStream {
    pub name: String,
    /// Its place among the streams that count, from 0, which the view reads as `index`. `null`
    /// for a stream that does not count.
    pub index: Option<usize>,
    /// Why the stream draws nothing here; `null` when the view was read for it.
    pub reason: Option<Reason>,
    /// Its name where the program defines it.
    pub from: Option<Span>,
    /// For a stream that counts, the finite ends of its scopes, in order: where a trace of it
    /// breaks. `null` for a stream that does not count, or when an end does not read as a number.
    pub endpoints: Option<Vec<Number>>,
}

/// Why a stream draws nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// Its inputs are anchors, as `ball_view(x_t)`'s are.
    Anchored,
    /// Its inputs are values or streams, as a family's are.
    Family,
    /// It takes anchors and other inputs.
    TakesInputs,
    /// The view defines it, or the query calls it.
    View,
    /// The view's own text reads it and does not define it, as Orbit reads `r`: the program
    /// binds an input of the view.
    ViewInput,
    /// The request's `streams` leaves it out.
    NotSelected,
    /// It counts, and has no value at the coordinate.
    NoValue,
    /// It counts, and reads as a block, which the view cannot place.
    NotANumber,
}

/// One block a view read as: a mark, and every key the mark can have.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SceneMark {
    pub member: Option<Member>,
    /// `null` when the block names no mark, or names one VISN does not have.
    pub mark: Option<Mark>,
    /// Whether the renderer draws it: it has a mark, and every key the mark uses is usable.
    pub drawn: bool,
    /// The entry that wrote `mark`, or the block's entry when none did.
    pub from: Option<Span>,
    /// A position along x, y or z, in model units. An absent one is placed at the centre of the
    /// view along a dimension the scene uses (docs/scene.md VI).
    pub x: Prop,
    pub y: Prop,
    pub z: Prop,
    /// The other end of a line.
    pub x2: Prop,
    pub y2: Prop,
    pub z2: Prop,
    /// In model units, so it zooms with the camera: a dot's diameter, a line's stroke width, a
    /// text's em height. An absent size is drawn at the theme's size for the mark, which is the
    /// user's, not VISN's.
    pub size: Prop,
    /// An absent fill is painted in the theme's foreground.
    pub fill: Prop,
    pub text: Prop,
}

/// What one key of a mark holds.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Prop {
    /// The view did not write the key.
    Absent,
    Number {
        value: Number,
        from: Option<Span>,
    },
    /// A colour: gamma-encoded sRGB, each channel from 0 to 1.
    Rgb {
        r: Number,
        g: Number,
        b: Number,
        from: Option<Span>,
    },
    Text {
        text: String,
        from: Option<Span>,
    },
    /// The key has no value here: the core's reading, a gap, `undefined` or unknown coverage.
    #[serde(rename = "none")]
    NoValue {
        reading: Reading,
    },
    /// The key cannot be drawn; a diagnostic says why.
    Invalid {
        from: Option<Span>,
    },
}

impl Prop {
    /// Whether a mark that uses this key can be drawn. A fill with no value leaves the mark
    /// unpainted, not missing.
    fn usable(&self, key: Key) -> bool {
        match self {
            Prop::Absent | Prop::Number { .. } | Prop::Rgb { .. } | Prop::Text { .. } => true,
            Prop::NoValue { .. } => key == Key::Fill,
            Prop::Invalid { .. } => false,
        }
    }

    fn span_mut(&mut self) -> Option<&mut Option<Span>> {
        match self {
            Prop::Number { from, .. }
            | Prop::Rgb { from, .. }
            | Prop::Text { from, .. }
            | Prop::Invalid { from } => Some(from),
            Prop::Absent | Prop::NoValue { .. } => None,
        }
    }
}

impl SceneMark {
    fn new(member: Option<Member>, from: Option<Span>) -> SceneMark {
        SceneMark {
            member,
            mark: None,
            drawn: false,
            from,
            x: Prop::Absent,
            y: Prop::Absent,
            z: Prop::Absent,
            x2: Prop::Absent,
            y2: Prop::Absent,
            z2: Prop::Absent,
            size: Prop::Absent,
            fill: Prop::Absent,
            text: Prop::Absent,
        }
    }

    /// The key's slot; `mark` has none, as it is the mark itself.
    pub fn prop(&self, key: Key) -> Option<&Prop> {
        Some(match key {
            Key::Mark => return None,
            Key::X => &self.x,
            Key::Y => &self.y,
            Key::Z => &self.z,
            Key::X2 => &self.x2,
            Key::Y2 => &self.y2,
            Key::Z2 => &self.z2,
            Key::Size => &self.size,
            Key::Fill => &self.fill,
            Key::Text => &self.text,
        })
    }

    fn prop_mut(&mut self, key: Key) -> Option<&mut Prop> {
        Some(match key {
            Key::Mark => return None,
            Key::X => &mut self.x,
            Key::Y => &mut self.y,
            Key::Z => &mut self.z,
            Key::X2 => &mut self.x2,
            Key::Y2 => &mut self.y2,
            Key::Z2 => &mut self.z2,
            Key::Size => &mut self.size,
            Key::Fill => &mut self.fill,
            Key::Text => &mut self.text,
        })
    }

    /// The position keys the mark uses along `d`, each with whether the view left it out. Only a
    /// mark of a known kind has positions.
    fn positions(&self, d: Dimension) -> impl Iterator<Item = (Key, bool)> + '_ {
        self.mark
            .map_or(&[][..], Mark::keys)
            .iter()
            .filter(move |k| k.dimension() == Some(d))
            .map(|&k| (k, self.prop(k) == Some(&Prop::Absent)))
    }
}

/// The dimensions some mark writes a position along. A key with no value here is still written.
fn dimensions(marks: &[SceneMark]) -> Vec<Dimension> {
    Dimension::ALL
        .into_iter()
        .filter(|&d| {
            marks
                .iter()
                .any(|m| m.positions(d).any(|(_, absent)| !absent))
        })
        .collect()
}

/// Reads the view at the coordinate and returns its scene. Like `isn::api::respond`, it always
/// answers: what cannot be read becomes a diagnostic.
pub fn scene(req: &Request) -> Scene {
    let text = match &req.view {
        Some(view) => after(&req.source, view),
        None => req.source.clone(),
    };
    let model = Model::compile(&text);
    let mut cx = Cx {
        texts: Texts {
            source: &text,
            query: &req.query,
            at: &req.at,
        },
        program: req.source.len(),
        diagnostics: model.diagnostics().to_vec(),
        marks: Vec::new(),
        rebound: Vec::new(),
        streams: Vec::new(),
    };
    let (query, at) = match (
        model.query(&req.query),
        model.coordinate(&req.at, req.budget),
    ) {
        (Ok(q), Ok(c)) => (q, c),
        (q, c) => {
            cx.diagnostics.extend(q.err().into_iter().flatten());
            cx.diagnostics.extend(c.err().into_iter().flatten());
            return cx.finish(None);
        }
    };
    cx.rebound = rebound(&model, &at, req.budget);
    match &req.spread {
        None => cx.view(&query.read(&at, req.budget), None),
        Some(Spread::Points { name, over }) => {
            family::spread(&mut cx, &model, req, name, over, &at)
        }
        Some(Spread::Streams {
            stream,
            index,
            streams,
        }) => {
            let spread = streams::Over {
                stream,
                index: index.as_deref(),
                selection: streams.as_deref(),
            };
            streams::spread(&mut cx, &model, req, &spread, &at)
        }
    }
    cx.finish(Some(at.number()))
}

/// `more` read after `text`: on a line of its own, so every span of `text` stays where it was.
pub(crate) fn after(text: &str, more: &str) -> String {
    let sep = if text.is_empty() || text.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{text}{sep}{more}")
}

/// A mark's name that the program binds: `mark: dot` then reads the binding, as any name does.
struct Rebound {
    mark: Mark,
    /// The binding's entry that wins at the coordinate, or its name when the reading names none.
    at: Span,
}

fn rebound(model: &Model, at: &Coordinate, budget: Option<u64>) -> Vec<Rebound> {
    let outline = model.outline();
    Mark::ALL
        .into_iter()
        .filter_map(|mark| {
            let s = outline.streams.iter().find(|s| s.name == mark.name())?;
            let from = model
                .query(mark.name())
                .ok()
                .and_then(|q| entry_from(&q.read(at, budget)));
            Some(Rebound {
                mark,
                at: from.unwrap_or(s.name_span),
            })
        })
        .collect()
}

/// The scene being built.
pub(crate) struct Cx<'a> {
    /// The program, then the view's own text, if any.
    pub texts: Texts<'a>,
    /// The length of the program: a span past it is in text the request's `source` does not hold.
    pub program: usize,
    diagnostics: Vec<Diagnostic>,
    marks: Vec<SceneMark>,
    rebound: Vec<Rebound>,
    pub streams: Vec<SceneStream>,
}

impl Cx<'_> {
    /// Adds a diagnostic once: every member of a family repeats the same entries.
    pub fn push(&mut self, d: Diagnostic) {
        if !self.diagnostics.contains(&d) {
            self.diagnostics.push(d);
        }
    }

    /// Reads into empty lists of diagnostics and marks, and returns them, leaving the scene as it
    /// was: one member can then be kept or set aside whole.
    pub fn apart(&mut self, read: impl FnOnce(&mut Self)) -> (Vec<Diagnostic>, Vec<SceneMark>) {
        let diagnostics = std::mem::take(&mut self.diagnostics);
        let marks = std::mem::take(&mut self.marks);
        read(self);
        (
            std::mem::replace(&mut self.diagnostics, diagnostics),
            std::mem::replace(&mut self.marks, marks),
        )
    }

    /// Keeps what [`Cx::apart`] read.
    pub fn keep(&mut self, diagnostics: Vec<Diagnostic>, marks: Vec<SceneMark>) {
        diagnostics.into_iter().for_each(|d| self.push(d));
        self.marks.extend(marks);
    }

    fn finish(mut self, at: Option<Number>) -> Scene {
        let dimensions = dimensions(&self.marks);
        self.position_missing(&dimensions);
        // The view's own text, a member's binding and VISN's reading of a stream are read after
        // the program, so a span past the program's end points into text the author never wrote
        // in `source`. `isn::api` has no origin for such text, so the span is left out.
        let len = self.program;
        let outside = |s: &Span| s.origin == Origin::Source && s.end > len;
        for s in &mut self.streams {
            if s.from.as_ref().is_some_and(outside) {
                s.from = None;
            }
        }
        for m in &mut self.marks {
            if m.from.as_ref().is_some_and(outside) {
                m.from = None;
            }
            for key in Key::ALL {
                if let Some(from) = m.prop_mut(key).and_then(Prop::span_mut)
                    && from.as_ref().is_some_and(outside)
                {
                    *from = None;
                }
            }
        }
        for d in &mut self.diagnostics {
            d.labels.retain(|l| !outside(&l.span));
            d.fixes.retain(|f| !outside(&f.span));
        }
        Scene {
            visn_scene: SCENE_VERSION,
            diagnostics: self.diagnostics,
            at,
            dimensions,
            streams: self.streams,
            marks: self.marks,
        }
    }

    /// Warns of each position a mark leaves out along a dimension the scene uses. The mark is
    /// still drawn, and the key stays absent: the renderer places it at the centre of the view
    /// along that dimension and labels it "not authored".
    fn position_missing(&mut self, dimensions: &[Dimension]) {
        let mut found = Vec::new();
        for m in &self.marks {
            let Some(mark) = m.mark else {
                continue;
            };
            for &d in dimensions {
                for (key, _) in m.positions(d).filter(|&(_, absent)| absent) {
                    let (key, d) = (key.name(), d.name());
                    let label = format!("no `{key}`");
                    found.push(warning(
                        "position-missing",
                        format!(
                            "this `{}` has no `{key}`, though the scene places marks along {d}",
                            mark.name()
                        ),
                        m.from.map(|from| (from, label.as_str())),
                        vec![
                            format!(
                                "note: it is drawn with `{key}` at the centre of the view along {d}, labelled \"not authored\""
                            ),
                            format!("help: write `{key}` in this block"),
                        ],
                    ));
                }
            }
        }
        found.into_iter().for_each(|d| self.push(d));
    }

    /// One reading of the view: a block is a mark; no value draws nothing.
    pub fn view(&mut self, r: &Reading, member: Option<Member>) {
        match r {
            Reading::Value {
                value: Value::Block { entries },
                from,
            } => self.block(entries, *from, member),
            Reading::Value { value, from } => {
                let at = from.unwrap_or_else(|| self.texts.query());
                self.push(error(
                    "not-a-block",
                    format!(
                        "a view reads as a block of visual keys, and `{}` reads as {}",
                        self.texts.query,
                        shown(value)
                    ),
                    Some((at, "not a block")),
                    Vec::new(),
                ));
            }
            r if no_value(r) => {}
            r => {
                let what = format!("`{}`", self.texts.query);
                let at = self.texts.query();
                self.unreadable(&what, r, Some(at));
            }
        }
    }

    fn block(&mut self, entries: &[Keyed], from: Option<Span>, member: Option<Member>) {
        if entries.is_empty() {
            return;
        }
        let mut m = SceneMark::new(member, from);
        let mut named = false;
        for e in entries {
            let Some(key) = Key::parse(&e.key) else {
                self.unknown_key(e, from);
                continue;
            };
            let at = entry_from(&e.reading).or(from);
            match key {
                Key::Mark => {
                    named = true;
                    m.from = at;
                    m.mark = self.mark(&e.reading, at, from);
                }
                Key::Fill => m.fill = fill::fill(self, &e.reading, at),
                Key::Text => m.text = self.text(&e.reading, at),
                k => {
                    let p = self.number(k, &e.reading, at);
                    *m.prop_mut(k).expect("a key other than mark") = p;
                }
            }
        }
        if !named {
            let adds: Vec<String> = Mark::ALL
                .iter()
                .map(|m| format!("mark: {}", m.name()))
                .collect();
            let adds: Vec<&str> = adds.iter().map(String::as_str).collect();
            self.push(error(
                "missing-mark",
                "this block has no `mark`, so it draws nothing".into(),
                Some((from.unwrap_or_else(|| self.texts.query()), "no `mark`")),
                vec![format!("help: add {}", either(&adds, "or").expect("marks"))],
            ));
        }
        m.drawn = m.mark.is_some_and(|mark| {
            mark.keys()
                .iter()
                .all(|&k| m.prop(k).is_some_and(|p| p.usable(k)))
        });
        self.marks.push(m);
    }

    fn unknown_key(&mut self, e: &Keyed, block: Option<Span>) {
        let from = entry_from(&e.reading);
        let at = from
            .and_then(|f| self.texts.head(&f, &e.key))
            .or(from)
            .or(block);
        let near = suggestions(&e.key, Key::ALL.map(Key::name));
        let note = did_you_mean(&near).unwrap_or_else(|| {
            format!(
                "note: the keys are {}",
                either(&Key::ALL.map(Key::name), "and").expect("keys")
            )
        });
        self.push(error(
            "unknown-key",
            format!("`{}` is not a VISN key", e.key),
            at.map(|s| (s, "unknown key")),
            vec![note],
        ));
    }

    fn mark(&mut self, r: &Reading, at: Option<Span>, block: Option<Span>) -> Option<Mark> {
        // A value's own entry is its `mark:`; with no value, only the block says where that is.
        let places = match r {
            Reading::Value {
                value: Value::Expression(e),
                ..
            } if e.names == [e.key.clone()] && Mark::parse(&e.key).is_some() => vec![],
            Reading::Value { .. } => vec![at],
            r if no_value(r) => vec![at, block],
            _ => vec![],
        };
        if let Some(d) = places
            .into_iter()
            .flatten()
            .find_map(|s| self.rebound_mark(r, &s))
        {
            self.push(d);
            return None;
        }
        let (name, from) = match r {
            Reading::Value {
                value: Value::Expression(e),
                from,
            } if e.names == [e.key.clone()] => (e.key.as_str(), *from),
            Reading::Value { value, from } => {
                self.push(error(
                    "unknown-mark",
                    format!("{} is not a mark", shown(value)),
                    from.or(at).map(|s| (s, "not a mark")),
                    vec![marks_note()],
                ));
                return None;
            }
            r if no_value(r) => return None,
            r => {
                self.unreadable("`mark`", r, at);
                return None;
            }
        };
        if let Some(mark) = Mark::parse(name) {
            return Some(mark);
        }
        let near = suggestions(name, Mark::ALL.map(Mark::name));
        self.push(error(
            "unknown-mark",
            format!("`{name}` is not a mark"),
            from.and_then(|f| self.texts.tail(&f, name))
                .or(from)
                .or(at)
                .map(|s| (s, "unknown mark")),
            vec![did_you_mean(&near).unwrap_or_else(marks_note)],
        ));
        None
    }

    /// `mark: dot`, written in `span`, where the program binds `dot` to something that is not a
    /// mark. The diagnostic points at the name and at the binding that won.
    fn rebound_mark(&self, r: &Reading, span: &Span) -> Option<Diagnostic> {
        let (word, name) = self.texts.mark_word(span)?;
        let bound = self.rebound.iter().find(|b| b.mark.name() == name)?;
        let (is, label) = match r {
            Reading::Value { value, .. } => {
                let v = shown(value);
                (format!("is {v}, not a mark"), format!("reads as {v}"))
            }
            _ => ("has no value here".into(), "no value here".into()),
        };
        let mut d = error(
            "mark-rebound",
            format!("`mark: {name}` reads the program's `{name}`, which {is}"),
            Some((word, &label)),
            vec![
                format!(
                    "note: {} are ordinary names, so a binding of one is read in place of the mark",
                    either(&Mark::ALL.map(Mark::name), "and").expect("marks")
                ),
                format!("help: give the binding of `{name}` another name"),
            ],
        );
        d.labels.push(Label {
            span: bound.at,
            text: format!("`{name}` is bound here"),
            primary: false,
        });
        Some(d)
    }

    fn number(&mut self, key: Key, r: &Reading, at: Option<Span>) -> Prop {
        let name = key.name();
        match r {
            Reading::Value {
                value: Value::Number(n),
                from,
            } => {
                if finite(n) {
                    return Prop::Number {
                        value: n.clone(),
                        from: *from,
                    };
                }
                self.push(error(
                    "not-finite",
                    format!(
                        "`{name}` is {}, and a renderer places only finite numbers",
                        n.display
                    ),
                    from.or(at).map(|s| (s, "not finite")),
                    Vec::new(),
                ));
                Prop::Invalid { from: *from }
            }
            Reading::Value {
                value: Value::Expression(e),
                from,
            } => {
                self.unbound(&format!("`{name}`"), &e.names, from.or(at));
                Prop::Invalid { from: *from }
            }
            Reading::Value {
                value: Value::Block { .. },
                from,
            } => {
                self.push(error(
                    "not-a-number",
                    format!("`{name}` is a block, and `{name}` is a number"),
                    from.or(at).map(|s| (s, "a block")),
                    Vec::new(),
                ));
                Prop::Invalid { from: *from }
            }
            r if no_value(r) => Prop::NoValue { reading: r.clone() },
            r => {
                self.unreadable(&format!("`{name}`"), r, at);
                Prop::Invalid {
                    from: entry_from(r),
                }
            }
        }
    }

    fn text(&mut self, r: &Reading, at: Option<Span>) -> Prop {
        match r {
            Reading::Value {
                value: Value::Number(n),
                from,
            } => Prop::Text {
                text: n.display.clone(),
                from: *from,
            },
            Reading::Value {
                value: Value::Expression(e),
                from,
            } => Prop::Text {
                text: e.display.clone(),
                from: *from,
            },
            Reading::Value {
                value: Value::Block { .. },
                from,
            } => {
                self.push(error(
                    "not-text",
                    "`text` is a block, and text shows a number or a name".into(),
                    from.or(at).map(|s| (s, "a block")),
                    Vec::new(),
                ));
                Prop::Invalid { from: *from }
            }
            r if no_value(r) => Prop::NoValue { reading: r.clone() },
            r => {
                self.unreadable("`text`", r, at);
                Prop::Invalid {
                    from: entry_from(r),
                }
            }
        }
    }

    /// A reading that is neither a value nor no value. The core's own error is passed through as
    /// it is; the rest say what they lack.
    pub fn unreadable(&mut self, what: &str, r: &Reading, at: Option<Span>) {
        match r {
            Reading::Error {
                message,
                span,
                label,
                notes,
            } => self.push(Diagnostic {
                severity: Severity::Error,
                code: "read".into(),
                message: message.clone(),
                labels: span
                    .or(at)
                    .map(|span| isn::api::Label {
                        span,
                        text: label.clone(),
                        primary: true,
                    })
                    .into_iter()
                    .collect(),
                notes: notes.clone(),
                fixes: Vec::new(),
            }),
            Reading::Unfinished { steps } => self.push(error(
                "unfinished",
                format!("{what} is unfinished after {steps} steps"),
                at.map(|s| (s, "unfinished")),
                vec!["help: raise the budget".into()],
            )),
            Reading::Depends { names } => self.unbound(what, names, at),
            Reading::Cases { cases } => {
                let mut names: Vec<String> = cases
                    .iter()
                    .flat_map(|c| c.when.iter().map(|w| w.name.clone()))
                    .collect();
                names.sort();
                names.dedup();
                self.unbound(what, &names, at);
            }
            Reading::Value { .. }
            | Reading::Gap { .. }
            | Reading::Undefined { .. }
            | Reading::Unknown { .. } => {}
        }
    }

    /// A value that depends on free names, which a renderer cannot place or paint.
    pub fn unbound(&mut self, what: &str, atoms: &[String], at: Option<Span>) {
        let names = heads(atoms);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let list = either(&names, "and").unwrap_or_default();
        let plural = if names.len() == 1 { "name" } else { "names" };
        self.push(error(
            "unbound",
            format!("{what} depends on the free {plural} {list}"),
            at.map(|s| (s, "free")),
            vec![format!("help: define {list} in the program")],
        ));
    }
}

/// A gap, `undefined` or unknown coverage: README VII.D's outcomes that have no value.
pub(crate) fn no_value(r: &Reading) -> bool {
    matches!(
        r,
        Reading::Gap { .. } | Reading::Undefined { .. } | Reading::Unknown { .. }
    )
}

/// The entry a reading came from, where the reading says.
pub(crate) fn entry_from(r: &Reading) -> Option<Span> {
    match r {
        Reading::Value { from, .. } => *from,
        Reading::Undefined { from } => Some(*from),
        Reading::Error { span, .. } => *span,
        _ => None,
    }
}

/// A value as a message shows it.
pub(crate) fn shown(v: &Value) -> String {
    match v {
        Value::Number(n) => n.display.clone(),
        Value::Expression(e) => format!("`{}`", e.display),
        Value::Block { .. } => "a block".into(),
    }
}

/// Whether a renderer can use the number: not ∞, and within a float.
pub(crate) fn finite(n: &Number) -> bool {
    n.key != "inf" && n.key != "-inf" && n.float.is_finite()
}

/// The core's native functions. A native called with a free name stays in a reading as an atom,
/// such as `cos(turn)`, and lists as one free name, so the free names are found inside it. Core
/// todo core-natives-in-names asks for the free names themselves, which would retire this list.
const NATIVES: [&str; 4] = ["exp", "sin", "cos", "sqrt"];

/// The names behind free atoms: `height(1)` is a call of the free name `height`, and `cos(turn)`
/// is a native called with the free name `turn`.
pub(crate) fn heads(atoms: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    for atom in atoms {
        free_in(atom, &mut names);
    }
    names.sort();
    names.dedup();
    names
}

fn free_in(atom: &str, names: &mut Vec<String>) {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut rest = atom;
    while let Some(c) = rest.chars().next() {
        if c.is_numeric() || c == '.' {
            rest = rest.trim_start_matches(|c: char| word(c) || c == '.');
        } else if word(c) {
            let end = rest.find(|c: char| !word(c)).unwrap_or(rest.len());
            let (name, after) = rest.split_at(end);
            rest = after;
            let call = after.trim_start().starts_with('(');
            if call && NATIVES.contains(&name) {
                continue;
            }
            names.push(name.to_string());
            if call {
                // The arguments of a free call are part of the call, as `1` in `height(1)`.
                rest = after_parens(rest.trim_start());
            }
        } else {
            rest = &rest[c.len_utf8()..];
        }
    }
}

/// What follows the parenthesised group that `text` starts with.
fn after_parens(text: &str) -> &str {
    let mut depth = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return &text[i + 1..];
                }
            }
            _ => {}
        }
    }
    ""
}

fn marks_note() -> String {
    format!(
        "note: the marks are {}",
        either(&Mark::ALL.map(Mark::name), "and").expect("marks")
    )
}
