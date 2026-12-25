//! VISN read through its public API: views, marks, the colour rule, paths, families and
//! diagnostics.

use isn::api::{Diagnostic, Origin, Reading, Severity};
use visn::{Dimension, Mark, Prop, Request, Scene, Spread, scene};

fn read(source: &str, query: &str, at: &str) -> Scene {
    scene(&Request {
        source: source.into(),
        query: query.into(),
        at: at.into(),
        ..Default::default()
    })
}

fn codes(s: &Scene) -> Vec<&str> {
    s.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

/// The one diagnostic with this code.
fn only<'a>(s: &'a Scene, code: &str) -> &'a Diagnostic {
    let found: Vec<&Diagnostic> = s.diagnostics.iter().filter(|d| d.code == code).collect();
    assert_eq!(found.len(), 1, "one `{code}` in {:#?}", s.diagnostics);
    found[0]
}

/// The text the diagnostic's primary label points at.
fn labelled<'a>(source: &'a str, d: &Diagnostic) -> &'a str {
    let l = d
        .labels
        .iter()
        .find(|l| l.primary)
        .expect("a primary label");
    assert_eq!(l.span.origin, Origin::Source);
    &source[l.span.start..l.span.end]
}

fn key(p: &Prop) -> &str {
    match p {
        Prop::Number { value, .. } => &value.key,
        p => panic!("not a number: {p:?}"),
    }
}

fn rgb(p: &Prop) -> [&str; 3] {
    match p {
        Prop::Rgb { r, g, b, .. } => [&r.key, &g.key, &b.key],
        p => panic!("not a colour: {p:?}"),
    }
}

/// README XI.B's view, with `height` and the two colours bound.
const BALL: &str = "height() {
    [0_t => 5_t] : 10 - t,
}

mint: { r: 0.6, g: 1, b: 0.8 }
red: { r: 1, g: 0, b: 0 }

ball_view(x_t) {
    [=>] : {
        mark: dot,
        y: height(t),
        fill: mint,
    },
    [x_t + 2_t] : {
        fill: red,
    },
}
";

#[test]
fn the_readme_view_is_one_dot_that_turns_red_at_impact() {
    for (at, y, fill) in [
        ("1", "9", ["3/5", "1", "4/5"]),
        ("2", "8", ["1", "0", "0"]),
        ("3", "7", ["3/5", "1", "4/5"]),
    ] {
        let s = read(BALL, "ball_view(0_t)", at);
        assert_eq!(s.diagnostics, [], "at {at}");
        assert_eq!(s.at.as_ref().unwrap().key, at);
        let [m] = s.marks.as_slice() else {
            panic!("one mark at {at}: {:#?}", s.marks)
        };
        assert_eq!((m.mark, m.drawn), (Some(Mark::Dot), true));
        assert_eq!(key(&m.y), y);
        assert_eq!(rgb(&m.fill), fill);
        assert_eq!(m.x, Prop::Absent);
        assert_eq!(m.size, Prop::Absent);
        let Prop::Rgb {
            from: Some(from), ..
        } = &m.fill
        else {
            panic!()
        };
        let entry = &BALL[from.start..from.end];
        assert_eq!(entry, if at == "2" { "fill: red" } else { "fill: mint" });
    }
}

#[test]
fn a_key_with_no_value_is_none_and_the_mark_is_not_drawn() {
    // `height` stops at 5, so at 7 `y` reads as a gap of `height`.
    let s = read(BALL, "ball_view(0_t)", "7");
    assert_eq!(s.diagnostics, []);
    let [m] = s.marks.as_slice() else { panic!() };
    let Prop::NoValue {
        reading: Reading::Gap { stream, .. },
    } = &m.y
    else {
        panic!("{:?}", m.y)
    };
    assert_eq!(stream, "height");
    assert!(!m.drawn);
}

#[test]
fn a_span_no_scope_covers_draws_nothing() {
    let source = "v() {\n    [0_t => 2_t] : { mark: dot },\n}\n";
    for at in ["-1", "5"] {
        let s = read(source, "v", at);
        assert_eq!(
            (s.diagnostics.as_slice(), s.marks.as_slice()),
            (&[][..], &[][..]),
            "at {at}"
        );
    }
    assert_eq!(read(source, "v", "1").marks.len(), 1);
}

