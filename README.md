**Author:** Oladapo Oyelaja  
**Date:** 26 December 2026

# VISN

VISN writes views in [ISN](https://github.com/umayl/isn)'s own syntax. A view is an ordinary ISN stream whose block keys are visual, so VISN is a vocabulary, not syntax: ten keys, three marks and one colour rule. The ISN core reads the program and the view, and VISN checks the reading against the vocabulary. This repository holds the `visn` crate, which reads a view at a coordinate and turns the reading into a scene; the `visn scene` command, which does the same with JSON on standard input and output; and the scene format, plain JSON that a renderer draws without knowing ISN. The rest of [ROADMAP III](https://github.com/umayl/isn/blob/main/ROADMAP.md#iii-visn) is not built: edits on the drawing flowing back to the text, the built-in views Lanes and Orbit, views built from coordinate transforms with known inverses, and the six pictures from other fields.

## Contents

* [A first view](#a-first-view)
* [Keys and marks](#keys-and-marks)
* [Colour](#colour)
* [Absent keys](#absent-keys)
* [Diagnostics](#diagnostics)
* [Building and testing](#building-and-testing)
* [The scene format](#the-scene-format)

## A first view

The ball from [ISN's README, XI.B](https://github.com/umayl/isn#xib-visn), with `height` bound to a fall and `mint` and `red` bound to colours:

```isn
height() {
    [0ₜ ⇒ 5ₜ] : 10 - t,
}

mint: { r: 0.6, g: 1, b: 0.8 }
red: { r: 1, g: 0, b: 0 }

ball_view(xₜ) {
    [⇒] : {
        mark: dot,
        y: height(t),
        fill: mint,
    },
    [xₜ + 2ₜ] : {
        fill: red,
    },
}
```

`visn scene` reads a request on standard input and writes the scene on standard output:

```sh
visn scene < request.json
```

The request reads `ball_view(0ₜ)` at 1:

```json
{
  "source": "height() {\n    [0ₜ ⇒ 5ₜ] : 10 - t,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n\nball_view(xₜ) {\n    [⇒] : {\n        mark: dot,\n        y: height(t),\n        fill: mint,\n    },\n    [xₜ + 2ₜ] : {\n        fill: red,\n    },\n}\n",
  "query": "ball_view(0ₜ)",
  "at": "1"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {"key": "1", "display": "1", "exact": true, "float": 1.0},
  "dimensions": ["y"],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": true,
      "from": {"in": "source", "start": 142, "end": 151, "line": 10, "col": 9, "end_line": 10, "end_col": 18},
      "x": {"kind": "absent"},
      "y": {
        "kind": "number",
        "value": {"key": "9", "display": "9", "exact": true, "float": 9.0},
        "from": {"in": "source", "start": 161, "end": 173, "line": 11, "col": 9, "end_line": 11, "end_col": 21}
      },
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {
        "kind": "rgb",
        "r": {"key": "3/5", "display": "0.6", "exact": true, "float": 0.6},
        "g": {"key": "1", "display": "1", "exact": true, "float": 1.0},
        "b": {"key": "4/5", "display": "0.8", "exact": true, "float": 0.8},
        "from": {"in": "source", "start": 183, "end": 193, "line": 12, "col": 9, "end_line": 12, "end_col": 19}
      },
      "text": {"kind": "absent"}
    }
  ]
}
```

One dot. `y` is 9, won by `y: height(t)` on line 11, and `fill` is mint, won by `fill: mint` on line 12. Each `from` is a span of the program: byte offsets, 1-based lines, and columns in UTF-16 code units. The view writes no position but `y`, so `dimensions` is `["y"]`. `x` and `size` are `absent`, and the scene does not invent them. At 2, the instant of impact, the point `[xₜ + 2ₜ]` overrides `fill` alone: `fill` is `{ r: 1, g: 0, b: 0 }`, won by `fill: red` on line 15, and `y` is 8, still won by line 11.

## Keys and marks

| Key | Holds |
| --- | --- |
| `mark` | `dot`, `line` or `text` |
| `x`, `y`, `z` | where the mark is, in the program's units |
| `x2`, `y2`, `z2` | the other end of a line |
| `size` | a dot's diameter, a line's stroke width, or a text's em height, in the program's units |
| `fill` | a colour, `{ r, g, b }` |
| `text` | what a text mark shows |

| Mark | Draws | Uses |
| --- | --- | --- |
| `dot` | a point | `x`, `y`, `z`, `size`, `fill` |
| `line` | the segment from (`x`, `y`, `z`) to (`x2`, `y2`, `z2`) | `x`, `y`, `z`, `x2`, `y2`, `z2`, `size`, `fill` |
| `text` | `text`, at (`x`, `y`, `z`) | `x`, `y`, `z`, `size`, `fill`, `text` |

Positions and sizes are lengths in the program's own units, so a mark grows and shrinks as the camera zooms. A text's em height is the font's size, not the bounds of its glyphs. A path inside a value animates a key, as `size: 0.6 ⇒ 1.0` does. A request with `spread` reads a family such as `star(k)` once for each point of a list such as `sx`, and each mark says which member it belongs to. `dot`, `line` and `text` are ordinary names, so a program that binds `dot` changes what `mark: dot` reads.

## Colour

A fill is a block `{ r, g, b }` of gamma-encoded sRGB, each channel a number from 0 to 1. There is one colour space, and no hex or other notation. VISN knows no colour names: a name such as `mint` gets a colour only from a binding in the program or a pinned import, and the core resolves it before VISN sees the reading. A fill that is present but wrong is an error. It is never replaced by another colour, and a channel is never clamped. A fade goes one channel at a time, as `fill: { r: 1 ⇒ 0, g: 0, b: 0 ⇒ 1 }` does. A path between two whole colours is arithmetic on blocks, which the core refuses.

## Absent keys

A key the view did not write is `absent` in the scene, and the scene never gives it a value. The renderer draws something in its place, labelled "not authored":

* **Position.** A scene uses the dimensions its marks write, listed in `dimensions`. A line's `x2`, `y2` and `z2` count for their axes. A dimension no mark writes is one the view does not use, so a view without `z` is flat. A mark that leaves out a position other marks write is still drawn, at the centre of the view along that dimension, and the scene warns with `position-missing`. When the dimensions change while the user scrubs, the camera does not reframe or rotate by itself.
* **Size.** The renderer uses the theme's size for that kind of mark. The theme is the user's, so that size is not a number in VISN.
* **Fill.** The renderer paints the theme's foreground. A fill with no value here is different: the mark is left unpainted.

## Diagnostics

VISN's diagnostics have the shape of the core's, with a stable code and a label on the text to blame. An unknown key or mark gets a suggestion one edit away, from VISN's own keys and marks.

| Code | Meaning |
| --- | --- |
| `unknown-key` | A key that is not one of the ten |
| `unknown-mark` | A `mark` that is not `dot`, `line` or `text` |
| `mark-rebound` | A `mark` whose name the program binds to something that is not a mark |
| `missing-mark` | A block with no `mark` |
| `not-a-block` | A view that reads as a number or a name |
| `not-a-number`, `not-finite`, `not-text` | A key that cannot be drawn |
| `unbound`, `unfinished`, `read` | A view or key that depends on free names, runs out of budget, or meets an error in the core |
| `fill-unbound`, `fill-not-a-block`, `fill-missing-channel`, `fill-extra-key`, `fill-channel-not-a-number`, `fill-channel-not-finite`, `fill-channel-out-of-range` | A fill that is present but wrong |
| `spread-name`, `spread-list`, `spread-approximate` | A family that cannot be spread |
| `position-missing` | A warning: a mark leaves out a position the scene uses |

## Building and testing

VISN is written in Rust (edition 2024) and depends on the ISN core at a pinned commit.

```sh
cargo build
cargo test
cargo clippy --all-targets
cargo run --quiet -- scene < request.json
```

`cargo test` sends every request in this file and in [docs/scene.md](docs/scene.md) again, and fails if a single field of a scene differs.

## The scene format

[docs/scene.md](docs/scene.md) is the full contract: requests, scenes, marks, keys, absent keys, colour, paths, families, every diagnostic code, exit codes and versions, and the same values from Rust.
