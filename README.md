**Author:** Oladapo Oyelaja  
**Date:** 26 December 2026

# VISN

VISN writes views in [ISN](https://github.com/umayl/isn)'s own syntax. A view is an ordinary ISN stream whose readings the vocabulary interprets as visual. The ISN core reads the program and the view; VISN validates the reading against ten keys, three marks and one colour rule. Views are drawn without knowing ISN, so the same program describes behaviour as text, reads as numbers, and renders as graphics. This repository holds the `visn` crate, which reads a view at a coordinate and turns the reading into a scene; the `visn scene` command, which does the same with JSON on standard input and output; the scene format, plain JSON that a renderer draws without knowing ISN; and the built-in views Lanes and Orbit. The rest of [ROADMAP III](https://github.com/umayl/isn/blob/main/ROADMAP.md#iii-visn) is not built: edits on the drawing flowing back to the text, views built from coordinate transforms with known inverses, and the six pictures from other fields.

## Why VISN

A stream is a function of time—or any progression. A reading at a coordinate is a value or nothing. Add position and colour, and that value becomes visible. No rendering engine needs to know the stream, the reading or the axis: it asks VISN for a scene and draws what it finds. Everything visible comes from one reading, so the trail from text to image is traceable. The same program can be run as a simulation, checked for errors, stepped backward and forward in time, and drawn in multiple views—each the same stream read at the same instant, described by placement and order alone.

## A first view

The ball from [ISN's README, XI.B](https://github.com/umayl/isn#xib-visn), with `height` bound to a falling motion and `mint` and `red` bound to colours. Lanes draws each stream as a row:

```isn
height() {
    [0ₜ ⇒ 5ₜ] : 10 - t,
}

mint: { r: 0.6, g: 1, b: 0.8 }
red: { r: 1, g: 0, b: 0 }

lane(f, row) {
    [⇒] : {
        mark: dot,
        x: t,
        y: f(t) - row·gap,
    },
}
```

The stream `lane` reads every stream of the program once for each row, binding `f` by name and `row` as its index. `gap` is free: the program binds it, or the view does in a copy. At `gap = 2`, the scene shows:

| at | mark | x | y | fill |
| --- | --- | --- | --- | --- |
| 1 | dot | 1 | `height(1) - 0` = 9 | (not written by lane; filled from theme) |
| 2 | dot | 2 | `height(2) - 0` = 8 | (not written by lane; filled from theme) |

The scene is JSON: marks, their positions and colours as read, and the line that supplied each value. A Web Worker, a native library or a renderer calls `visn scene` with a view, a coordinate and the program, and reads back the marks.

Orbit bends the axis into a circle. Each stream plots at angle `turn·t`, offset from radius `r` by its value:

```isn
orbit(f) {
    [⇒] : {
        mark: dot,
        x: (r + f(t))·cos(turn·t),
        y: (r + f(t))·sin(turn·t),
    },
}
```

At the same coordinate, with `r = 10` and `turn = 2π/5`, the ball is at angle 0.4π radians, distance 10 + 9 from the origin.

## Keys and marks

A view is a stream that returns blocks with these keys:

| Key | Holds | Used by |
| --- | --- | --- |
| `mark` | `dot`, `line` or `text` | selects which mark to draw; every block must write this or inherit it from an earlier entry |
| `x`, `y`, `z` | a position in the program's units | dot, line, text; positions not written are drawn from the theme at the view's centre along that dimension |
| `x2`, `y2`, `z2` | the other end of a line | line only; a line from (x, y, z) to (x2, y2, z2) |
| `size` | a diameter or stroke width, in the program's units | dot, line, text; not written, drawn at the theme's size for the mark |
| `fill` | a colour `{ r, g, b }`, each channel 0 to 1 in sRGB | dot, line, text; not written, filled from the theme's foreground |
| `text` | what to show | text only; must be a name or string |

Each mark draws from its keys:

| Mark | Draws | Requires |
| --- | --- | --- |
| `dot` | a point | x, y (or x, y, z if z is written by some mark); the mark; for drawing: also size and fill, from theme if absent |
| `line` | a line segment | x, y, x2, y2 (or with z if any mark writes it); the mark; for drawing: also size and fill, from theme if absent |
| `text` | text at a position | x, y (or x, y, z if z is written by some mark); text (must be written); the mark; for drawing: also size and fill, from theme if absent |

A path inside a value animates a key, so `size: 0.6 ⇒ 1.0` over `[aₜ ⇒ bₜ]` changes size linearly from 0.6 to 1.0 as *t* goes from *a* to *b*. A family, such as `star(k)` read over a list, spreads the view across the list; each mark says which member it belongs to. A view that writes `x` and `y` but not `z` is flat; the renderer ignores z.

## Colour

A fill is a block `{ r, g, b }` of gamma-encoded sRGB. There is one colour space and no colour names: `mint` or `red` get a colour only from bindings in the program or a pinned import. A binding such as `red: { r: 1, g: 0, b: 0 }` resolves before VISN sees the reading. A channel that is not a number, is infinite, or is outside [0, 1] is an error. A fade goes one channel at a time: `fill: { r: 1 ⇒ 0, g: 0, b: 0 ⇒ 1 }` animates red from 1 to 0 and blue from 0 to 1 over the entry's scope, while green stays 0. A path between two whole colours is arithmetic on blocks, which the ISN core refuses.

## Absent keys

A key the view does not write is `absent` in the scene. The renderer decides what to draw:

**Position.** A view that never writes `z` is flat; a view that never writes `x` places all marks along the y axis. A mark that leaves out a position other marks write is drawn at the centre along that dimension. The scene lists which dimensions are used; the renderer does not invent positions or reframe the camera when dimensions change.

**Size.** The theme provides a size for each mark. A theme owns font sizes and dot diameters, so the program does not.

**Fill.** The renderer uses the theme's foreground colour. A fill with no value here is different: the mark is left unpainted, letting the background show through.

## Diagnostics

VISN's diagnostic codes mirror the core's severity and structure. Each reports which block entry, key or channel is to blame, with the source text span. An unknown key gets a suggestion one edit away from VISN's vocabulary.

| Code | When |
| --- | --- |
| `unknown-key` | A key that is not one of the ten |
| `unknown-mark` | A `mark` that is not `dot`, `line` or `text` |
| `mark-rebound` | A `mark` whose name the program binds to something that is not a mark |
| `missing-mark` | A block with no `mark` and no earlier entry that wrote one |
| `not-a-block` | A view that reads as a number or a name |
| `not-a-number`, `not-finite`, `not-text` | A key that cannot hold its value |
| `unbound`, `unfinished`, `read` | A view or key that depends on free names, runs out of budget, or meets an error in the core |
| `fill-unbound`, `fill-not-a-block`, `fill-missing-channel`, `fill-extra-key`, `fill-channel-not-a-number`, `fill-channel-not-finite`, `fill-channel-out-of-range` | A fill that is present but wrong |
| `spread-name`, `spread-list`, `spread-approximate` | A family or a spread over streams that cannot be spread |
| `unknown-stream` | A name in the request's `streams` that is not a stream of the program |
| `no-streams` | A view spread over streams with no stream to draw |
| `position-missing` | A warning: a mark leaves out a position the scene uses |
| `stream-not-a-number` | A warning: a stream reads as a block, which the view cannot place |

## How it relates to ISN and the workbench

[ISN](https://github.com/umayl/isn) is the notation and reader. Every claim in a VISN file is read by the ISN core, so errors, units, free names and runs of budget come from ISN. The vocabulary and the scene format are VISN's alone.

The [workbench](https://github.com/umayl/isn-workbench) is where VISN scenes are drawn and scrubbed. It holds the viewport, the canvas and each view option; it asks VISN for a scene at every coordinate the user visits. Views authored in the workbench are stored in the same program as the model, so they evolve together.

A host that embeds ISN, such as a simulator or a protocol checker, can use `visn scene` to show behaviour without a UI. It calls the same boundary that the workbench does.

## Building and testing

VISN is written in Rust (edition 2024) and depends on the ISN core at a pinned commit.

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --quiet -- scene < request.json
```

`cargo test` sends every request in this file and in [docs/scene.md](docs/scene.md) again, and fails if a single field of a scene differs. It also checks that every program and view shown here is the one its request sends.

## The scene format

[docs/scene.md](docs/scene.md) is the full contract: requests, scenes, marks, keys, absent keys, colour, paths, families, streams, every diagnostic code, exit codes and versions, and the same values from Rust.

## What is built and planned

**Built:** the vocabulary of the ten keys, three marks and one colour rule; the scene format; the `visn scene` command on standard input and output; the built-in views Lanes and Orbit, each ordinary ISN code; diagnostic codes for every error and warning; full testing on every example in this document and in docs/scene.md.

**Planned:** edits on the drawing that flow back to the text; views built from coordinate transforms with known inverses; the six pictures from other fields (topologies, orbifolds, differential geometry, control theory, signal processing, and category theory); warnings where a mark leaves out a position other marks write; messages for every code in the diagnostic table.

## Conclusion

A view is an ISN stream whose readings the VISN vocabulary interprets as visual. Because views are ordinary ISN, they can be edited, stepped, reasoned over and drawn in multiple ways without changing the core. Everything visible comes from a reading and a line of source, so a renderer draws what a programmer can explain.

## Acknowledgements

The vocabulary of keys, marks and colour, and the scene format, were designed to be minimal and complete: enough to describe drawn marks on a plane with time as the axis, and no more. The first views, Lanes and Orbit, follow the visual conventions of signal processing and dynamical systems. The idea that position and colour become visible from readings in ISN came from sketches by Bret Victor; the actual form is new and unvalidated.

## Contents

* [A first view](#a-first-view)
* [Keys and marks](#keys-and-marks)
* [Colour](#colour)
* [Absent keys](#absent-keys)
* [Lanes and Orbit](#lanes-and-orbit)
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

## Lanes and Orbit

Lanes and Orbit are the built-in views. Each is ordinary ISN, kept in [views/lanes.isn](views/lanes.isn) and [views/orbit.isn](views/orbit.isn), and read once for each stream of the program. Every other view starts as a copy of one of them. Lanes puts each stream on its own row along the axis:

```isn
// Lanes: each stream on its own row along the axis.
//
// `f` is a stream of the program, passed by name, and `row` is its place among the streams,
// from 0. The first stream is on top and each row is `gap` below the one before, so a negative
// `gap` reverses the order. `gap` is free: bind it in the program or in a copy of this view.
lane(f, row) {
    [⇒] : {
        mark: dot,
        x: t,
        y: f(t) - row·gap,
    },
}
```

Orbit bends the axis into a circle:

```isn
// Orbit: the axis bent into a circle.
//
// `f` is a stream of the program, passed by name. The coordinate t is at the angle turn·t, in
// radians, and a stream's value moves its mark out from the circle of radius `r`. Every stream is
// drawn on the same circle. `r` and `turn` are free: bind them in the program or in a copy of
// this view.
orbit(f) {
    [⇒] : {
        mark: dot,
        x: (r + f(t))·cos(turn·t),
        y: (r + f(t))·sin(turn·t),
    },
}
```

`gap`, `r` and `turn` are free names. VISN supplies no number for them: the program binds them, or a copy of the view does. A request sends the view's text as `view` and names the view's inputs in `spread`; VISN passes each stream in by name, through a stream of its own, so the view's `f` and `row` never shadow or capture a name of the program. The scenes below are trimmed to the fields that matter here: `cargo test` checks every field they show, and [docs/scene.md X](docs/scene.md#x-streams) shows the first in full. Lanes over the first view's program, at 1:

```json
{
  "source": "height() {\n    [0ₜ ⇒ 5ₜ] : 10 - t,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n\nball_view(xₜ) {\n    [⇒] : {\n        mark: dot,\n        y: height(t),\n        fill: mint,\n    },\n    [xₜ + 2ₜ] : {\n        fill: red,\n    },\n}\n",
  "view": "// Lanes: each stream on its own row along the axis.\n//\n// `f` is a stream of the program, passed by name, and `row` is its place among the streams,\n// from 0. The first stream is on top and each row is `gap` below the one before, so a negative\n// `gap` reverses the order. `gap` is free: bind it in the program or in a copy of this view.\nlane(f, row) {\n    [⇒] : {\n        mark: dot,\n        x: t,\n        y: f(t) - row·gap,\n    },\n}\n",
  "query": "lane(f, row)",
  "at": "1",
  "spread": {"stream": "f", "index": "row"}
}
```

```json
{
  "diagnostics": [
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`mint` reads a block at 1, and `lane` places numbers",
      "notes": ["note: `f(t)` is a block, and arithmetic needs a number"]
    },
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`red` reads a block at 1, and `lane` places numbers",
      "notes": ["note: `f(t)` is a block, and arithmetic needs a number"]
    }
  ],
  "dimensions": ["x", "y"],
  "streams": [
    {
      "name": "height",
      "index": 0,
      "reason": null,
      "endpoints": [
        {"key": "0", "display": "0", "exact": true, "float": 0.0},
        {"key": "5", "display": "5", "exact": true, "float": 5.0}
      ]
    },
    {"name": "mint", "index": 1, "reason": "not-a-number", "endpoints": []},
    {"name": "red", "index": 2, "reason": "not-a-number", "endpoints": []},
    {
      "name": "ball_view",
      "index": null,
      "reason": "anchored",
      "endpoints": null
    },
    {"name": "lane", "index": null, "reason": "view", "endpoints": null}
  ],
  "marks": [
    {
      "member": {"stream": "height", "index": 0},
      "mark": "dot",
      "drawn": true,
      "x": {
        "kind": "number",
        "value": {"key": "1", "display": "1", "exact": true, "float": 1.0}
      },
      "y": {
        "kind": "number",
        "value": {"key": "9", "display": "9", "exact": true, "float": 9.0}
      }
    }
  ]
}
```

`height` is drawn on row 0 at (1, 9); row 0 needs no `gap`, because `0·gap` reads as 0. `mint` and `red` count and keep their rows, but read as blocks, which Lanes cannot place, so each has a `stream-not-a-number` warning and is not drawn. `ball_view` takes an anchor, and `lane` is the view. `endpoints` lists where each stream's scopes end, where a trace of it drawn by the workbench breaks.

Orbit over the same program, with `r` bound to 10 and `turn` to 2π/5 in a copy of the view:

```json
{
  "source": "height() {\n    [0ₜ ⇒ 5ₜ] : 10 - t,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n\nball_view(xₜ) {\n    [⇒] : {\n        mark: dot,\n        y: height(t),\n        fill: mint,\n    },\n    [xₜ + 2ₜ] : {\n        fill: red,\n    },\n}\n",
  "view": "// Orbit: the axis bent into a circle.\n//\n// `f` is a stream of the program, passed by name. The coordinate t is at the angle turn·t, in\n// radians, and a stream's value moves its mark out from the circle of radius `r`. Every stream is\n// drawn on the same circle. `r` and `turn` are free: bind them in the program or in a copy of\n// this view.\norbit(f) {\n    [⇒] : {\n        mark: dot,\n        x: (r + f(t))·cos(turn·t),\n        y: (r + f(t))·sin(turn·t),\n    },\n}\n\nr: 10\nturn: 1.2566370614359172\n",
  "query": "orbit(f)",
  "at": "1",
  "spread": {"stream": "f"}
}
```

```json
{
  "diagnostics": [
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`mint` reads a block at 1, and `orbit` places numbers",
      "notes": ["note: `f(t)` is a block, and arithmetic needs a number"]
    },
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`red` reads a block at 1, and `orbit` places numbers",
      "notes": ["note: `f(t)` is a block, and arithmetic needs a number"]
    }
  ],
  "dimensions": ["x", "y"],
  "streams": [
    {
      "name": "height",
      "index": 0,
      "reason": null,
      "endpoints": [
        {"key": "0", "display": "0", "exact": true, "float": 0.0},
        {"key": "5", "display": "5", "exact": true, "float": 5.0}
      ]
    },
    {"name": "mint", "index": 1, "reason": "not-a-number", "endpoints": []},
    {"name": "red", "index": 2, "reason": "not-a-number", "endpoints": []},
    {
      "name": "ball_view",
      "index": null,
      "reason": "anchored",
      "endpoints": null
    },
    {"name": "orbit", "index": null, "reason": "view", "endpoints": null},
    {"name": "r", "index": null, "reason": "view", "endpoints": null},
    {"name": "turn", "index": null, "reason": "view", "endpoints": null}
  ],
  "marks": [
    {
      "member": {"stream": "height", "index": 0},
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

`cargo test` sends every request in this file and in [docs/scene.md](docs/scene.md) again, and fails if a single field of a scene differs. It also checks that every program and view shown here is the one its request sends.

## The scene format

[docs/scene.md](docs/scene.md) is the full contract: requests, scenes, marks, keys, absent keys, colour, paths, families, streams, every diagnostic code, exit codes and versions, and the same values from Rust.

## What is built and planned

**Built:** the vocabulary of the ten keys, three marks and one colour rule; the scene format; the `visn scene` command on standard input and output; the built-in views Lanes and Orbit, each ordinary ISN code; diagnostic codes for every error and warning; full testing on every example in this document and in docs/scene.md.

**Planned:** edits on the drawing that flow back to the text; views built from coordinate transforms with known inverses; the six pictures from other fields (topologies, orbifolds, differential geometry, control theory, signal processing, and category theory); warnings where a mark leaves out a position other marks write; messages for every code in the diagnostic table.