#[test]
fn every_mark_and_its_keys() {
    let source = "v() {\n    [=>] : { mark: line, x: 1, y: 2, z: 3, x2: 4, y2: 5, z2: 6, size: 1/2 },\n}\n\
                  w() {\n    [=>] : { mark: text, text: hello, x: 0 },\n}\n\
                  n() {\n    [=>] : { mark: text, text: 2/3 },\n}\n";
    let s = read(source, "v", "0");
    assert_eq!(s.diagnostics, []);
    let m = &s.marks[0];
    assert_eq!((m.mark, m.drawn), (Some(Mark::Line), true));
    let keys: Vec<&str> = [&m.x, &m.y, &m.z, &m.x2, &m.y2, &m.z2, &m.size]
        .into_iter()
        .map(key)
        .collect();
    assert_eq!(keys, ["1", "2", "3", "4", "5", "6", "1/2"]);
    let m = &read(source, "w", "0").marks[0];
    assert_eq!((m.mark, m.drawn), (Some(Mark::Text), true));
    assert!(matches!(&m.text, Prop::Text { text, .. } if text == "hello"));
    let m = &read(source, "n", "0").marks[0];
    assert!(
        matches!(&m.text, Prop::Text { text, .. } if text == "2/3"),
        "{:?}",
        m.text
    );
}

#[test]
fn a_path_in_a_value_animates_a_key() {
    let source = "glow() {\n    [0_t => 2_t] : { mark: dot, size: 0.6 => 1.0 },\n}\n";
    let sizes: Vec<String> = ["0", "1", "2"]
        .iter()
        .map(|at| key(&read(source, "glow", at).marks[0].size).to_string())
        .collect();
    assert_eq!(sizes, ["3/5", "4/5", "1"]);
}

// The colour rule: design record §69.

fn fill_of(fill: &str) -> (String, Scene) {
    let source = format!("v() {{\n    [=>] : {{ mark: dot, fill: {fill} }},\n}}\n");
    let s = read(&source, "v", "0");
    (source, s)
}

#[test]
fn an_absent_fill_stays_absent() {
    let (_, s) = fill_of("{ r: 0, g: 0, b: 0 }");
    assert_eq!(rgb(&s.marks[0].fill), ["0", "0", "0"]);
    let s = read("v() {\n    [=>] : { mark: dot },\n}\n", "v", "0");
    assert_eq!(s.diagnostics, []);
    assert_eq!((&s.marks[0].fill, s.marks[0].drawn), (&Prop::Absent, true));
}

#[test]
fn a_fill_is_a_block_of_three_channels() {
    let (_, s) = fill_of("{ r: 1, g: 1/2, b: 0.25 }");
    assert_eq!(s.diagnostics, []);
    assert_eq!(rgb(&s.marks[0].fill), ["1", "1/2", "1/4"]);
    assert!(s.marks[0].drawn);
}

#[test]
fn each_bad_fill_has_its_own_code_and_is_not_drawn() {
    for (fill, code, at) in [
        ("mint", "fill-unbound", "mint"),
        ("3", "fill-not-a-block", "fill: 3"),
        (
            "{ r: 1, g: 0 }",
            "fill-missing-channel",
            "fill: { r: 1, g: 0 }",
        ),
        ("{ r: 1, g: 0, b: 0, a: 1 }", "fill-extra-key", "a"),
        (
            "{ r: 1, g: 0, b: blue }",
            "fill-channel-not-a-number",
            "b: blue",
        ),
        (
            "{ r: 1, g: inf, b: 0 }",
            "fill-channel-not-finite",
            "g: inf",
        ),
        (
            "{ r: 1, g: 0, b: -inf }",
            "fill-channel-not-finite",
            "b: -inf",
        ),
        (
            "{ r: 3/2, g: 0, b: 0 }",
            "fill-channel-out-of-range",
            "r: 3/2",
        ),
        (
            "{ r: 1, g: -0.1, b: 0 }",
            "fill-channel-out-of-range",
            "g: -0.1",
        ),
    ] {
        let (source, s) = fill_of(fill);
        assert_eq!(codes(&s), [code], "{fill}");
        assert_eq!(labelled(&source, &s.diagnostics[0]), at, "{fill}");
        let m = &s.marks[0];
        assert!(
            matches!(m.fill, Prop::Invalid { .. }),
            "{fill}: {:?}",
            m.fill
        );
        assert!(!m.drawn, "{fill}");
    }
}

