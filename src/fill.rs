//! The colour rule (design record §69). A fill is a block `{ r, g, b }` in gamma-encoded sRGB,
//! each channel from 0 to 1. A name has a colour only through a binding in the program or an
//! import, which the core resolves before VISN sees the reading, so VISN knows no colour names. A
//! fill that is present but bad is reported: it is never replaced and never clamped.

use crate::scene::{Cx, Prop, entry_from, finite, heads, no_value, shown};
use crate::span::error;
use crate::vocabulary::{did_you_mean, either, suggestions};
use isn::api::{Keyed, Number, Reading, Span, Value};

/// The channels of a colour, in the order a fill writes them.
pub const CHANNELS: [&str; 3] = ["r", "g", "b"];

/// A fill whose reading has no value is unpainted; a fill the view never wrote stays
/// `Prop::Absent`, and the renderer paints it in the theme's foreground.
pub(crate) fn fill(cx: &mut Cx, r: &Reading, at: Option<Span>) -> Prop {
    match r {
        Reading::Value {
            value: Value::Block { entries },
            from,
        } => block(cx, entries, *from, at),
        Reading::Value {
            value: Value::Expression(e),
            from,
        } => {
            let names = heads(&e.names);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let colours = if names.len() == 1 {
                "a colour"
            } else {
                "colours"
            };
            let first = names.first().copied().unwrap_or_default();
            cx.push(error(
                "fill-unbound",
                format!(
                    "`fill` is `{}`, which has no colour until it is bound",
                    e.display
                ),
                from.and_then(|f| cx.texts.tail(&f, &e.display))
                    .or(at)
                    .map(|s| (s, "not bound")),
                vec![
                    "note: VISN knows no colour names: a name gets a colour only from a binding"
                        .into(),
                    format!(
                        "help: bind {} to {colours}, as `{first}: {{ r: …, g: …, b: … }}`",
                        either(&names, "and").unwrap_or_default(),
                    ),
                ],
            ));
            Prop::Invalid { from: *from }
        }
        Reading::Value { value, from } => {
            cx.push(error(
                "fill-not-a-block",
                format!(
                    "`fill` is {}, and a colour is a block `{{ r, g, b }}`",
                    shown(value)
                ),
                from.or(at).map(|s| (s, "not a block")),
                Vec::new(),
            ));
            Prop::Invalid { from: *from }
        }
        r if no_value(r) => Prop::NoValue { reading: r.clone() },
        r => {
            cx.unreadable("`fill`", r, at);
            Prop::Invalid {
                from: entry_from(r),
            }
        }
    }
}

fn block(cx: &mut Cx, entries: &[Keyed], from: Option<Span>, at: Option<Span>) -> Prop {
    let at = from.or(at);
    let mut channels: [Option<Number>; 3] = [None, None, None];
    let mut bad = false;
    let mut unpainted = None;
    for e in entries {
        let efrom = entry_from(&e.reading);
        let Some(i) = CHANNELS.iter().position(|c| *c == e.key) else {
            let near = suggestions(&e.key, CHANNELS);
            cx.push(error(
                "fill-extra-key",
                format!("`{}` is not a channel of a colour", e.key),
                efrom
                    .and_then(|f| cx.texts.head(&f, &e.key))
                    .or(efrom)
                    .or(at)
                    .map(|s| (s, "not a channel")),
                vec![did_you_mean(&near).unwrap_or_else(channels_note)],
            ));
            bad = true;
            continue;
        };
        let channel = CHANNELS[i];
        let here = efrom.or(at);
        match &e.reading {
            Reading::Value {
                value: Value::Number(n),
                ..
            } if !finite_channel(n) => {
                cx.push(error(
                    "fill-channel-not-finite",
                    format!(
                        "`{channel}` is {}, and a channel is a finite number from 0 to 1",
                        n.display
                    ),
                    here.map(|s| (s, "not finite")),
                    Vec::new(),
                ));
                bad = true;
            }
            Reading::Value {
                value: Value::Number(n),
                ..
            } if !unit(n) => {
                cx.push(error(
                    "fill-channel-out-of-range",
                    format!("`{channel}` is {}, outside 0 to 1", n.display),
                    here.map(|s| (s, "out of range")),
                    vec!["note: a channel is never clamped".into()],
                ));
                bad = true;
            }
            Reading::Value {
                value: Value::Number(n),
                ..
            } => channels[i] = Some(n.clone()),
            Reading::Value { value, .. } => {
                cx.push(error(
                    "fill-channel-not-a-number",
                    format!(
                        "`{channel}` is {}, and a channel is a number from 0 to 1",
                        shown(value)
                    ),
                    here.map(|s| (s, "not a number")),
                    Vec::new(),
                ));
                bad = true;
            }
            r if no_value(r) => {
                unpainted.get_or_insert_with(|| r.clone());
            }
            r => {
                cx.unreadable(&format!("`{channel}` of `fill`"), r, here);
                bad = true;
            }
        }
    }
    let missing: Vec<&str> = CHANNELS
        .into_iter()
        .filter(|c| !entries.iter().any(|e| e.key == *c))
        .collect();
    if let Some(list) = either(&missing, "or") {
        cx.push(error(
            "fill-missing-channel",
            format!("`fill` has no {list}"),
            at.map(|s| (s, "missing a channel")),
            vec![channels_note()],
        ));
        bad = true;
    }
    match (bad, unpainted, channels) {
        (true, _, _) => Prop::Invalid { from },
        (false, Some(reading), _) => Prop::NoValue { reading },
        (false, None, [Some(r), Some(g), Some(b)]) => Prop::Rgb { r, g, b, from },
        (false, None, _) => unreachable!("every channel is present, valid or reported"),
    }
}

fn channels_note() -> String {
    format!(
        "note: a colour has the channels {}",
        either(&CHANNELS, "and").expect("channels")
    )
}

/// ∞ and -∞ are exact numbers, but no channel. An approximate value is finite when its float is.
fn finite_channel(n: &Number) -> bool {
    n.key != "inf" && n.key != "-inf" && (n.exact || finite(n))
}

/// Whether 0 ≤ n ≤ 1, exactly. An exact key is a fraction in lowest terms with a positive
/// denominator (docs/json.md VI), so p/q ≤ 1 exactly when p ≤ q, compared as decimal numerals.
fn unit(n: &Number) -> bool {
    if !n.exact {
        return (0.0..=1.0).contains(&n.float);
    }
    if n.key.starts_with('-') {
        return false;
    }
    let (p, q) = n.key.split_once('/').unwrap_or((&n.key, "1"));
    p.len() < q.len() || (p.len() == q.len() && p <= q)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(key: &str) -> Number {
        Number {
            key: key.into(),
            display: key.into(),
            exact: true,
            float: 0.0,
        }
    }

    #[test]
    fn unit_compares_exact_fractions_exactly() {
        for key in [
            "0",
            "1",
            "1/2",
            "999/1000",
            "100000000000000000000001/100000000000000000000002",
        ] {
            assert!(unit(&exact(key)), "{key}");
        }
        for key in [
            "-1/2",
            "3/2",
            "2",
            "1001/1000",
            "100000000000000000000001/100000000000000000000000",
        ] {
            assert!(!unit(&exact(key)), "{key}");
        }
    }
}
