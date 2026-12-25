//! The vocabulary: the keys a view may write and the marks it may draw. Both lists are the
//! author's (README XI.B, ROADMAP III); nothing here is tuned.

use serde::Serialize;

/// A key of a view's block, in the order the scene writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Key {
    Mark,
    X,
    Y,
    Z,
    X2,
    Y2,
    Z2,
    Size,
    Fill,
    Text,
}

impl Key {
    pub const ALL: [Key; 10] = [
        Key::Mark,
        Key::X,
        Key::Y,
        Key::Z,
        Key::X2,
        Key::Y2,
        Key::Z2,
        Key::Size,
        Key::Fill,
        Key::Text,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Key::Mark => "mark",
            Key::X => "x",
            Key::Y => "y",
            Key::Z => "z",
            Key::X2 => "x2",
            Key::Y2 => "y2",
            Key::Z2 => "z2",
            Key::Size => "size",
            Key::Fill => "fill",
            Key::Text => "text",
        }
    }

    pub fn parse(name: &str) -> Option<Key> {
        Key::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Positions and the size are lengths in model units, so they must read as numbers. `fill` is
    /// a colour (crate::fill), `text` is shown as read, and `mark` names a mark.
    pub fn numeric(self) -> bool {
        matches!(
            self,
            Key::X | Key::Y | Key::Z | Key::X2 | Key::Y2 | Key::Z2 | Key::Size
        )
    }

    /// The dimension a position key places a mark along: a line's `x2` counts for x.
    pub fn dimension(self) -> Option<Dimension> {
        match self {
            Key::X | Key::X2 => Some(Dimension::X),
            Key::Y | Key::Y2 => Some(Dimension::Y),
            Key::Z | Key::Z2 => Some(Dimension::Z),
            _ => None,
        }
    }
}

/// A dimension of the view. A scene uses the dimensions its marks write, so a view that writes
/// no `z` is flat, and one that writes only `y` places its marks along one line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Dimension {
    X,
    Y,
    Z,
}

impl Dimension {
    pub const ALL: [Dimension; 3] = [Dimension::X, Dimension::Y, Dimension::Z];

    pub fn name(self) -> &'static str {
        match self {
            Dimension::X => "x",
            Dimension::Y => "y",
            Dimension::Z => "z",
        }
    }
}

/// What a mark draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    /// A point at (x, y, z).
    Dot,
    /// The segment from (x, y, z) to (x2, y2, z2), as SVG's `<line>`.
    Line,
    /// The `text` key, at (x, y, z).
    Text,
}

impl Mark {
    pub const ALL: [Mark; 3] = [Mark::Dot, Mark::Line, Mark::Text];

    pub fn name(self) -> &'static str {
        match self {
            Mark::Dot => "dot",
            Mark::Line => "line",
            Mark::Text => "text",
        }
    }

    pub fn parse(name: &str) -> Option<Mark> {
        Mark::ALL.into_iter().find(|m| m.name() == name)
    }

    /// The keys the mark is drawn from. Every mark sits at (x, y, z) and has a size and a fill;
    /// only a line has a second end, and only text has text.
    pub fn keys(self) -> &'static [Key] {
        match self {
            Mark::Dot => &[Key::X, Key::Y, Key::Z, Key::Size, Key::Fill],
            Mark::Line => &[
                Key::X,
                Key::Y,
                Key::Z,
                Key::X2,
                Key::Y2,
                Key::Z2,
                Key::Size,
                Key::Fill,
            ],
            Mark::Text => &[Key::X, Key::Y, Key::Z, Key::Size, Key::Fill, Key::Text],
        }
    }
}

/// Whether `a` becomes `b` by exactly one insertion, deletion or substitution of a character: the
/// "one edit" of README IV and VII.G.
pub fn one_edit(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (short, long) = if a.len() <= b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    if long.len() - short.len() > 1 {
        return false;
    }
    let head = short
        .iter()
        .zip(long.iter())
        .take_while(|(x, y)| x == y)
        .count();
    if short.len() == long.len() {
        head < short.len() && short[head + 1..] == long[head + 1..]
    } else {
        short[head..] == long[head + 1..]
    }
}

/// The names one edit from `name`, in the order given.
pub fn suggestions<'a>(name: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    names.into_iter().filter(|n| one_edit(name, n)).collect()
}

/// `did you mean `a`?`, `did you mean `a` or `b`?`, `did you mean `a`, `b` or `c`?`.
pub fn did_you_mean(names: &[&str]) -> Option<String> {
    Some(format!("help: did you mean {}?", either(names, "or")?))
}

/// `a`, `a` or `b`, `a`, `b` or `c`; `None` for no names.
pub(crate) fn either(names: &[&str], word: &str) -> Option<String> {
    let quoted: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
    match quoted.as_slice() {
        [] => None,
        [one] => Some(one.clone()),
        [init @ .., last] => Some(format!("{} {word} {last}", init.join(", "))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_edit_is_one_insertion_deletion_or_substitution() {
        assert!(one_edit("fil", "fill"));
        assert!(one_edit("fill", "fil"));
        assert!(one_edit("fila", "fill"));
        assert!(one_edit("x3", "x2"));
        assert!(!one_edit("fill", "fill"));
        assert!(!one_edit("fi", "fill"));
        assert!(!one_edit("lfil", "fill"));
        assert!(!one_edit("dto", "dot"));
        assert_eq!(suggestions("w", Key::ALL.map(Key::name)), ["x", "y", "z"]);
        assert_eq!(
            did_you_mean(&["x", "y", "z"]).unwrap(),
            "help: did you mean `x`, `y` or `z`?"
        );
        assert_eq!(did_you_mean(&[]), None);
    }
}