#[test]
fn a_bad_fill_says_how_to_bind_or_fix_it() {
    let (_, s) = fill_of("mint");
    let d = only(&s, "fill-unbound");
    assert_eq!(
        d.message,
        "`fill` is `mint`, which has no colour until it is bound"
    );
    assert_eq!(
        d.notes,
        [
            "note: VISN knows no colour names: a name gets a colour only from a binding",
            "help: bind `mint` to a colour, as `mint: { r: …, g: …, b: … }`",
        ]
    );
    let (_, s) = fill_of("{ r: 1, g: 0, bb: 0 }");
    assert_eq!(codes(&s), ["fill-extra-key", "fill-missing-channel"]);
    assert_eq!(s.diagnostics[0].notes, ["help: did you mean `b`?"]);
    assert_eq!(s.diagnostics[1].message, "`fill` has no `b`");
    let (_, s) = fill_of("{ r: 2, g: 0, b: 0 }");
    assert_eq!(
        only(&s, "fill-channel-out-of-range").notes,
        ["note: a channel is never clamped"]
    );
}

#[test]
fn a_fill_with_no_value_is_unpainted_not_absent() {
    let source = "c() {\n    [5_t] : 1,\n}\n\
                  v() {\n    [=>] : { mark: dot, fill: { r: c(t), g: 0, b: 0 } },\n}\n\
                  w() {\n    [=>] : { mark: dot, fill: c(t) },\n}\n";
    for view in ["v", "w"] {
        let s = read(source, view, "0");
        assert_eq!(s.diagnostics, [], "{view}");
        let m = &s.marks[0];
        assert!(
            matches!(
                &m.fill,
                Prop::NoValue {
                    reading: Reading::Gap { .. }
                }
            ),
            "{view}: {:?}",
            m.fill
        );
        assert!(m.drawn, "{view}");
    }
}

#[test]
fn a_fade_goes_one_channel_at_a_time() {
    let source =
        "fade() {\n    [0_t => 2_t] : { mark: dot, fill: { r: 1 => 0, g: 0, b: 0 => 1 } },\n}\n";
    let fills: Vec<[String; 3]> = ["0", "1", "2"]
        .iter()
        .map(|at| {
            let s = read(source, "fade", at);
            assert_eq!(s.diagnostics, [], "at {at}");
            rgb(&s.marks[0].fill).map(String::from)
        })
        .collect();
    assert_eq!(
        fills,
        [["1", "0", "0"], ["1/2", "0", "1/2"], ["0", "0", "1"]]
    );
}

#[test]
fn a_fade_between_whole_colours_is_the_cores_error() {
    for (fill, culprit) in [
        (
            "{ r: 1, g: 0, b: 0 } => { r: 0, g: 0, b: 1 }",
            "`{ r: 1, g: 0, b: 0 }`",
        ),
        ("red => blue", "`red`"),
    ] {
        let source = format!(
            "red: {{ r: 1, g: 0, b: 0 }}\nblue: {{ r: 0, g: 0, b: 1 }}\n\
             fade() {{\n    [0_t => 2_t] : {{ mark: dot, fill: {fill} }},\n}}\n"
        );
        let s = read(&source, "fade", "1");
        let d = only(&s, "read");
        assert_eq!(
            d.message,
            format!("{culprit} is a block, and arithmetic needs a number")
        );
        assert!(!s.marks[0].drawn);
    }
}

// Diagnostics.

#[test]
fn an_unknown_key_suggests_the_key_one_edit_away() {
    let source = "v() {\n    [=>] : { mark: dot, fil: 0, colour: 1, w: 2 },\n}\n";
    let s = read(source, "v", "0");
    assert_eq!(codes(&s), ["unknown-key"; 3]);
    let [fil, colour, w] = s.diagnostics.as_slice() else {
        panic!()
    };
    assert_eq!(fil.message, "`fil` is not a VISN key");
    assert_eq!(labelled(source, fil), "fil");
    assert_eq!(fil.notes, ["help: did you mean `fill`?"]);
    assert_eq!(labelled(source, colour), "colour");
    assert_eq!(
        colour.notes,
        ["note: the keys are `mark`, `x`, `y`, `z`, `x2`, `y2`, `z2`, `size`, `fill` and `text`"]
    );
    assert_eq!(w.notes, ["help: did you mean `x`, `y` or `z`?"]);
    // The unknown keys are reported, and the mark is still drawn from the keys it knows.
    assert!(s.marks[0].drawn);
}

