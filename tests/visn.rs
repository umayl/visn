//! VISN read through its public API: views, marks, the colour rule, smooth change, families and
//! diagnostics.

use isn::api::{Diagnostic, Model, Origin, Reading, Severity, Value};
use visn::{
    Dimension, Mark, Member, Prop, Reason, Request, Scene, SceneMark, Spread, scene, views,
};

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

fn readme_fade_source() -> String {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    readme
        .split("## Colour\n")
        .nth(1)
        .expect("README Colour section")
        .split("```isn\n")
        .nth(1)
        .expect("README colour example")
        .split("\n```")
        .next()
        .expect("README example closing fence")
        .to_owned()
}

/// README XI.B's view, with `height` and the two colours bound.
const BALL: &str = "height(at) {
    [0_t => 5_t] : 10 - at,
}

mint: { r: 0.6, g: 1, b: 0.8 }
red: { r: 1, g: 0, b: 0 }

ball_view(x_t, at) {
    [=>] : {
        mark: dot,
        y: height(at),
        fill: mint,
    },
    [x_t + 2_t] : {
        fill: red,
    },
}
";

const LANE_SOURCE: &str = "height() {\n    [0_t => 5_t] : 9,\n}\n\
                           mint: { r: 0.6, g: 1, b: 0.8 }\n\
                           red: { r: 1, g: 0, b: 0 }\n";

