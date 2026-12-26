**Author:** Oladapo Oyelaja  
**Date:** 26 December 2026

# VISN

VISN writes views in [ISN](https://github.com/umayl/isn)'s own syntax. A view is an ordinary ISN stream whose block keys are visual, so VISN is a vocabulary, not syntax: ten keys, three marks and one colour rule. The ISN core reads the program and the view, and VISN checks the reading against the vocabulary. This repository holds the `visn` crate, which reads a view at a coordinate and turns the reading into a scene; the `visn scene` command, which does the same with JSON on standard input and output; the scene format, plain JSON that a renderer draws without knowing ISN; and the built-in views Lanes and Orbit. The [piano roll and Gantt chart sketches](docs/pictures.md) use existing VISN semantics, but do not reuse Lanes and do not satisfy the six-pictures-from-Lanes item in [ROADMAP III](https://github.com/umayl/isn/blob/main/ROADMAP.md#iii-visn), which remains unimplemented. Edits on the drawing flowing back to the text and views built from coordinate transforms with known inverses are also not built.

## Contents

* [A first view](#a-first-view)
* [Keys and marks](#keys-and-marks)
* [Colour](#colour)
* [Absent keys](#absent-keys)
* [Lanes and Orbit](#lanes-and-orbit)
* [Related field sketches](#related-field-sketches)
* [Diagnostics](#diagnostics)
* [Building and testing](#building-and-testing)
* [The scene format](#the-scene-format)

## A first view

The ball from [ISN's README, XI.B](https://github.com/umayl/isn#xib-visn), with `height` bound to a fall and `mint` and `red` bound to colours:

```isn
height(at) {
    [0ₜ ⇒ 5ₜ] : 10 - at,
}

mint: { r: 0.6, g: 1, b: 0.8 }
red: { r: 1, g: 0, b: 0 }

ball_view(xₜ, at) {
    [⇒] : {
        mark: dot,
        y: height(at),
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

The request reads `ball_view(0ₜ, 1)` at 1:

```json
{
  "source": "height(at) {\n    [0ₜ ⇒ 5ₜ] : 10 - at,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n\nball_view(xₜ, at) {\n    [⇒] : {\n        mark: dot,\n        y: height(at),\n        fill: mint,\n    },\n    [xₜ + 2ₜ] : {\n        fill: red,\n    },\n}\n",
  "query": "ball_view(0ₜ, 1)",
  "at": "1"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {
    "key": "1",
    "display": "1",
    "exact": true,
    "float": 1.0
  },
  "dimensions": [
    "y"
  ],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": true,
      "from": {
        "in": "source",
        "start": 149,
        "end": 158,
        "line": 10,
        "col": 9,
        "end_line": 10,
        "end_col": 18
      },
      "x": {
        "kind": "absent"
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "9",
          "display": "9",
          "exact": true,
          "float": 9.0
        },
        "from": {
          "in": "source",
          "start": 168,
          "end": 181,
          "line": 11,
          "col": 9,
          "end_line": 11,
          "end_col": 22
        }
      },
      "z": {
        "kind": "absent"
      },
      "x2": {
        "kind": "absent"
      },
      "y2": {
        "kind": "absent"
      },
      "z2": {
        "kind": "absent"
      },
      "size": {
        "kind": "absent"
      },
      "fill": {
        "kind": "rgb",
        "r": {
          "key": "3/5",
          "display": "0.6",
          "exact": true,
          "float": 0.6
        },
        "g": {
          "key": "1",
          "display": "1",
          "exact": true,
          "float": 1.0
        },
        "b": {
          "key": "4/5",
          "display": "0.8",
          "exact": true,
          "float": 0.8
        },
        "from": {
          "in": "source",
          "start": 191,
          "end": 201,
          "line": 12,
          "col": 9,
          "end_line": 12,
          "end_col": 19
        }
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

One dot. `y` is 9, won by `y: height(at)` on line 11, and `fill` is mint, won by `fill: mint` on line 12. Each `from` is a span of the program: byte offsets, 1-based lines, and columns in UTF-16 code units. The view writes no position but `y`, so `dimensions` is `["y"]`. `x` and `size` are `absent`, and the scene does not invent them. At 2, the instant of impact, the point `[xₜ + 2ₜ]` overrides `fill` alone: `fill` is `{ r: 1, g: 0, b: 0 }`, won by `fill: red` on line 15, and `y` is 8, still won by line 11.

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

Positions and sizes are lengths in the program's own units, so a mark grows and shrinks as the camera zooms. A text's em height is the font's size, not the bounds of its glyphs. Smooth change uses ordinary arithmetic on an explicit input; the `between` helper in the colour example shows one way to write it. A request with `spread` reads a family such as `star(k, at)` once for each point of a list such as `sx`, and each mark says which member it belongs to. `dot`, `line` and `text` are ordinary names, so a program that binds `dot` changes what `mark: dot` reads.

## Colour

A fill is a block `{ r, g, b }` of gamma-encoded sRGB, each channel a number from 0 to 1. There is one colour space, and no hex or other notation. VISN knows no colour names: a name such as `mint` gets a colour only from a binding in the program or a pinned import, and the core resolves it before VISN sees the reading. A fill that is present but wrong is an error. It is never replaced by another colour, and a channel is never clamped. A fade can be an ordinary ISN function that looks up each channel at the same explicit coordinate and returns a block:

```isn
between(start, finish, fraction) {
    [⇒] : start + (finish - start)·fraction,
}

red(at) {
    [⇒] : between(1, 0, at/2),
}
green(at) {
    [⇒] : 0,
}
blue(at) {
    [⇒] : between(0, 1, at/2),
}
fade(at) {
    [⇒] : { r: red(at), g: green(at), b: blue(at) },
}

fade_view(at) {
    [0ₜ ⇒ 2ₜ] : {
        mark: dot,
        fill: fade(at),
    },
}
```

Read `fade_view(1)` at 1 to get `{ r: 1/2, g: 0, b: 1/2 }`. The function input `at` is explicit: there is no implicit current-coordinate name and no lookup into a colour block. The core resolves `red(at)`, `green(at)` and `blue(at)` separately, then VISN validates the resulting `{ r, g, b }` block.

## Absent keys

A key the view did not write is `absent` in the scene, and the scene never gives it a value. The renderer draws something in its place, labelled "not authored":

* **Position.** A scene uses the dimensions its marks write, listed in `dimensions`. A line's `x2`, `y2` and `z2` count for their axes. A dimension no mark writes is one the view does not use, so a view without `z` is flat. A mark that leaves out a position other marks write is still drawn, at the centre of the view along that dimension, and the scene warns with `position-missing`. When the dimensions change while the user scrubs, the camera does not reframe or rotate by itself.
* **Size.** The renderer uses the theme's size for that kind of mark. The theme is the user's, so that size is not a number in VISN.
* **Fill.** The renderer paints the theme's foreground. A fill with no value here is different: the mark is left unpainted.

## Lanes and Orbit

Lanes and Orbit are the built-in views. Each is ordinary ISN, kept in [views/lanes.isn](views/lanes.isn) and [views/orbit.isn](views/orbit.isn), and read once for each stream of the program. Every other view starts as a copy of one of them. Lanes puts each stream on its own row along the axis:

```isn
// Lanes: each stream on its own row along the axis.
//
// `f` is a stream of the program, passed by name, and `row` is its place among the streams,
// from 0. The first stream is on top and each row is `gap` below the one before, so a negative
// `gap` reverses the order. `gap` is free: bind it in the program or in a copy of this view.
lane(f, row, at) {
    [⇒] : {
        mark: dot,
        x: at,
        y: f() - row·gap,
    },
}
```

Orbit bends the axis into a circle:

```isn
// Orbit: the axis bent into a circle.
//
// `f` is a stream of the program, passed by name. The explicit `at` input is at the angle
// turn·at, in radians, and a stream's value moves its mark out from the circle of radius `r`.
// Every stream is drawn on the same circle. `r` and `turn` are free: bind them in the program or
// in a copy of this view.
orbit(f, at) {
    [⇒] : {
        mark: dot,
        x: (r + f())·cos(turn·at),
        y: (r + f())·sin(turn·at),
    },
}
```

The requests use this program, with one numeric stream and two colour bindings:

```isn
height() {
    [0ₜ ⇒ 5ₜ] : 9,
}

mint: { r: 0.6, g: 1, b: 0.8 }
red: { r: 1, g: 0, b: 0 }
```

`gap`, `r` and `turn` are free names. VISN supplies no number for them: the program binds them, or a copy of the view does. The coordinate is an ordinary numeric input named `at`; a request passes the coordinate explicitly. A request sends the view's text as `view` and names the stream and row inputs in `spread`; VISN passes each stream in by name, through a stream of its own, so the view's `f` and `row` never shadow or capture a name of the program. The scenes below are trimmed to the fields that matter here: `cargo test` checks every field they show, and [docs/scene.md X](docs/scene.md#x-streams) shows the first in full. Lanes over a numeric stream and two colour bindings, at 1:

```json
{
  "source": "height() {\n    [0ₜ ⇒ 5ₜ] : 9,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n",
  "view": "// Lanes: each stream on its own row along the axis.\n//\n// `f` is a stream of the program, passed by name, and `row` is its place among the streams,\n// from 0. The first stream is on top and each row is `gap` below the one before, so a negative\n// `gap` reverses the order. `gap` is free: bind it in the program or in a copy of this view.\nlane(f, row, at) {\n    [⇒] : {\n        mark: dot,\n        x: at,\n        y: f() - row·gap,\n    },\n}\n",
  "query": "lane(f, row, 1)",
  "at": "1",
  "spread": {
    "stream": "f",
    "index": "row"
  }
}
```

```json
{
  "diagnostics": [
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`mint` reads a block at 1, and `lane` places numbers",
      "notes": [
        "note: `f()` is a block, and arithmetic needs a number"
      ]
    },
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`red` reads a block at 1, and `lane` places numbers",
      "notes": [
        "note: `f()` is a block, and arithmetic needs a number"
      ]
    }
  ],
  "dimensions": [
    "x",
    "y"
  ],
  "streams": [
    {
      "name": "height",
      "index": 0,
      "reason": null,
      "endpoints": [
        {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        {
          "key": "5",
          "display": "5",
          "exact": true,
          "float": 5.0
        }
      ]
    },
    {
      "name": "mint",
      "index": 1,
      "reason": "not-a-number",
      "endpoints": []
    },
    {
      "name": "red",
      "index": 2,
      "reason": "not-a-number",
      "endpoints": []
    },
    {
      "name": "lane",
      "index": null,
      "reason": "view",
      "endpoints": null
    }
  ],
  "marks": [
    {
      "member": {
        "stream": "height",
        "index": 0
      },
      "mark": "dot",
      "drawn": true,
      "x": {
        "kind": "number",
        "value": {
          "key": "1",
          "display": "1",
          "exact": true,
          "float": 1.0
        }
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "9",
          "display": "9",
          "exact": true,
          "float": 9.0
        }
      }
    }
  ]
}
```

`height` is drawn on row 0 at (1, 9); row 0 needs no `gap`, because `0·gap` reads as 0. `mint` and `red` count and keep their rows, but read as blocks, which Lanes cannot place, so each has a `stream-not-a-number` warning and is not drawn. `lane` is the view. `endpoints` lists where each stream's scopes end, where a trace of it drawn by the workbench breaks.

Orbit over the same program, with `r` bound to 10 and `turn` to 2π/5 in a copy of the view:

```json
{
  "source": "height() {\n    [0ₜ ⇒ 5ₜ] : 9,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n",
  "view": "// Orbit: the axis bent into a circle.\n//\n// `f` is a stream of the program, passed by name. The explicit `at` input is at the angle\n// turn·at, in radians, and a stream's value moves its mark out from the circle of radius `r`.\n// Every stream is drawn on the same circle. `r` and `turn` are free: bind them in the program or\n// in a copy of this view.\norbit(f, at) {\n    [⇒] : {\n        mark: dot,\n        x: (r + f())·cos(turn·at),\n        y: (r + f())·sin(turn·at),\n    },\n}\n\nr: 10\nturn: 1.2566370614359172\n",
  "query": "orbit(f, 1)",
  "at": "1",
  "spread": {
    "stream": "f"
  }
}
```

```json
{
  "diagnostics": [
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`mint` reads a block at 1, and `orbit` places numbers",
      "notes": [
        "note: `f()` is a block, and arithmetic needs a number"
      ]
    },
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`red` reads a block at 1, and `orbit` places numbers",
      "notes": [
        "note: `f()` is a block, and arithmetic needs a number"
      ]
    }
  ],
  "dimensions": [
    "x",
    "y"
  ],
  "streams": [
    {
      "name": "height",
      "index": 0,
      "reason": null,
      "endpoints": [
        {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        {
          "key": "5",
          "display": "5",
          "exact": true,
          "float": 5.0
        }
      ]
    },
    {
      "name": "mint",
      "index": 1,
      "reason": "not-a-number",
      "endpoints": []
    },
    {
      "name": "red",
      "index": 2,
      "reason": "not-a-number",
      "endpoints": []
    },
    {
      "name": "orbit",
      "index": null,
      "reason": "view",
      "endpoints": null
    },
    {
      "name": "r",
      "index": null,
      "reason": "view",
      "endpoints": null
    },
    {
      "name": "turn",
      "index": null,
      "reason": "view",
      "endpoints": null
    }
  ],
  "marks": [
    {
      "member": {
        "stream": "height",
        "index": 0
      },
      "mark": "dot",
      "drawn": true,
      "x": {
        "kind": "number",
        "value": {
          "key": "~5.871322893124002",
          "display": "≈5.871323e0",
          "exact": false,
          "float": 5.871322893124002
        }
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "~18.070073809607916",
          "display": "≈1.807007e1",
          "exact": false,
          "float": 18.070073809607916
        }
      }
    }
  ]
}
```

`height` reads 9 at 1, so its dot is 10 + 9 from the centre, at the angle 2π/5. Its position is approximate, because `sin` and `cos` are. `r` and `turn` are listed as part of the view, because the copy defines them; bound by the program instead, they would be `view-input`. Both views write `x` and `y` and no `z`, so their scenes are flat.

## Related field sketches

[docs/pictures.md](docs/pictures.md) has piano-roll and Gantt-chart requests. They use line marks and families already supported by VISN, but their views are standalone and do not compose Lanes. They are related field sketches, not evidence of satisfying the six-pictures-from-Lanes roadmap item.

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
| `spread-name`, `spread-list`, `spread-approximate` | A family or a spread over streams that cannot be spread |
| `unknown-stream` | A name in the request's `streams` that is not a stream of the program |
| `no-streams` | A view spread over streams that has no stream to draw |
| `position-missing` | A warning: a mark leaves out a position the scene uses |
| `stream-not-a-number` | A warning: a stream reads as a block, which the view cannot place |

## Building and testing

VISN is written in Rust (edition 2024) and depends on the ISN core at a pinned commit.

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --quiet -- scene < request.json
```

On pushes and pull requests, GitHub Actions checks formatting, runs the tests and runs Clippy with warnings denied on Ubuntu using stable Rust. Tests and Clippy use `Cargo.lock`, including the pinned ISN core revision.

`cargo test` sends every request in this file and in [docs/scene.md](docs/scene.md) again, and fails if a single field of a scene differs. It also checks that every program and view shown here is the one its request sends.

The fade program in [Colour](#colour), read at its midpoint:

```json
{
  "source": "between(start, finish, fraction) {\n    [⇒] : start + (finish - start)·fraction,\n}\n\nred(at) {\n    [⇒] : between(1, 0, at/2),\n}\ngreen(at) {\n    [⇒] : 0,\n}\nblue(at) {\n    [⇒] : between(0, 1, at/2),\n}\nfade(at) {\n    [⇒] : { r: red(at), g: green(at), b: blue(at) },\n}\n\nfade_view(at) {\n    [0ₜ ⇒ 2ₜ] : {\n        mark: dot,\n        fill: fade(at),\n    },\n}\n",
  "query": "fade_view(1)",
  "at": "1"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {
    "key": "1",
    "display": "1",
    "exact": true,
    "float": 1.0
  },
  "dimensions": [],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": true,
      "from": {
        "in": "source",
        "start": 323,
        "end": 332,
        "line": 20,
        "col": 9,
        "end_line": 20,
        "end_col": 18
      },
      "x": {
        "kind": "absent"
      },
      "y": {
        "kind": "absent"
      },
      "z": {
        "kind": "absent"
      },
      "x2": {
        "kind": "absent"
      },
      "y2": {
        "kind": "absent"
      },
      "z2": {
        "kind": "absent"
      },
      "size": {
        "kind": "absent"
      },
      "fill": {
        "kind": "rgb",
        "r": {
          "key": "1/2",
          "display": "0.5",
          "exact": true,
          "float": 0.5
        },
        "g": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        "b": {
          "key": "1/2",
          "display": "0.5",
          "exact": true,
          "float": 0.5
        },
        "from": {
          "in": "source",
          "start": 342,
          "end": 356,
          "line": 21,
          "col": 9,
          "end_line": 21,
          "end_col": 23
        }
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

## The scene format

[docs/scene.md](docs/scene.md) is the full contract: requests, scenes, marks, keys, absent keys, colour, smooth change, families, streams, every diagnostic code, exit codes and versions, and the same values from Rust.