#[test]
fn an_unknown_mark_is_named_and_not_drawn() {
    for (mark, notes, at) in [
        ("dott", "help: did you mean `dot`?", "dott"),
        (
            "circle",
            "note: the marks are `dot`, `line` and `text`",
            "circle",
        ),
        (
            "3",
            "note: the marks are `dot`, `line` and `text`",
            "mark: 3",
        ),
    ] {
        let source = format!("v() {{\n    [=>] : {{ mark: {mark} }},\n}}\n");
        let s = read(&source, "v", "0");
        let d = only(&s, "unknown-mark");
        assert_eq!(d.notes, [notes], "{mark}");
        assert_eq!(labelled(&source, d), at, "{mark}");
        assert_eq!((s.marks[0].mark, s.marks[0].drawn), (None, false));
    }
    let source = "v() {\n    [=>] : { y: 1 },\n}\n";
    let s = read(source, "v", "0");
    let d = only(&s, "missing-mark");
    assert_eq!(
        d.notes,
        ["help: add `mark: dot`, `mark: line` or `mark: text`"]
    );
    assert!(!s.marks[0].drawn);
}

#[test]
fn a_mark_name_the_program_binds_points_at_the_binding() {
    let view = "v() {\n    [=>] : { mark: dot, x: 1 },\n}\n";
    for (binding, at, message, label, bound) in [
        (
            "dot: 3\n",
            "0",
            "`mark: dot` reads the program's `dot`, which is 3, not a mark",
            "reads as 3",
            "dot: 3",
        ),
        (
            "dot() {\n    [0_t => 1_t] : circle,\n}\n",
            "1/2",
            "`mark: dot` reads the program's `dot`, which is `circle`, not a mark",
            "reads as `circle`",
            "[0_t => 1_t] : circle",
        ),
        // Where the binding has no value, its reading names no entry, so its name is shown.
        (
            "dot() {\n    [0_t => 1_t] : circle,\n}\n",
            "5",
            "`mark: dot` reads the program's `dot`, which has no value here",
            "no value here",
            "dot",
        ),
    ] {
        let source = format!("{binding}{view}");
        let s = read(&source, "v", at);
        assert_eq!(codes(&s), ["mark-rebound"], "{binding} at {at}");
        let d = &s.diagnostics[0];
        assert_eq!(d.message, message);
        assert_eq!(labelled(&source, d), "dot");
        let labels: Vec<(&str, &str, bool)> = d
            .labels
            .iter()
            .map(|l| {
                (
                    &source[l.span.start..l.span.end],
                    l.text.as_str(),
                    l.primary,
                )
            })
            .collect();
        assert_eq!(
            labels,
            [("dot", label, true), (bound, "`dot` is bound here", false)]
        );
        assert_eq!(
            d.notes,
            [
                "note: `dot`, `line` and `text` are ordinary names, so a binding of one is read in place of the mark",
                "help: give the binding of `dot` another name"
            ]
        );
        assert_eq!((s.marks[0].mark, s.marks[0].drawn), (None, false));
    }
    // A binding of another name, or one that names a mark, is ordinary indirection.
    for binding in ["line: 3\n", "dot: line\n"] {
        let s = read(&format!("{binding}{view}"), "v", "0");
        assert!(!codes(&s).contains(&"mark-rebound"), "{binding}");
        assert!(s.marks[0].drawn, "{binding}");
    }
}

#[test]
fn a_key_that_cannot_be_placed_is_reported() {
    let source = "v() {\n    [=>] : { mark: dot, x: inf, y: { a: 1 }, z: k, size: q(t), text: { a: 1 } },\n}\n";
    let s = read(source, "v", "0");
    assert_eq!(
        codes(&s),
        [
            "not-finite",
            "not-a-number",
            "unbound",
            "unbound",
            "not-text"
        ]
    );
    assert_eq!(s.diagnostics[2].message, "`z` depends on the free name `k`");
    assert_eq!(
        s.diagnostics[3].message,
        "`size` depends on the free name `q`"
    );
    assert!(!s.marks[0].drawn);
    let s = read("v: 3\n", "v", "0");
    assert_eq!(codes(&s), ["not-a-block"]);
    assert_eq!(s.marks, []);
}