#[test]
fn the_readme_view_is_one_dot_that_turns_red_at_impact() {
    for (at, y, fill) in [
        ("1", "9", ["3/5", "1", "4/5"]),
        ("2", "8", ["1", "0", "0"]),
        ("3", "7", ["3/5", "1", "4/5"]),
    ] {
        let s = read(BALL, &format!("ball_view(0_t, {at})"), at);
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
    let s = read(BALL, "ball_view(0_t, 7)", "7");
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
fn an_explicit_input_animates_a_key() {
    let source =
        "glow(position) {\n    [0_t => 2_t] : { mark: dot, size: 0.6 + 0.2*position },\n}\n";
    let sizes: Vec<String> = ["0", "1", "2"]
        .iter()
        .map(|at| key(&read(source, &format!("glow({at})"), at).marks[0].size).to_string())
        .collect();
    assert_eq!(sizes, ["3/5", "4/5", "1"]);
    assert_eq!(key(&read(source, "glow(0)", "2").marks[0].size), "3/5");
    assert!(read(source, "glow(1)", "3").marks.is_empty());
}

#[test]
fn arrows_in_values_are_core_errors() {
    let s = read(
        "glow() { [0_t => 2_t] : { mark: dot, size: 0.6 => 1.0 }, }\n",
        "glow",
        "1",
    );
    assert_eq!(only(&s, "arrow-in-value").severity, Severity::Error);
    assert!(!s.marks[0].drawn);
}

#[test]
fn bare_t_is_not_the_read_coordinate() {
    let source = "view() { [=>] : { mark: dot, x: t }, }\n";
    for at in ["0", "2"] {
        let s = read(source, "view", at);
        assert_eq!(
            only(&s, "unbound").message,
            "`x` depends on the free name `t`"
        );
        assert!(!s.marks[0].drawn);
    }
    let s = read(&format!("{source}t: 7\n"), "view", "2");
    assert_eq!(key(&s.marks[0].x), "7");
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
    let source = "c(at) {\n    [5_t] : 1,\n}\n\
                  v(at) {\n    [=>] : { mark: dot, fill: { r: c(at), g: 0, b: 0 } },\n}\n\
                  w(at) {\n    [=>] : { mark: dot, fill: c(at) },\n}\n";
    for view in ["v", "w"] {
        let s = read(source, &format!("{view}(0)"), "0");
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
    let source = readme_fade_source();
    let fills: Vec<[String; 3]> = ["0", "1", "2"]
        .iter()
        .map(|at| {
            let s = read(&source, &format!("fade_view({at})"), at);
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
fn whole_colours_are_not_combined_as_numbers() {
    for (fill, culprit) in [("red + blue", "`red`"), ("blue + red", "`blue`")] {
        let source = format!(
            "red: {{ r: 1, g: 0, b: 0 }}\nblue: {{ r: 0, g: 0, b: 1 }}\n\
             fade() {{\n    [=>] : {{ mark: dot, fill: {fill} }},\n}}\n"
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
    let source = "v() {\n    [=>] : { mark: dot, x: inf, y: { a: 1 }, z: k, size: q(1), text: { a: 1 } },\n}\n";
    let s = read(source, "v", "0");
    let visual: Vec<_> = s
        .diagnostics
        .iter()
        .filter(|d| d.code != "likely-typo")
        .collect();
    assert_eq!(
        visual.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(),
        [
            "not-finite",
            "not-a-number",
            "unbound",
            "unbound",
            "not-text"
        ]
    );
    assert_eq!(visual[2].message, "`z` depends on the free name `k`");
    assert_eq!(visual[3].message, "`size` depends on the free name `q`");
    assert!(!s.marks[0].drawn);
    let s = read("v: 3\n", "v", "0");
    assert_eq!(codes(&s), ["not-a-block"]);
    assert_eq!(s.marks, []);
}

#[test]
fn a_native_is_not_a_free_name_but_its_argument_may_be() {
    // `cos(turn)` stays an atom in the reading, and the free name in it is `turn`, not `cos`.
    let source = "v() {\n    [=>] : { mark: dot, x: (r + 9)*cos(turn), y: sqrt(k) + exp(m), size: sin(cos(turn) + q(1)) },\n}\n";
    let s = read(source, "v", "1");
    let visual: Vec<_> = s
        .diagnostics
        .iter()
        .filter(|d| d.code != "likely-typo")
        .collect();
    let messages: Vec<&str> = visual.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "`x` depends on the free names `r` and `turn`",
            "`y` depends on the free names `k` and `m`",
            "`size` depends on the free names `q` and `turn`",
        ]
    );
    assert_eq!(
        visual.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(),
        ["unbound"; 3]
    );
    assert_eq!(
        visual[0].notes,
        ["help: define `r` and `turn` in the program"]
    );
}

#[test]
fn a_read_that_runs_out_of_budget_is_unfinished() {
    let source = "n(a_t) {\n    [a_t] : 0,\n    [a_t + 1_t =>] : n(a_t + 1_t) + 1,\n}\n\
                  v(a_t) {\n    [a_t =>] : { mark: dot, x: n(a_t) },\n}\n";
    let mut req = Request {
        source: source.into(),
        query: "v(0_t)".into(),
        at: "1000".into(),
        budget: Some(10),
        ..Default::default()
    };
    let s = scene(&req);
    // The core reads the view's block as a whole, so the whole view is unfinished.
    let d = only(&s, "unfinished");
    assert!(
        d.message.starts_with("`v(0_t)` is unfinished after "),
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
    let s = read(BALL, "ball_view(0_t, 1)", "1 +");
    assert!(!s.diagnostics.is_empty());
    assert_eq!(s.at, None);
}

#[test]
fn core_fixes_only_point_into_the_authored_source() {
    let source = "bad: 2 × 3\n";
    let s = scene(&Request {
        source: source.into(),
        view: Some("other: 4 ÷ 2\n".into()),
        query: "bad".into(),
        at: "0".into(),
        ..Default::default()
    });
    let fixes: Vec<_> = s.diagnostics.iter().flat_map(|d| &d.fixes).collect();
    assert_eq!(fixes.len(), 1);
    assert_eq!(&source[fixes[0].span.start..fixes[0].span.end], "×");
    assert_eq!(fixes[0].replacement, "*");
}

#[test]
fn core_typo_warnings_are_passed_through() {
    let source = "falling: 2\nview() { [=>] : { mark: dot, x: fallng }, }\n";
    let s = read(source, "view", "0");
    assert_eq!(only(&s, "likely-typo").severity, Severity::Warning);
    assert_eq!(only(&s, "unbound").severity, Severity::Error);
}

// Families: README V.F.

const STARS: &str = "sx() {\n    [0_t] : 3,\n    [1_t] : 1,\n}\n\
                     sy() {\n    [0_t] : 5,\n    [1_t] : 9,\n}\n\
                     star(k, at) {\n    [=>] : { mark: dot, x: sx(k_t), y: sy(k_t) + 0.1*at },\n}\n";

/// The member of a family a mark belongs to: its name and its point.
fn point(m: &SceneMark) -> (&str, &str) {
    match &m.member {
        Some(Member::Point { name, value }) => (name, &value.key),
        m => panic!("not a point: {m:?}"),
    }
}

fn spread(source: &str, name: &str, over: &str, at: &str) -> Scene {
    scene(&Request {
        source: source.into(),
        query: format!("star(k, {at})"),
        at: at.into(),
        spread: Some(Spread::Points {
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
        .map(|m| (point(m).1, key(&m.x), key(&m.y)))
        .collect();
    assert_eq!(got, [("0", "3", "26/5"), ("1", "1", "46/5")]);
    assert!(s.marks.iter().all(|m| point(m).0 == "k" && m.drawn));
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
fn piano_roll_example_maps_midi_notes_to_time_pitch_segments() {
    let request: Request =
        serde_json::from_str(include_str!("../examples/piano-roll.json")).unwrap();
    let s = scene(&request);
    assert_eq!(s.diagnostics, []);
    assert_eq!(s.marks.len(), 3);
    let lines: Vec<(&str, &str, &str, &str)> = s
        .marks
        .iter()
        .map(|m| (key(&m.x), key(&m.x2), key(&m.y), key(&m.y2)))
        .collect();
    assert_eq!(
        lines,
        [
            ("0", "2", "60", "60"),
            ("1", "3", "64", "64"),
            ("3", "4", "67", "67"),
        ]
    );
    assert!(
        s.marks
            .iter()
            .all(|m| m.mark == Some(Mark::Line) && m.drawn)
    );
}

#[test]
fn gantt_example_maps_tasks_to_time_and_spaced_rows() {
    let request: Request = serde_json::from_str(include_str!("../examples/gantt.json")).unwrap();
    let s = scene(&request);
    assert_eq!(s.diagnostics, []);
    assert_eq!(s.marks.len(), 3);
    let lines: Vec<(&str, &str, &str, &str)> = s
        .marks
        .iter()
        .map(|m| (key(&m.x), key(&m.x2), key(&m.y), key(&m.y2)))
        .collect();
    assert_eq!(
        lines,
        [
            ("0", "3", "0", "0"),
            ("2", "5", "10", "10"),
            ("3", "6", "20", "20"),
        ]
    );
    assert!(
        s.marks
            .iter()
            .all(|m| m.mark == Some(Mark::Line) && m.drawn)
    );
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
    let s = read(STARS, "star(k, 2)", "2");
    assert_eq!(codes(&s), ["unbound"]);
    assert_eq!(
        s.diagnostics[0].message,
        "`star(k, 2)` depends on the free name `k`"
    );
    assert_eq!(s.marks, []);
}

// Dimensions: design record §71.

#[test]
fn a_scene_uses_the_dimensions_its_marks_write() {
    assert_eq!(
        read(BALL, "ball_view(0_t, 1)", "1").dimensions,
        [Dimension::Y]
    );
    // A key with no value is still written: at 7 `y` is a gap of `height`.
    assert_eq!(
        read(BALL, "ball_view(0_t, 7)", "7").dimensions,
        [Dimension::Y]
    );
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
                  star(k, at) {\n    [=>] : { mark: dot, y: sy(k_t) },\n    [k_t] : { x: 1 },\n}\n";
    for (at, lacking) in [("0", "1"), ("1", "0")] {
        let s = spread(source, "k", "sy", at);
        assert_eq!(codes(&s), ["position-missing"], "at {at}");
        assert_eq!(labelled(source, &s.diagnostics[0]), "mark: dot");
        assert_eq!(s.dimensions, [Dimension::X, Dimension::Y]);
        let absent: Vec<&str> = s
            .marks
            .iter()
            .filter(|m| m.drawn && m.x == Prop::Absent)
            .map(|m| point(m).1)
            .collect();
        assert_eq!(absent, [lacking], "at {at}");
    }
    // Between the instants no star writes `x`.
    let s = spread(source, "k", "sy", "1/2");
    assert_eq!(s.diagnostics, []);
    assert_eq!(s.dimensions, [Dimension::Y]);
}

// Views over the program's streams: ROADMAP III item 8, design record §73.

/// `view` read for each stream of `source`, as Lanes reads them with `index`, or Orbit without.
fn over(source: &str, view: &str, index: bool, streams: Option<&[&str]>, at: &str) -> Scene {
    scene(&Request {
        source: source.into(),
        view: Some(view.into()),
        query: if index {
            format!("lane(f, row, {at})")
        } else {
            format!("orbit(f, {at})")
        },
        at: at.into(),
        spread: Some(Spread::Streams {
            stream: "f".into(),
            index: index.then(|| "row".into()),
            streams: streams.map(|names| names.iter().map(|n| n.to_string()).collect()),
        }),
        ..Default::default()
    })
}

fn lanes(source: &str, at: &str) -> Scene {
    over(source, views::LANES, true, None, at)
}

/// The stream a mark was read for, and its place.
fn stream(m: &SceneMark) -> (&str, usize) {
    match &m.member {
        Some(Member::Stream { stream, index }) => (stream, *index),
        m => panic!("not a stream: {m:?}"),
    }
}

/// Each listed stream: its name, its place, and why it draws nothing.
fn listed(s: &Scene) -> Vec<(&str, Option<usize>, Option<Reason>)> {
    s.streams
        .iter()
        .map(|l| (l.name.as_str(), l.index, l.reason))
        .collect()
}

/// Orbit, with `r` and `turn` bound in a copy of the view: 10 and 2π/5.
fn orbit_copy() -> String {
    format!("{}\nr: 10\nturn: 1.2566370614359172\n", views::ORBIT)
}

#[test]
fn the_built_in_views_are_programs_without_errors() {
    for view in [views::LANES, views::ORBIT] {
        assert!(
            Model::compile(view)
                .diagnostics()
                .iter()
                .all(|d| d.severity != Severity::Error),
            "{view}"
        );
    }
}

#[test]
fn lanes_reads_each_stream_and_lists_every_stream() {
    let s = lanes(LANE_SOURCE, "1");
    let [m] = s.marks.as_slice() else {
        panic!("one mark: {:#?}", s.marks)
    };
    assert_eq!(stream(m), ("height", 0));
    // Row 0 is on the axis whatever `gap` is.
    assert_eq!((m.drawn, key(&m.x), key(&m.y)), (true, "1", "9"));
    assert_eq!(s.dimensions, [Dimension::X, Dimension::Y]);
    assert_eq!(
        listed(&s),
        [
            ("height", Some(0), None),
            ("mint", Some(1), Some(Reason::NotANumber)),
            ("red", Some(2), Some(Reason::NotANumber)),
            ("lane", None, Some(Reason::View)),
        ]
    );
    let from: Vec<Option<&str>> = s
        .streams
        .iter()
        .map(|l| l.from.map(|f| &LANE_SOURCE[f.start..f.end]))
        .collect();
    // The view is not the program, so no span points into it.
    assert_eq!(from, [Some("height"), Some("mint"), Some("red"), None]);
    let ends: Vec<&str> = s.streams[0]
        .endpoints
        .as_ref()
        .unwrap()
        .iter()
        .map(|n| n.key.as_str())
        .collect();
    assert_eq!(ends, ["0", "5"]);
    assert_eq!(s.streams[1].endpoints.as_ref().map(Vec::len), Some(0));
    assert_eq!(codes(&s), ["stream-not-a-number", "stream-not-a-number"]);
    let d = &s.diagnostics[0];
    assert_eq!(d.severity, Severity::Warning);
    assert_eq!(
        d.message,
        "`mint` reads a block at 1, and `lane` places numbers"
    );
    assert_eq!(labelled(LANE_SOURCE, d), "mint: { r: 0.6, g: 1, b: 0.8 }");
    assert_eq!(
        d.notes,
        ["note: `f()` is a block, and arithmetic needs a number"]
    );
}

#[test]
fn a_stream_with_no_value_keeps_its_place_and_draws_nothing() {
    let s = lanes(LANE_SOURCE, "6");
    assert_eq!(s.marks, []);
    assert_eq!(s.dimensions, []);
    assert_eq!(listed(&s)[0], ("height", Some(0), Some(Reason::NoValue)));
}

#[test]
fn lanes_rows_go_down_by_gap_and_a_negative_gap_reverses_them() {
    let source = "a: 1\nb: 1\nc: 1\n";
    for (gap, ys) in [("2", ["1", "-1", "-3"]), ("-2", ["1", "3", "5"])] {
        let view = format!("{}gap: {gap}\n", views::LANES);
        let s = over(source, &view, true, None, "0");
        assert_eq!(s.diagnostics, []);
        let got: Vec<(&str, &str)> = s.marks.iter().map(|m| (stream(m).0, key(&m.y))).collect();
        assert_eq!(got, [("a", ys[0]), ("b", ys[1]), ("c", ys[2])], "gap {gap}");
    }
}

#[test]
fn orbit_leaves_r_and_turn_free_until_they_are_bound() {
    let s = over(LANE_SOURCE, views::ORBIT, false, None, "1");
    let unbound: Vec<&str> = s
        .diagnostics
        .iter()
        .filter(|d| d.code == "unbound")
        .map(|d| d.message.as_str())
        .collect();
    assert_eq!(
        unbound,
        [
            "`x` depends on the free names `r` and `turn`",
            "`y` depends on the free names `r` and `turn`"
        ]
    );
    let [m] = s.marks.as_slice() else { panic!() };
    assert_eq!((stream(m), m.drawn), (("height", 0), false));

    // Bound in a copy of the view, or by the program: the program's binding is an input of the
    // view, not a stream to draw.
    let bound = format!("{LANE_SOURCE}r: 10\nturn: 1.2566370614359172\n");
    for (source, view) in [
        (LANE_SOURCE, orbit_copy()),
        (&bound[..], views::ORBIT.to_string()),
    ] {
        let s = over(source, &view, false, None, "1");
        assert_eq!(
            codes(&s),
            ["stream-not-a-number", "stream-not-a-number"],
            "{source}"
        );
        let [m] = s.marks.as_slice() else { panic!() };
        assert_eq!(
            (stream(m), key(&m.x), key(&m.y)),
            (("height", 0), "~5.871322893124002", "~18.070073809607916")
        );
        let reasons: Vec<(&str, Option<Reason>)> = s
            .streams
            .iter()
            .filter(|l| l.name == "r" || l.name == "turn")
            .map(|l| (l.name.as_str(), l.reason))
            .collect();
        let why = if source.contains("r: 10") {
            Reason::ViewInput
        } else {
            Reason::View
        };
        assert_eq!(reasons, [("r", Some(why)), ("turn", Some(why))]);
    }
}

#[test]
fn coincident_marks_keep_their_streams() {
    let s = over("a: 1\nb: 1\n", &orbit_copy(), false, None, "0");
    assert_eq!(s.diagnostics, []);
    let got: Vec<((&str, usize), &str, &str)> = s
        .marks
        .iter()
        .map(|m| (stream(m), key(&m.x), key(&m.y)))
        .collect();
    // `cos` reads approximately (README II.F), so `x` is `~11.0`.
    assert_eq!(got, [(("a", 0), "~11.0", "0"), (("b", 1), "~11.0", "0")]);
}

#[test]
fn the_view_neither_shadows_nor_captures_a_program_name() {
    // The program defines `f` and `row`, the names Lanes reads its stream and row by, and a
    // stream that reads them.
    let source = "f: 3\nrow: 7\nreads_f() {\n    [0_t => 2_t] : f + row,\n}\n\
                  height() {\n    [0_t => 5_t] : 9,\n}\n";
    let model = Model::compile(source);
    let at = model.coordinate("1", None).unwrap();
    let alone: Vec<String> = ["f", "row", "reads_f", "height"]
        .iter()
        .map(|name| match model.query(name).unwrap().read(&at, None) {
            Reading::Value {
                value: Value::Number(n),
                ..
            } => n.key,
            r => panic!("{name}: {r:?}"),
        })
        .collect();
    assert_eq!(alone, ["3", "7", "10", "9"]);

    let view = format!("{}gap: 1\n", views::LANES);
    let s = over(source, &view, true, None, "1");
    assert_eq!(s.diagnostics, []);
    // Each stream reads as it does alone, less its row.
    let got: Vec<(&str, usize, &str)> = s
        .marks
        .iter()
        .map(|m| (stream(m).0, stream(m).1, key(&m.y)))
        .collect();
    assert_eq!(
        got,
        [
            ("f", 0, "3"),
            ("row", 1, "6"),
            ("reads_f", 2, "8"),
            ("height", 3, "6")
        ]
    );
}

#[test]
fn the_request_can_choose_the_streams_and_their_order() {
    let view = format!("{}gap: 1\n", views::LANES);
    let chosen = ["heigt", "red", "height", "red"];
    let s = over(LANE_SOURCE, &view, true, Some(&chosen), "1");
    assert_eq!(
        listed(&s),
        [
            ("red", Some(0), Some(Reason::NotANumber)),
            ("height", Some(1), None),
            ("mint", None, Some(Reason::NotSelected)),
            ("lane", None, Some(Reason::View)),
            ("gap", None, Some(Reason::View)),
        ]
    );
    let d = only(&s, "unknown-stream");
    assert_eq!(d.message, "`heigt` is not a stream in the program");
    assert_eq!(d.notes, ["help: did you mean `height`?"]);
    let [m] = s.marks.as_slice() else { panic!() };
    assert_eq!((stream(m), key(&m.y)), (("height", 1), "8"));
}

#[test]
fn a_view_with_no_stream_to_draw_says_why_of_each() {
    let source = "v(k) {\n    [=>] : k,\n}\nw(a_t) {\n    [a_t] : 1,\n}\n";
    let s = lanes(source, "1");
    let d = only(&s, "no-streams");
    assert_eq!(d.severity, Severity::Error);
    assert_eq!(d.message, "`lane` has nothing to draw: no eligible streams");
    assert_eq!(
        d.notes,
        [
            "note: `v` takes value inputs",
            "note: `w` takes an anchor",
            "note: `lane` is part of the view"
        ]
    );
    let l = d.labels.iter().find(|l| l.primary).unwrap();
    assert_eq!(l.span.origin, Origin::Query);
    assert_eq!(s.marks, []);

    let s = over(source, views::ORBIT, false, Some(&[]), "1");
    assert_eq!(
        only(&s, "no-streams").message,
        "`orbit` has nothing to draw: no eligible streams"
    );
}

#[test]
fn a_stream_spread_needs_two_names_a_program_can_bind() {
    for (stream, index) in [("f", Some("f")), ("f f", None), ("f", Some("1"))] {
        let s = scene(&Request {
            source: "a: 1\n".into(),
            view: Some(views::LANES.into()),
            query: "lane(f, row, 0)".into(),
            at: "0".into(),
            spread: Some(Spread::Streams {
                stream: stream.into(),
                index: index.map(Into::into),
                streams: None,
            }),
            ..Default::default()
        });
        assert_eq!(codes(&s), ["spread-name"], "{stream} {index:?}");
        assert_eq!(s.streams, []);
    }
}

#[test]
fn a_stream_breaks_at_the_finite_ends_of_its_scopes() {
    let source = "a() {\n    [=> -1_t] : 0,\n    [2_t] : 1,\n    [3_t => inf_t] : 2,\n    [undefined_t] : 3,\n}\n\
                  b() {\n    [k_t => 2_t] : 1,\n}\n";
    let s = lanes(source, "0");
    let ends: Vec<Option<Vec<&str>>> = s
        .streams
        .iter()
        .filter(|l| l.index.is_some())
        .map(|l| {
            l.endpoints
                .as_ref()
                .map(|e| e.iter().map(|n| n.key.as_str()).collect())
        })
        .collect();
    // `b`'s first end does not read as a number, so its ends are not known.
    assert_eq!(ends, [Some(vec!["-1", "2", "3"]), None]);
}

#[test]
fn scope_ends_sort_even_when_exact_coordinates_round_to_the_same_float() {
    let source = "a() {\n    [9007199254740993_t] : 1,\n    [9007199254740992_t] : 2,\n}\n";
    let scene = lanes(source, "9007199254740992");
    let ends = scene.streams[0].endpoints.as_ref().unwrap();
    assert_eq!(
        ends.iter().map(|n| n.key.as_str()).collect::<Vec<_>>(),
        ["9007199254740992", "9007199254740993"]
    );
}
