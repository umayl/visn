//! Families (README V.F, design record §34): a view with a value input, such as `star(k)`, read
//! once for each point of a list, such as `sx`. The points come from the core: `sx(k_t)` with `k`
//! free reads as one case per range of `k`, and the cases that are single points with a value are
//! the list's points. Each member is then read with `k` bound to its point.

use crate::scene::{Cx, Member, Request, Spread, entry_from, no_value};
use crate::span::error;
use isn::api::{Coordinate, Model, Number, Reading, StreamOutline};

pub(crate) fn spread(cx: &mut Cx, model: &Model, req: &Request, spread: &Spread, at: &Coordinate) {
    let outline = model.outline();
    let name = &spread.name;
    if !is_name(name) {
        cx.push(error(
            "spread-name",
            format!("`{name}` is not a name a program can bind, so it cannot be spread"),
            None,
            Vec::new(),
        ));
        return;
    }
    if let Some(s) = outline.streams.iter().find(|s| s.name == *name) {
        cx.push(error(
            "spread-name",
            format!("`{name}` is defined in the program, so it cannot be spread"),
            Some((s.name_span, "defined here")),
            vec!["note: a family spreads a free name".into()],
        ));
        return;
    }
    let Some(list) = outline.streams.iter().find(|s| s.name == spread.over) else {
        cx.push(error(
            "spread-list",
            format!(
                "`{}` is not a stream in the program, so it has no points to spread over",
                spread.over
            ),
            None,
            Vec::new(),
        ));
        return;
    };
    if !list.params.is_empty() {
        cx.push(error(
            "spread-list",
            format!("`{}` takes inputs, and a list takes none", list.name),
            Some((list.name_span, "takes inputs")),
            Vec::new(),
        ));
        return;
    }
    let points = match model.query(&format!("{}({name}_t)", list.name)) {
        Ok(q) => points(cx, &q.read(at, req.budget), name, list),
        Err(diags) => {
            diags.into_iter().for_each(|d| cx.push(d));
            return;
        }
    };
    // Binding after the program keeps every span of the program where it was.
    let sep = if req.source.is_empty() || req.source.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    for value in points {
        let member = Model::compile(&format!("{}{sep}{name}: {}\n", req.source, value.key));
        match member.query(&req.query) {
            Ok(q) => cx.view(
                &q.read(at, req.budget),
                Some(Member {
                    name: name.clone(),
                    value,
                }),
            ),
            Err(diags) => diags.into_iter().for_each(|d| cx.push(d)),
        }
    }
}

/// Whether the core reads `name` as one name that a program may define.
fn is_name(name: &str) -> bool {
    let m = Model::compile(&format!("{name}: 0\n"));
    let streams = m.outline().streams;
    m.diagnostics().is_empty() && streams.len() == 1 && streams[0].name == name
}

/// The list's points, in order, from the reading of `list(name_t)` with `name` free.
fn points(cx: &mut Cx, r: &Reading, name: &str, list: &StreamOutline) -> Vec<Number> {
    let here = |r: &Reading| entry_from(r).unwrap_or(list.name_span);
    let mut points = Vec::new();
    match r {
        Reading::Cases { cases } => {
            for case in cases {
                if matches!(case.reading, Reading::Gap { .. }) {
                    continue;
                }
                let [cond] = case.when.as_slice() else {
                    let names: Vec<String> = case.when.iter().map(|c| c.name.clone()).collect();
                    cx.unbound(&format!("`{}`", list.name), &names, Some(list.name_span));
                    continue;
                };
                if cond.name != name {
                    cx.unbound(
                        &format!("`{}`", list.name),
                        std::slice::from_ref(&cond.name),
                        Some(list.name_span),
                    );
                    continue;
                }
                match (&cond.lo, &cond.hi) {
                    (Some(lo), Some(hi))
                        if lo.closed && hi.closed && lo.value.key == hi.value.key =>
                    {
                        if lo.value.exact {
                            points.push(lo.value.clone());
                        } else {
                            cx.push(error(
                                "spread-approximate",
                                format!("`{}` has a point at {}, which is approximate", list.name, lo.value.display),
                                Some((here(&case.reading), "an approximate point")),
                                vec!["note: a member is bound to its point exactly, and an approximate point has no exact value".into()],
                            ));
                        }
                    }
                    _ => cx.push(error(
                        "spread-list",
                        format!(
                            "`{}` has a value for {}, so it is not a list of points there",
                            list.name, cond.display
                        ),
                        Some((here(&case.reading), "covers a span")),
                        Vec::new(),
                    )),
                }
            }
        }
        Reading::Gap { .. } => {}
        r if no_value(r) || matches!(r, Reading::Value { .. }) => cx.push(error(
            "spread-list",
            format!(
                "`{}` has a value for every `{name}`, so it is not a list of points",
                list.name
            ),
            Some((here(r), "covers every coordinate")),
            Vec::new(),
        )),
        r => cx.unreadable(&format!("`{}`", list.name), r, Some(list.name_span)),
    }
    points
}