#[test]
fn a_native_is_not_a_free_name_but_its_argument_may_be() {
    // `cos(turn)` stays an atom in the reading, and the free name in it is `turn`, not `cos`.
    let source = "v() {\n    [=>] : { mark: dot, x: (r + 9)*cos(turn*t), y: sqrt(k) + exp(m), size: sin(cos(turn*t) + q(1)) },\n}\n";
    let s = read(source, "v", "1");
    let messages: Vec<&str> = s.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "`x` depends on the free names `r` and `turn`",
            "`y` depends on the free names `k` and `m`",
            "`size` depends on the free names `q` and `turn`",
        ]
    );
    assert_eq!(codes(&s), ["unbound"; 3]);
    assert_eq!(
        s.diagnostics[0].notes,
        ["help: define `r` and `turn` in the program"]
    );
}

#[test]
fn a_read_that_runs_out_of_budget_is_unfinished() {
    let source = "n() {\n    [0_t] : 0,\n    [1_t =>] : n(t - 1_t) + 1,\n}\n\
                  v() {\n    [=>] : { mark: dot, x: n(t) },\n}\n";
    let mut req = Request {
        source: source.into(),
        query: "v".into(),
        at: "1000".into(),
        budget: Some(10),
        ..Default::default()
    };
    let s = scene(&req);
    // The core reads the view's block as a whole, so the whole view is unfinished.
    let d = only(&s, "unfinished");
    assert!(
        d.message.starts_with("`v` is unfinished after "),
        "{}",
        d.message
    );
    assert_eq!(d.notes, ["help: raise the budget"]);
    assert_eq!(s.marks, []);
    req.budget = None;
    assert_eq!(key(&scene(&req).marks[0].x), "1000");
}

#[test]
fn errors_in_the_query_or_the_coordinate_leave_no_scene() {
    let s = read(BALL, "ball_view(", "0");
    assert!(!s.diagnostics.is_empty());
    assert_eq!((s.at, s.marks.len()), (None, 0));
    let s = read(BALL, "ball_view(0_t)", "1 +");
    assert!(!s.diagnostics.is_empty());
    assert_eq!(s.at, None);
}

// Families: README V.F.

const STARS: &str = "sx() {\n    [0_t] : 3,\n    [1_t] : 1,\n}\n\
                     sy() {\n    [0_t] : 5,\n    [1_t] : 9,\n}\n\
                     star(k) {\n    [=>] : { mark: dot, x: sx(k_t), y: sy(k_t) + 0.1*t },\n}\n";

fn spread(source: &str, name: &str, over: &str, at: &str) -> Scene {
    scene(&Request {
        source: source.into(),
        query: "star(k)".into(),
        at: at.into(),
        spread: Some(Spread {
            name: name.into(),
            over: over.into(),
        }),
        ..Default::default()
    })
}

#[test]
fn a_family_draws_one_mark_per_point_of_the_list() {
    let s = spread(STARS, "k", "sx", "2");
    assert_eq!(s.diagnostics, []);
    let got: Vec<(&str, &str, &str)> = s
        .marks
        .iter()
        .map(|m| {
            (
                m.member.as_ref().unwrap().value.key.as_str(),
                key(&m.x),
                key(&m.y),
            )
        })
        .collect();
    assert_eq!(got, [("0", "3", "26/5"), ("1", "1", "46/5")]);
    assert!(
        s.marks
            .iter()
            .all(|m| m.member.as_ref().unwrap().name == "k" && m.drawn)
    );
    // Every span is in the program the author wrote.
    let Prop::Number {
        from: Some(from), ..
    } = &s.marks[1].x
    else {
        panic!()
    };
    assert_eq!(&STARS[from.start..from.end], "x: sx(k_t)");
}

#[test]
fn a_family_needs_a_free_name_and_a_list() {
    for (name, over, code) in [
        ("sx", "sx", "spread-name"),
        ("k k", "sx", "spread-name"),
        ("k", "nothing", "spread-list"),
        ("k", "star", "spread-list"),
        ("k", "all", "spread-list"),
        ("k", "half", "spread-list"),
        ("k", "irr", "spread-approximate"),
    ] {
        let source = format!(
            "{STARS}all: 1\nhalf() {{\n    [0_t] : 1,\n    [1_t => 2_t] : 2,\n}}\nirr() {{\n    [sqrt(2)_t] : 1,\n}}\n"
        );
        let s = spread(&source, name, over, "0");
        assert_eq!(codes(&s), [code], "{name} over {over}");
    }
}

#[test]
fn a_view_read_without_its_family_depends_on_the_free_name() {
    // `star(k)` with `k` free reads as cases of `k`, which a renderer cannot place.
    let s = read(STARS, "star(k)", "2");
    assert_eq!(codes(&s), ["unbound"]);
    assert_eq!(
        s.diagnostics[0].message,
        "`star(k)` depends on the free name `k`"
    );
    assert_eq!(s.marks, []);
}

// Dimensions: design record §71.

#[test]
fn a_scene_uses_the_dimensions_its_marks_write() {
    assert_eq!(read(BALL, "ball_view(0_t)", "1").dimensions, [Dimension::Y]);
    // A key with no value is still written: at 7 `y` is a gap of `height`.
    assert_eq!(read(BALL, "ball_view(0_t)", "7").dimensions, [Dimension::Y]);
    let s = spread(STARS, "k", "sx", "2");
    assert_eq!(s.dimensions, [Dimension::X, Dimension::Y]);
    let s = read("v: { mark: dot, z: 1, x: 2 }\n", "v", "0");
    assert_eq!(s.dimensions, [Dimension::X, Dimension::Z]);
    // A line's second end counts for its axis.
    let s = read("v: { mark: line, x: 0, x2: 0, z2: 1, z: 1 }\n", "v", "0");
    assert_eq!(
        (codes(&s), s.dimensions.as_slice()),
        (vec![], &[Dimension::X, Dimension::Z][..])
    );
    for (source, query) in [
        ("v: { mark: dot }\n", "v"),
        ("v: { mark: star, x: 1 }\n", "v"),
        (BALL, "ball_view("),
        (BALL, "nothing"),
    ] {
        assert_eq!(read(source, query, "0").dimensions, [], "{source}");
    }
}

#[test]
fn a_mark_without_a_position_the_scene_uses_is_warned_of_and_drawn() {
    let source = "edge: { mark: line, x: 0, y: 0, y2: 4 }\n";
    let s = read(source, "edge", "0");
    let d = only(&s, "position-missing");
    assert_eq!(d.severity, Severity::Warning);
    assert_eq!(
        d.message,
        "this `line` has no `x2`, though the scene places marks along x"
    );
    assert_eq!(labelled(source, d), "mark: line");
    assert_eq!(
        d.notes,
        [
            "note: it is drawn with `x2` at the centre of the view along x, labelled \"not authored\"",
            "help: write `x2` in this block"
        ]
    );
    let [m] = s.marks.as_slice() else { panic!() };
    assert_eq!((m.drawn, &m.x2), (true, &Prop::Absent));

    // In a family, the member whose block leaves out `x`; the warning is given once, on the
    // entry every member shares.
    let source = "sy() {\n    [0_t] : 5,\n    [1_t] : 9,\n}\n\
                  star(k) {\n    [=>] : { mark: dot, y: sy(k_t) },\n    [k_t] : { x: 1 },\n}\n";
    for (at, lacking) in [("0", "1"), ("1", "0")] {
        let s = spread(source, "k", "sy", at);
        assert_eq!(codes(&s), ["position-missing"], "at {at}");
        assert_eq!(labelled(source, &s.diagnostics[0]), "mark: dot");
        assert_eq!(s.dimensions, [Dimension::X, Dimension::Y]);
        let absent: Vec<&str> = s
            .marks
            .iter()
            .filter(|m| m.drawn && m.x == Prop::Absent)
            .map(|m| m.member.as_ref().unwrap().value.key.as_str())
            .collect();
        assert_eq!(absent, [lacking], "at {at}");
    }
    // Between the instants no star writes `x`.
    let s = spread(source, "k", "sy", "1/2");
    assert_eq!(s.diagnostics, []);
    assert_eq!(s.dimensions, [Dimension::Y]);
}
