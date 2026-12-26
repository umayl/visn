# VISN scenes

`visn scene` reads one request on standard input and writes one scene on standard output. A request names a view, which is an ordinary ISN stream whose block keys are visual ([README XI.B](https://github.com/umayl/isn#xib-visn)), and a coordinate to read it at. The scene is what the view reads as there: marks with numbers, colours and text, each linked back to the entry that wrote it. A renderer draws a scene without knowing ISN, and Rust hosts get the same values without JSON through the `visn` crate ([XIII](#xiii-from-rust)).

Every request below is real, and the scene under it is what VISN returns. [tests/scene.rs](../tests/scene.rs) sends each request again and fails if a single field differs, and the Rust example in [XIII](#xiii-from-rust) runs as a doctest, so this file cannot drift from the implementation.

## Contents

* [I. A first scene](#i-a-first-scene)
* [II. Requests](#ii-requests)
* [III. Scenes](#iii-scenes)
* [IV. Marks](#iv-marks)
* [V. Keys](#v-keys)
* [VI. Absent keys](#vi-absent-keys)
* [VII. Colour](#vii-colour)
* [VIII. Smooth change](#viii-smooth-change)
* [IX. Families](#ix-families)
* [X. Streams](#x-streams)
* [XI. Diagnostics](#xi-diagnostics)
* [XII. Exit codes and versions](#xii-exit-codes-and-versions)
* [XIII. From Rust](#xiii-from-rust)

## I. A first scene

```sh
visn scene < request.json
```

README XI.B's view, with `height`, `mint` and `red` bound, read at the instant of impact:

```json
{
  "source": "height(at) {\n    [0ₜ ⇒ 5ₜ] : 10 - at,\n}\n\nmint: { r: 0.6, g: 1, b: 0.8 }\nred: { r: 1, g: 0, b: 0 }\n\nball_view(xₜ, at) {\n    [⇒] : {\n        mark: dot,\n        y: height(at),\n        fill: mint,\n    },\n    [xₜ + 2ₜ] : {\n        fill: red,\n    },\n}\n",
  "query": "ball_view(0ₜ, 2)",
  "at": "2"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {
    "key": "2",
    "display": "2",
    "exact": true,
    "float": 2.0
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
          "key": "8",
          "display": "8",
          "exact": true,
          "float": 8.0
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
          "key": "1",
          "display": "1",
          "exact": true,
          "float": 1.0
        },
        "g": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        "b": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        "from": {
          "in": "source",
          "start": 240,
          "end": 249,
          "line": 15,
          "col": 9,
          "end_line": 15,
          "end_col": 18
        }
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

One dot, at `y` = 8, filled red. Each key says which entry won it: `y` comes from line 11 and `fill` from line 15, the point that overrides `fill` and nothing else. The keys the view never wrote are `absent`. The view writes no position but `y`, so the scene uses one dimension, y ([VI](#vi-absent-keys)).

## II. Requests

| Field | Type | Meaning |
| --- | --- | --- |
| `source` | string | The program. Required, even if empty. |
| `view` | string | The view's own text, read after the program, such as a built-in view ([X](#x-streams)). Without it, the view is a stream of the program. |
| `query` | string | The view, such as `ball_view(0_t, 2)` or `star(k, 2)`. Required. |
| `at` | string | The coordinate to read at. As in `isn json`, it is itself a value, such as `3`, `3/2` or `period * 2`, and must read as a number. Required. |
| `budget` | integer | The most steps the coordinate and each read may take. A read that needs more is reported as `unfinished`. Without it, reads are unlimited. |
| `spread` | object | Read the view more than once: for each point of a list, as a family ([IX](#ix-families)), with `{"name": "k", "over": "sx"}`; or for each stream of the program ([X](#x-streams)), with `{"stream": "f", "index": "row"}` and an optional `streams`. |

Text is UTF-8, in either spelling: `0_t => 5_t` and `0ₜ ⇒ 5ₜ` are the same program. Spans count as `isn json` counts them: byte offsets, 1-based lines, and columns in UTF-16 code units. The command line ignores a leading byte-order mark. A field VISN does not know is refused rather than skipped ([XII](#xii-exit-codes-and-versions)).

The read coordinate and a view's inputs are independent. Pass the coordinate explicitly when the view needs it; bare `t` is an ordinary name, not the current coordinate.

## III. Scenes

| Field | Type | Meaning |
| --- | --- | --- |
| `visn_scene` | integer | The version of this shape ([XII](#xii-exit-codes-and-versions)). |
| `diagnostics` | array | The program's diagnostics, then the query's and the coordinate's, then VISN's ([XI](#xi-diagnostics)). Each has the shape of `isn json`'s. |
| `at` | object or `null` | The coordinate, as a number: `key`, `display`, `exact` and `float`, as in `isn json`. `null` when the query or the coordinate could not be read. |
| `dimensions` | array | The dimensions the view uses, of `"x"`, `"y"` and `"z"`, in that order: those some mark writes a position along ([VI](#vi-absent-keys)). Empty when no mark writes a position. |
| `streams` | array | With a spread over streams, every stream of the program: whether it counts, and why it draws nothing ([X](#x-streams)). Empty otherwise. |
| `marks` | array | One mark when the view reads as a block, one for each member of a family ([IX](#ix-families)) or each stream that counts ([X](#x-streams)), and none where the view has no value ([IV](#iv-marks)). |

A view is read by the same rules as any stream. Where no scope covers the coordinate, the view has no value, and a span no scope covers draws nothing. That is not an error:

```json
{"source": "blink() {\n    [0_t => 2_t] : { mark: dot },\n}\n", "query": "blink", "at": "5"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {"key": "5", "display": "5", "exact": true, "float": 5.0},
  "dimensions": [],
  "streams": [],
  "marks": []
}
```

When the query or the coordinate cannot be read, nothing is read at all:

```json
{"source": "", "query": "ball_view(", "at": "2"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "syntax",
      "message": "expected `)`, found the end of the file",
      "labels": [
        {
          "span": {"in": "query", "start": 10, "end": 10, "line": 1, "col": 11, "end_line": 1, "end_col": 11},
          "text": "expected `)` to close the call",
          "primary": true
        }
      ],
      "notes": []
    }
  ],
  "at": null,
  "dimensions": [],
  "streams": [],
  "marks": []
}
```

## IV. Marks

| Field | Type | Meaning |
| --- | --- | --- |
| `member` | object or `null` | What the mark was read for: a member of a family, `{"name": "k", "value": …}` ([IX](#ix-families)), or a stream and its place, `{"stream": "height", "index": 0}` ([X](#x-streams)). `null` otherwise. |
| `mark` | string or `null` | `dot`, `line` or `text`. `null` when the block names no mark, or one VISN does not have. |
| `drawn` | boolean | Whether to draw it: the block names a mark, and every key that mark uses is usable ([V](#v-keys)). |
| `from` | object or `null` | The entry that wrote `mark`, or the entry of the whole block when none did. |
| `x`, `y`, `z` | key | Where the mark is. |
| `x2`, `y2`, `z2` | key | The other end of a line. |
| `size` | key | How big the mark is: a dot's diameter, a line's stroke width, a text's em height. |
| `fill` | key | Its colour ([VII](#vii-colour)). |
| `text` | key | What a text mark shows. |

Every mark lists all nine keys, so a renderer never looks a key up. A mark uses only some of them:

| Mark | Draws | Uses |
| --- | --- | --- |
| `dot` | a point | `x`, `y`, `z`, `size`, `fill` |
| `line` | the segment from (`x`, `y`, `z`) to (`x2`, `y2`, `z2`), as SVG's `<line>` | `x`, `y`, `z`, `x2`, `y2`, `z2`, `size`, `fill` |
| `text` | `text`, at (`x`, `y`, `z`) | `x`, `y`, `z`, `size`, `fill`, `text` |

A key the mark does not use is still read and checked, but it does not stop the mark from being drawn.

Positions and sizes are lengths in the program's own units, so a mark grows and shrinks as the camera zooms. `size` is a dot's diameter, a line's stroke width, and a text's em height: the font's size, not the bounds of the glyphs drawn. The scene never fills in an absent position or size; [VI](#vi-absent-keys) says what the renderer draws instead. This line runs from (0, 0) to (3, 4) and is a tenth of a unit wide:

```json
{"source": "edge() {\n    [=>] : { mark: line, x: 0, y: 0, x2: 3, y2: 4, size: 1/10 },\n}\n", "query": "edge", "at": "0"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": ["x", "y"],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "line",
      "drawn": true,
      "from": {"in": "source", "start": 22, "end": 32, "line": 2, "col": 14, "end_line": 2, "end_col": 24},
      "x": {
        "kind": "number",
        "value": {"key": "0", "display": "0", "exact": true, "float": 0.0},
        "from": {"in": "source", "start": 34, "end": 38, "line": 2, "col": 26, "end_line": 2, "end_col": 30}
      },
      "y": {
        "kind": "number",
        "value": {"key": "0", "display": "0", "exact": true, "float": 0.0},
        "from": {"in": "source", "start": 40, "end": 44, "line": 2, "col": 32, "end_line": 2, "end_col": 36}
      },
      "z": {"kind": "absent"},
      "x2": {
        "kind": "number",
        "value": {"key": "3", "display": "3", "exact": true, "float": 3.0},
        "from": {"in": "source", "start": 46, "end": 51, "line": 2, "col": 38, "end_line": 2, "end_col": 43}
      },
      "y2": {
        "kind": "number",
        "value": {"key": "4", "display": "4", "exact": true, "float": 4.0},
        "from": {"in": "source", "start": 53, "end": 58, "line": 2, "col": 45, "end_line": 2, "end_col": 50}
      },
      "z2": {"kind": "absent"},
      "size": {
        "kind": "number",
        "value": {"key": "1/10", "display": "0.1", "exact": true, "float": 0.1},
        "from": {"in": "source", "start": 60, "end": 70, "line": 2, "col": 52, "end_line": 2, "end_col": 62}
      },
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    }
  ]
}
```

`dot`, `line` and `text` are ordinary names, read like any other, so a program that binds `dot` changes what `mark: dot` reads. When the binding reads as something that is not a mark, or has no value, the scene says so with `mark-rebound`, which points at the name and at the binding's entry that won:

```json
{"source": "dot: 3\n\nv() {\n    [=>] : { mark: dot, x: 1 },\n}\n", "query": "v", "at": "0"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "mark-rebound",
      "message": "`mark: dot` reads the program's `dot`, which is 3, not a mark",
      "labels": [
        {
          "span": {"in": "source", "start": 33, "end": 36, "line": 4, "col": 20, "end_line": 4, "end_col": 23},
          "text": "reads as 3",
          "primary": true
        },
        {
          "span": {"in": "source", "start": 0, "end": 6, "line": 1, "col": 1, "end_line": 1, "end_col": 7},
          "text": "`dot` is bound here",
          "primary": false
        }
      ],
      "notes": ["note: `dot`, `line` and `text` are ordinary names, so a binding of one is read in place of the mark", "help: give the binding of `dot` another name"]
    }
  ],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": [],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": null,
      "drawn": false,
      "from": {"in": "source", "start": 27, "end": 36, "line": 4, "col": 14, "end_line": 4, "end_col": 23},
      "x": {
        "kind": "number",
        "value": {"key": "1", "display": "1", "exact": true, "float": 1.0},
        "from": {"in": "source", "start": 38, "end": 42, "line": 4, "col": 25, "end_line": 4, "end_col": 29}
      },
      "y": {"kind": "absent"},
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    }
  ]
}
```

Where the binding has no value, its reading names no entry, and the second label is on the binding's name. A binding that reads as another mark, as `dot: line` does, is followed like any other name, and draws that mark.

## V. Keys

Every key of a mark is an object whose `kind` says what it holds:

| `kind` | Fields | Meaning |
| --- | --- | --- |
| `absent` | | The view did not write the key. |
| `number` | `value`, `from` | A finite number, with the entry that won it. `value` is `key`, `display`, `exact` and `float`, as in `isn json`. |
| `rgb` | `r`, `g`, `b`, `from` | A colour ([VII](#vii-colour)). Each channel is a number like `value`. |
| `text` | `text`, `from` | What a text mark shows: a number or a name, as the README writes it. |
| `none` | `reading` | The key has no value here. `reading` is the core's reading, as in `isn json`: a `gap`, `undefined` or `unknown`. |
| `invalid` | `from` | The key cannot be drawn, and a diagnostic says why. |

A key is usable when it is `absent`, `number`, `rgb` or `text`. `none` is usable only as a `fill`, where it means unpainted. `invalid` never is. A position with no value leaves the mark undrawn, without an error, as the ball is once `height` stops:

```json
{
  "source": "drop(position) {\n    [=>] : { mark: dot, y: height(position) },\n}\n\nheight(position) {\n    [0_t => 5_t] : 10 - position,\n}\n",
  "query": "drop(7)",
  "at": "7"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {
    "key": "7",
    "display": "7",
    "exact": true,
    "float": 7.0
  },
  "dimensions": [
    "y"
  ],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": false,
      "from": {
        "in": "source",
        "start": 30,
        "end": 39,
        "line": 2,
        "col": 14,
        "end_line": 2,
        "end_col": 23
      },
      "x": {
        "kind": "absent"
      },
      "y": {
        "kind": "none",
        "reading": {
          "kind": "gap",
          "stream": "height",
          "at": "7"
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
        "kind": "absent"
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

## VI. Absent keys

A key the view did not write is `absent`, and the scene never gives it a value. What the renderer draws in its place depends on the key, and it labels what it draws "not authored", so the view's values and the renderer's stay apart.

### Positions

A scene uses the dimensions its marks write a position along, and `dimensions` lists them. A mark writes x when it writes `x` or, for a line, `x2`, and likewise y and z. A key with no value here, or one that cannot be drawn, still counts, because the view wrote it. A block that names no mark VISN has counts for nothing. A dimension no mark writes is one the view does not use: a view that writes no `z` is flat, and the ball of [I](#i-a-first-scene) writes only `y`, so its scene uses y alone.

A mark that leaves out a position along a dimension the scene uses is still drawn. Its key stays `absent`, and the renderer places the mark at the centre of the view along that dimension, labelled "not authored". The scene warns of it with `position-missing`. This line writes `y2` but not `x2`:

```json
{
  "source": "edge() {\n    [=>] : { mark: line, x: 0, y: 0, y2: 4 },\n}\n",
  "query": "edge",
  "at": "0"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "warning",
      "code": "position-missing",
      "message": "this `line` has no `x2`, though the scene places marks along x",
      "labels": [
        {
          "span": {"in": "source", "start": 22, "end": 32, "line": 2, "col": 14, "end_line": 2, "end_col": 24},
          "text": "no `x2`",
          "primary": true
        }
      ],
      "notes": ["note: it is drawn with `x2` at the centre of the view along x, labelled \"not authored\"", "help: write `x2` in this block"]
    }
  ],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": ["x", "y"],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "line",
      "drawn": true,
      "from": {"in": "source", "start": 22, "end": 32, "line": 2, "col": 14, "end_line": 2, "end_col": 24},
      "x": {
        "kind": "number",
        "value": {"key": "0", "display": "0", "exact": true, "float": 0.0},
        "from": {"in": "source", "start": 34, "end": 38, "line": 2, "col": 26, "end_line": 2, "end_col": 30}
      },
      "y": {
        "kind": "number",
        "value": {"key": "0", "display": "0", "exact": true, "float": 0.0},
        "from": {"in": "source", "start": 40, "end": 44, "line": 2, "col": 32, "end_line": 2, "end_col": 36}
      },
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {
        "kind": "number",
        "value": {"key": "4", "display": "4", "exact": true, "float": 4.0},
        "from": {"in": "source", "start": 46, "end": 51, "line": 2, "col": 38, "end_line": 2, "end_col": 43}
      },
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    }
  ]
}
```

The members of a family are one scene, so a member that leaves out `x` is warned of when another member writes it. Here a star writes `x` only at the instant `k`, so at 1 star 1 writes it and star 0 does not:

```json
{
  "source": "sy() {\n    [0_t] : 5,\n    [1_t] : 9,\n}\n\nstar(k) {\n    [=>] : { mark: dot, y: sy(k_t) },\n    [k_t] : { x: 1 },\n}\n",
  "query": "star(k)",
  "at": "1",
  "spread": {"name": "k", "over": "sy"}
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "warning",
      "code": "position-missing",
      "message": "this `dot` has no `x`, though the scene places marks along x",
      "labels": [
        {
          "span": {"in": "source", "start": 63, "end": 72, "line": 7, "col": 14, "end_line": 7, "end_col": 23},
          "text": "no `x`",
          "primary": true
        }
      ],
      "notes": ["note: it is drawn with `x` at the centre of the view along x, labelled \"not authored\"", "help: write `x` in this block"]
    }
  ],
  "at": {"key": "1", "display": "1", "exact": true, "float": 1.0},
  "dimensions": ["x", "y"],
  "streams": [],
  "marks": [
    {
      "member": {
        "name": "k",
        "value": {"key": "0", "display": "0", "exact": true, "float": 0.0}
      },
      "mark": "dot",
      "drawn": true,
      "from": {"in": "source", "start": 63, "end": 72, "line": 7, "col": 14, "end_line": 7, "end_col": 23},
      "x": {"kind": "absent"},
      "y": {
        "kind": "number",
        "value": {"key": "5", "display": "5", "exact": true, "float": 5.0},
        "from": {"in": "source", "start": 74, "end": 84, "line": 7, "col": 25, "end_line": 7, "end_col": 35}
      },
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    },
    {
      "member": {
        "name": "k",
        "value": {"key": "1", "display": "1", "exact": true, "float": 1.0}
      },
      "mark": "dot",
      "drawn": true,
      "from": {"in": "source", "start": 63, "end": 72, "line": 7, "col": 14, "end_line": 7, "end_col": 23},
      "x": {
        "kind": "number",
        "value": {"key": "1", "display": "1", "exact": true, "float": 1.0},
        "from": {"in": "source", "start": 102, "end": 106, "line": 8, "col": 15, "end_line": 8, "end_col": 19}
      },
      "y": {
        "kind": "number",
        "value": {"key": "9", "display": "9", "exact": true, "float": 9.0},
        "from": {"in": "source", "start": 74, "end": 84, "line": 7, "col": 25, "end_line": 7, "end_col": 35}
      },
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    }
  ]
}
```

The warning points at the entry every member shares, and is given once. The marks say which member's `x` is `absent`.

The dimensions a scene uses can change as the coordinate moves. In the family above, at 1/2 neither star writes `x`, so the scene uses y alone, and at 1 it uses x and y again. When the dimensions change while the user scrubs, the renderer's camera never reframes or rotates by itself.

### Sizes

An absent `size` is drawn at the theme's size for that kind of mark, labelled "not authored", as an absent fill is painted in the theme's foreground. The theme is the user's, so that size is the user's setting, not a number in VISN or in the scene. The ball of [I](#i-a-first-scene) has no `size`, so it is drawn at the theme's dot size.

### Fills

An absent `fill` is painted in the theme's foreground ([VII](#vii-colour)).

## VII. Colour

A fill is a block `{ r, g, b }`. Its channels are gamma-encoded sRGB, the values CSS's `rgb()` takes, each a number from 0 to 1. There is one colour space, and no other way to write a colour.

VISN knows no colour names. `mint` is a colour only when the program binds it, as the first scene does, and the core resolves that binding before VISN sees the reading. There is no palette, no theme lookup and no built-in list of names.

There are three cases, and a renderer keeps them apart:

* **A colour.** `rgb`: paint it.
* **No fill.** `absent`: the view did not say, so paint the theme's foreground. The scene does not choose that colour.
* **No value.** `none`: the fill, or one of its channels, has no value here, so leave the mark unpainted.

```json
{"source": "plain() {\n    [=>] : { mark: dot },\n}\n", "query": "plain", "at": "0"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": [],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": true,
      "from": {"in": "source", "start": 23, "end": 32, "line": 2, "col": 14, "end_line": 2, "end_col": 23},
      "x": {"kind": "absent"},
      "y": {"kind": "absent"},
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    }
  ]
}
```

The dot's fill is `absent`, so the renderer paints it in the theme's foreground.

A fill that is present but wrong is an error, never a guess. A wrong fill is not replaced by another colour, and a channel outside 0 to 1 is not clamped. The mark is not drawn:

```json
{"source": "v() {\n    [=>] : { mark: dot, fill: { r: 3/2, g: 0, b: 0 } },\n}\n", "query": "v", "at": "0"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "fill-channel-out-of-range",
      "message": "`r` is 1.5, outside 0 to 1",
      "labels": [
        {
          "span": {"in": "source", "start": 38, "end": 44, "line": 2, "col": 33, "end_line": 2, "end_col": 39},
          "text": "out of range",
          "primary": true
        }
      ],
      "notes": ["note: a channel is never clamped"]
    }
  ],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": [],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": false,
      "from": {"in": "source", "start": 19, "end": 28, "line": 2, "col": 14, "end_line": 2, "end_col": 23},
      "x": {"kind": "absent"},
      "y": {"kind": "absent"},
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {
        "kind": "invalid",
        "from": {"in": "source", "start": 30, "end": 58, "line": 2, "col": 25, "end_line": 2, "end_col": 53}
      },
      "text": {"kind": "absent"}
    }
  ]
}
```

An unbound name says how to bind it:

```json
{"source": "v() {\n    [=>] : { mark: dot, fill: mint },\n}\n", "query": "v", "at": "0"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "fill-unbound",
      "message": "`fill` is `mint`, which has no colour until it is bound",
      "labels": [
        {
          "span": {"in": "source", "start": 36, "end": 40, "line": 2, "col": 31, "end_line": 2, "end_col": 35},
          "text": "not bound",
          "primary": true
        }
      ],
      "notes": ["note: VISN knows no colour names: a name gets a colour only from a binding", "help: bind `mint` to a colour, as `mint: { r: …, g: …, b: … }`"]
    }
  ],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": [],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": "dot",
      "drawn": false,
      "from": {"in": "source", "start": 19, "end": 28, "line": 2, "col": 14, "end_line": 2, "end_col": 23},
      "x": {"kind": "absent"},
      "y": {"kind": "absent"},
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {
        "kind": "invalid",
        "from": {"in": "source", "start": 30, "end": 40, "line": 2, "col": 25, "end_line": 2, "end_col": 35}
      },
      "text": {"kind": "absent"}
    }
  ]
}
```

| Code | The fill |
| --- | --- |
| `fill-unbound` | is a name, or an expression in names, that the program does not bind. |
| `fill-not-a-block` | is a number. |
| `fill-missing-channel` | lacks `r`, `g` or `b`. |
| `fill-extra-key` | has a key other than `r`, `g` and `b`, with a suggestion one edit away. |
| `fill-channel-not-a-number` | has a channel that is a name or a block. |
| `fill-channel-not-finite` | has a channel that is ∞ or -∞. |
| `fill-channel-out-of-range` | has a channel below 0 or above 1. |

## VIII. Smooth change

ISN does not interpolate values automatically. Pass a position as an ordinary input and use arithmetic to change a key; a colour fades one channel at a time:

```json
{
  "source": "fade(position) {\n    [0_t => 2_t] : { mark: dot, fill: { r: 1 - position/2, g: 0, b: position/2 } },\n}\n",
  "query": "fade(1)",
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
        "start": 38,
        "end": 47,
        "line": 2,
        "col": 22,
        "end_line": 2,
        "end_col": 31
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
          "start": 49,
          "end": 97,
          "line": 2,
          "col": 33,
          "end_line": 2,
          "end_col": 81
        }
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

Halfway through, red and blue are each 1/2. At 0 the fill is `{ r: 1, g: 0, b: 0 }`, and at 2 it is `{ r: 0, g: 0, b: 1 }`.

Whole colours cannot be added: the core refuses arithmetic on a block. VISN passes that error on with the code `read`:

```json
{
  "source": "red: { r: 1, g: 0, b: 0 }\nblue: { r: 0, g: 0, b: 1 }\nfade() {\n    [0_t => 2_t] : { mark: dot, fill: red + blue },\n}\n",
  "query": "fade",
  "at": "1"
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "read",
      "message": "`red` is a block, and arithmetic needs a number",
      "labels": [
        {
          "span": {
            "in": "source",
            "start": 100,
            "end": 103,
            "line": 4,
            "col": 39,
            "end_line": 4,
            "end_col": 42
          },
          "text": "a block",
          "primary": true
        }
      ],
      "notes": []
    }
  ],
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
      "drawn": false,
      "from": {
        "in": "source",
        "start": 83,
        "end": 92,
        "line": 4,
        "col": 22,
        "end_line": 4,
        "end_col": 31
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
        "kind": "invalid",
        "from": {
          "in": "source",
          "start": 100,
          "end": 103,
          "line": 4,
          "col": 39,
          "end_line": 4,
          "end_col": 42
        }
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

## IX. Families

A family is one stream per value of an input ([README V.F](https://github.com/umayl/isn#vf-lists-and-families)). `spread` reads the view once for each point of a list: `name` takes each point of `over` in turn, and each mark says which member it belongs to.

```json
{
  "source": "sx() {\n    [0_t] : 3,\n    [1_t] : 1,\n}\n\nsy() {\n    [0_t] : 5,\n    [1_t] : 9,\n}\n\nstar(k, position) {\n    [=>] : { mark: dot, x: sx(k_t), y: sy(k_t) + 0.1*position },\n}\n",
  "query": "star(k, 2)",
  "at": "2",
  "spread": {
    "name": "k",
    "over": "sx"
  }
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [],
  "at": {
    "key": "2",
    "display": "2",
    "exact": true,
    "float": 2.0
  },
  "dimensions": [
    "x",
    "y"
  ],
  "streams": [],
  "marks": [
    {
      "member": {
        "name": "k",
        "value": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        }
      },
      "mark": "dot",
      "drawn": true,
      "from": {
        "in": "source",
        "start": 113,
        "end": 122,
        "line": 12,
        "col": 14,
        "end_line": 12,
        "end_col": 23
      },
      "x": {
        "kind": "number",
        "value": {
          "key": "3",
          "display": "3",
          "exact": true,
          "float": 3.0
        },
        "from": {
          "in": "source",
          "start": 124,
          "end": 134,
          "line": 12,
          "col": 25,
          "end_line": 12,
          "end_col": 35
        }
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "26/5",
          "display": "5.2",
          "exact": true,
          "float": 5.2
        },
        "from": {
          "in": "source",
          "start": 136,
          "end": 161,
          "line": 12,
          "col": 37,
          "end_line": 12,
          "end_col": 62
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
        "kind": "absent"
      },
      "text": {
        "kind": "absent"
      }
    },
    {
      "member": {
        "name": "k",
        "value": {
          "key": "1",
          "display": "1",
          "exact": true,
          "float": 1.0
        }
      },
      "mark": "dot",
      "drawn": true,
      "from": {
        "in": "source",
        "start": 113,
        "end": 122,
        "line": 12,
        "col": 14,
        "end_line": 12,
        "end_col": 23
      },
      "x": {
        "kind": "number",
        "value": {
          "key": "1",
          "display": "1",
          "exact": true,
          "float": 1.0
        },
        "from": {
          "in": "source",
          "start": 124,
          "end": 134,
          "line": 12,
          "col": 25,
          "end_line": 12,
          "end_col": 35
        }
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "46/5",
          "display": "9.2",
          "exact": true,
          "float": 9.2
        },
        "from": {
          "in": "source",
          "start": 136,
          "end": 161,
          "line": 12,
          "col": 37,
          "end_line": 12,
          "end_col": 62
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
        "kind": "absent"
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

The points come from the core, not from VISN: `sx(k_t)`, read with `k` free, is one case for each range of `k`, and the cases that are single points with a value are the list's points. `name` must be free in the program, and `over` must be a stream without inputs that is a list of exact points there. Otherwise the scene has a `spread-name`, `spread-list` or `spread-approximate` diagnostic and no marks for the members it could not find.

## X. Streams

A view can be read once for each stream of the program, as the built-in views Lanes and Orbit are ([README XI.B](https://github.com/umayl/isn#xib-visn)). Each is ordinary ISN: [views/lanes.isn](../views/lanes.isn) and [views/orbit.isn](../views/orbit.isn), which the `visn` crate holds as `visn::views::LANES` and `visn::views::ORBIT`. Every other view starts as a copy of one of them. A request sends the view's text as `view`, the query calls the view, and `spread` names the inputs that VISN fills in for each stream. The coordinate is an ordinary input: the query passes it explicitly to Lanes as `at`, as in `lane(f, row, 1)`:

| Field of `spread` | Meaning |
| --- | --- |
| `stream` | The input that takes each stream, by name, as `running(f, aₜ)` takes `f` ([README V.E](https://github.com/umayl/isn#ve-running-totals-and-windows)). Required. |
| `index` | The input that takes the stream's place among the streams that count, from 0. |
| `streams` | The streams that count, in this order: the user's selection. Without it, every stream with no inputs counts, in the program's order, apart from the view's own streams and inputs. |

Lanes over a numeric stream and two colour bindings, at 1:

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
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`mint` reads a block at 1, and `lane` places numbers",
      "labels": [
        {
          "span": {
            "in": "source",
            "start": 39,
            "end": 69,
            "line": 5,
            "col": 1,
            "end_line": 5,
            "end_col": 31
          },
          "text": "a block",
          "primary": true
        }
      ],
      "notes": [
        "note: `f()` is a block, and arithmetic needs a number"
      ]
    },
    {
      "severity": "warning",
      "code": "stream-not-a-number",
      "message": "`red` reads a block at 1, and `lane` places numbers",
      "labels": [
        {
          "span": {
            "in": "source",
            "start": 70,
            "end": 95,
            "line": 6,
            "col": 1,
            "end_line": 6,
            "end_col": 26
          },
          "text": "a block",
          "primary": true
        }
      ],
      "notes": [
        "note: `f()` is a block, and arithmetic needs a number"
      ]
    }
  ],
  "at": {
    "key": "1",
    "display": "1",
    "exact": true,
    "float": 1.0
  },
  "dimensions": [
    "x",
    "y"
  ],
  "streams": [
    {
      "name": "height",
      "index": 0,
      "reason": null,
      "from": {
        "in": "source",
        "start": 0,
        "end": 6,
        "line": 1,
        "col": 1,
        "end_line": 1,
        "end_col": 7
      },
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
      "from": {
        "in": "source",
        "start": 39,
        "end": 43,
        "line": 5,
        "col": 1,
        "end_line": 5,
        "end_col": 5
      },
      "endpoints": []
    },
    {
      "name": "red",
      "index": 2,
      "reason": "not-a-number",
      "from": {
        "in": "source",
        "start": 70,
        "end": 73,
        "line": 6,
        "col": 1,
        "end_line": 6,
        "end_col": 4
      },
      "endpoints": []
    },
    {
      "name": "lane",
      "index": null,
      "reason": "view",
      "from": null,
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
      "from": null,
      "x": {
        "kind": "number",
        "value": {
          "key": "1",
          "display": "1",
          "exact": true,
          "float": 1.0
        },
        "from": null
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "9",
          "display": "9",
          "exact": true,
          "float": 9.0
        },
        "from": null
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
        "kind": "absent"
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

`height` is drawn on row 0, at its reading 9. Row 0 needs no `gap`: `0·gap` reads as 0, so `gap` can stay free here. `mint` and `red` count and keep their rows, 1 and 2, but are not drawn: they read as blocks, and Lanes places numbers. Each has a `stream-not-a-number` warning, labelled at the stream's binding, with the core's error as a note. A stream whose reading is symbolic, such as one that reads a name the program does not bind, is not this warning: the key that reads it is `unbound`, which asks for a binding.

Each mark's `member` names the stream it was read for, so marks at the same place keep their identities. The entries that won the keys are in the view's text, not in `source`, and `isn::api` has no origin for that text, so their `from` is `null`. The stream's own `from` in `streams` points at the program.

VISN passes each stream through one stream of its own, added after the program and the view: its inputs are `stream` and `index`, and its name is in neither text. `f` and `row` are therefore bound only inside it. A program that defines its own `f` and `row` reads as it does alone, and the view reads the stream it is passed. The query supplies `at` explicitly to the view; it is not an implicit coordinate name.

### Which streams count

`streams` lists every stream the program defines: first those that count, by `index`, then the rest in the program's order, each with its `reason`:

| `reason` | The stream |
| --- | --- |
| `null` | counts, and the view was read for it. |
| `no-value` | counts, and has no value at the coordinate. Arithmetic on no value is an error ([README II.D](https://github.com/umayl/isn#iid-gaps-undefined-and-the-terminal-sink)), so the view is not read for it: a gap in the stream is a gap in the view. It keeps its `index`. |
| `not-a-number` | counts, and reads as a block, which the view cannot place (`stream-not-a-number`). It keeps its `index`. |
| `anchored` | takes anchors, as `ball_view(xₜ)` does. |
| `family` | takes value or stream inputs, as `star(k)` does. |
| `takes-inputs` | takes anchors and other inputs. |
| `view` | is defined in the view's text, or is the stream the query calls. |
| `view-input` | is a name the view's text reads and does not define, such as Lanes' `gap`: the program binds an input of the view. |
| `not-selected` | is left out of the request's `streams`. |

The rule is "no inputs": a stream the program uses only as a helper still counts, unless `streams` leaves it out. With `streams`, the rows follow its order. A name in it that is not a stream of the program is `unknown-stream`, and a name given twice counts once:

```json
{
  "source": "a: 1\nb: 2\nc: 3\ngap: 1\n",
  "view": "// Lanes: each stream on its own row along the axis.\n//\n// `f` is a stream of the program, passed by name, and `row` is its place among the streams,\n// from 0. The first stream is on top and each row is `gap` below the one before, so a negative\n// `gap` reverses the order. `gap` is free: bind it in the program or in a copy of this view.\nlane(f, row, at) {\n    [⇒] : {\n        mark: dot,\n        x: at,\n        y: f() - row·gap,\n    },\n}\n",
  "query": "lane(f, row, 0)",
  "at": "0",
  "spread": {
    "stream": "f",
    "index": "row",
    "streams": [
      "c",
      "a",
      "bb"
    ]
  }
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "unknown-stream",
      "message": "`bb` is not a stream in the program",
      "labels": [],
      "notes": [
        "help: did you mean `b`?"
      ]
    }
  ],
  "at": {
    "key": "0",
    "display": "0",
    "exact": true,
    "float": 0.0
  },
  "dimensions": [
    "x",
    "y"
  ],
  "streams": [
    {
      "name": "c",
      "index": 0,
      "reason": null,
      "from": {
        "in": "source",
        "start": 10,
        "end": 11,
        "line": 3,
        "col": 1,
        "end_line": 3,
        "end_col": 2
      },
      "endpoints": []
    },
    {
      "name": "a",
      "index": 1,
      "reason": null,
      "from": {
        "in": "source",
        "start": 0,
        "end": 1,
        "line": 1,
        "col": 1,
        "end_line": 1,
        "end_col": 2
      },
      "endpoints": []
    },
    {
      "name": "b",
      "index": null,
      "reason": "not-selected",
      "from": {
        "in": "source",
        "start": 5,
        "end": 6,
        "line": 2,
        "col": 1,
        "end_line": 2,
        "end_col": 2
      },
      "endpoints": null
    },
    {
      "name": "gap",
      "index": null,
      "reason": "view-input",
      "from": {
        "in": "source",
        "start": 15,
        "end": 18,
        "line": 4,
        "col": 1,
        "end_line": 4,
        "end_col": 4
      },
      "endpoints": null
    },
    {
      "name": "lane",
      "index": null,
      "reason": "view",
      "from": null,
      "endpoints": null
    }
  ],
  "marks": [
    {
      "member": {
        "stream": "c",
        "index": 0
      },
      "mark": "dot",
      "drawn": true,
      "from": null,
      "x": {
        "kind": "number",
        "value": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        "from": null
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "3",
          "display": "3",
          "exact": true,
          "float": 3.0
        },
        "from": null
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
        "kind": "absent"
      },
      "text": {
        "kind": "absent"
      }
    },
    {
      "member": {
        "stream": "a",
        "index": 1
      },
      "mark": "dot",
      "drawn": true,
      "from": null,
      "x": {
        "kind": "number",
        "value": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        "from": null
      },
      "y": {
        "kind": "number",
        "value": {
          "key": "0",
          "display": "0",
          "exact": true,
          "float": 0.0
        },
        "from": null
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
        "kind": "absent"
      },
      "text": {
        "kind": "absent"
      }
    }
  ]
}
```

`c` and `a` are drawn in the order chosen, and `b` is left out. `gap` is bound by the program, so it is an input of the view, not a stream to draw. Without `view`, the view is a stream of the program, and the names it reads are the program's streams: they count unless `streams` leaves them out.

### Free inputs

Lanes reads `gap`, and Orbit reads `r` and `turn`. VISN supplies no number for any of them. They are free until the program binds them (`view-input`) or a copy of the view binds them (`view`). While one is free, a key that reads it is `unbound` and the mark is not drawn. A workbench may offer bindings derived from the program, such as one turn over the finite extent of the streams' `endpoints`, labelled as derived. VISN computes none.

Lanes writes `x: at` and `y: f() - row·gap`: the first stream is on top, and each row is `gap` below the one before. A negative `gap` reverses the order, deliberately. Orbit writes `x: (r + f())·cos(turn·at)` and `y: (r + f())·sin(turn·at)`: the explicitly supplied `at` is at the angle `turn·at`, in radians, and every stream is drawn on the same circle. `sin` and `cos` read approximately, so Orbit's positions are approximate numbers. The map is exactly its text: a negative `r + f()` puts a mark on the opposite side of the centre, positions a whole turn apart share an angle, and a `turn` of 0 puts every coordinate at angle 0. Neither view writes `z`, so both scenes use x and y only ([VI](#vi-absent-keys)).

### Traces

A scene is one coordinate. The trace of a stream along the axis is the workbench's to draw, not VISN's: it reads scenes at coordinates of its choosing, so a trace is sampled, not exhaustive, and can miss an extreme between two samples. A trace breaks where the stream's scopes end, at gaps and at jumps. `endpoints` lists the ends the program writes: for each stream that counts, the finite ends of its scopes, each read by the core as a number, in increasing numeric order and without repeated keys. Exact ends are ordered by their rational values, not by the rounded `float` field. `height`'s are 0 and 5. An end at ∞ bounds nothing and is left out, a shorthand binding such as `mint` covers everything and has none, and the catcher `[undefinedₜ]` covers no coordinate. `endpoints` is `null` when an end does not read as a number, such as one written in a free name.

### Nothing to draw

When no stream counts, the scene has a `no-streams` error, labelled at the query, with one note for each stream left out:

```json
{
  "source": "v(k) {\n    [⇒] : k,\n}\n",
  "view": "// Orbit: the axis bent into a circle.\n//\n// `f` is a stream of the program, passed by name. The explicit `at` input is at the angle\n// turn·at, in radians, and a stream's value moves its mark out from the circle of radius `r`.\n// Every stream is drawn on the same circle. `r` and `turn` are free: bind them in the program or\n// in a copy of this view.\norbit(f, at) {\n    [⇒] : {\n        mark: dot,\n        x: (r + f())·cos(turn·at),\n        y: (r + f())·sin(turn·at),\n    },\n}\n",
  "query": "orbit(f, 0)",
  "at": "0",
  "spread": {
    "stream": "f"
  }
}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "no-streams",
      "message": "`orbit` has nothing to draw: no eligible streams",
      "labels": [
        {
          "span": {
            "in": "query",
            "start": 0,
            "end": 11,
            "line": 1,
            "col": 1,
            "end_line": 1,
            "end_col": 12
          },
          "text": "no streams",
          "primary": true
        }
      ],
      "notes": [
        "note: `v` takes value inputs",
        "note: `orbit` is part of the view"
      ]
    }
  ],
  "at": {
    "key": "0",
    "display": "0",
    "exact": true,
    "float": 0.0
  },
  "dimensions": [],
  "streams": [
    {
      "name": "v",
      "index": null,
      "reason": "family",
      "from": {
        "in": "source",
        "start": 0,
        "end": 1,
        "line": 1,
        "col": 1,
        "end_line": 1,
        "end_col": 2
      },
      "endpoints": null
    },
    {
      "name": "orbit",
      "index": null,
      "reason": "view",
      "from": null,
      "endpoints": null
    }
  ],
  "marks": []
}
```

## XI. Diagnostics

VISN's diagnostics have the shape of `isn json`'s, with a stable `code` and a label on the text to blame. They are found when the view is read, so a key that is never read is never checked. All are errors but `position-missing` and `stream-not-a-number`, which are warnings: what can be drawn is drawn, but the view may not say what was meant.

Core diagnostics are passed through as well, including likely-typo warnings and source fixes. Labels and fixes outside the request's `source` are omitted.

```json
{"source": "v() {\n    [=>] : { mark: dott, fil: 0 },\n}\n", "query": "v", "at": "0"}
```

```json
{
  "visn_scene": 0,
  "diagnostics": [
    {
      "severity": "error",
      "code": "unknown-mark",
      "message": "`dott` is not a mark",
      "labels": [
        {
          "span": {"in": "source", "start": 25, "end": 29, "line": 2, "col": 20, "end_line": 2, "end_col": 24},
          "text": "unknown mark",
          "primary": true
        }
      ],
      "notes": ["help: did you mean `dot`?"]
    },
    {
      "severity": "error",
      "code": "unknown-key",
      "message": "`fil` is not a VISN key",
      "labels": [
        {
          "span": {"in": "source", "start": 31, "end": 34, "line": 2, "col": 26, "end_line": 2, "end_col": 29},
          "text": "unknown key",
          "primary": true
        }
      ],
      "notes": ["help: did you mean `fill`?"]
    }
  ],
  "at": {"key": "0", "display": "0", "exact": true, "float": 0.0},
  "dimensions": [],
  "streams": [],
  "marks": [
    {
      "member": null,
      "mark": null,
      "drawn": false,
      "from": {"in": "source", "start": 19, "end": 29, "line": 2, "col": 14, "end_line": 2, "end_col": 24},
      "x": {"kind": "absent"},
      "y": {"kind": "absent"},
      "z": {"kind": "absent"},
      "x2": {"kind": "absent"},
      "y2": {"kind": "absent"},
      "z2": {"kind": "absent"},
      "size": {"kind": "absent"},
      "fill": {"kind": "absent"},
      "text": {"kind": "absent"}
    }
  ]
}
```

An unknown key is suggested a key one edit away, from VISN's keys alone. An unknown mark is suggested a mark one edit away. When nothing is one edit away, the note lists them all.

| Code | Meaning |
| --- | --- |
| `unknown-key` | A key that is not one of `mark`, `x`, `y`, `z`, `x2`, `y2`, `z2`, `size`, `fill` and `text`. |
| `unknown-mark` | A `mark` that is not `dot`, `line` or `text`. |
| `mark-rebound` | A `mark` that names a mark the program binds to something that is not a mark ([IV](#iv-marks)). |
| `missing-mark` | A block with no `mark`. |
| `not-a-block` | The view reads as a number or a name, not a block. |
| `not-a-number` | A position or `size` that is a block. |
| `not-finite` | A position or `size` that is ∞ or -∞. |
| `not-text` | A `text` that is a block. |
| `unbound` | The view, or one of its keys, depends on names the program does not bind. |
| `unfinished` | The view, or one of its keys, ran out of `budget`. |
| `read` | An error the core found while reading, passed on as it is. |
| `fill-…` | A bad fill ([VII](#vii-colour)). |
| `position-missing` | A warning: a mark leaves out a position along a dimension the scene uses ([VI](#vi-absent-keys)). |
| `spread-name`, `spread-list`, `spread-approximate` | A family that cannot be spread ([IX](#ix-families)), or, for `spread-name`, a spread over streams whose names a program cannot bind ([X](#x-streams)). |
| `stream-not-a-number` | A warning: a stream that counts reads as a block, which the view cannot place ([X](#x-streams)). |
| `unknown-stream` | A name in `spread.streams` that is not a stream of the program, with a suggestion one edit away ([X](#x-streams)). |
| `no-streams` | A view spread over streams that has no stream to draw ([X](#x-streams)). |

## XII. Exit codes and versions

`visn scene` exits with 0 whenever it writes a scene, even one full of errors: diagnostics are part of the answer. It exits with 2, writing nothing to standard output and one line to standard error, only when the request itself cannot be read, as when it has a field VISN does not know, or a `spread` with a family's fields and a stream spread's together:

```text
$ echo '{"source": "", "qurey": "v"}' | visn scene
invalid request: unknown field `qurey`, expected one of `source`, `view`, `query`, `at`, `budget`, `spread` at line 1 column 22
```

`visn_scene` changes when a field is renamed or removed or changes meaning, and when a new key `kind` appears. New fields and new diagnostic codes can appear without a change, so a renderer ignores fields it does not know. While it is 0, the shape is still settling.

## XIII. From Rust

The same values, without the JSON:

```rust
use visn::{Prop, Request, scene};

let glow = Request {
    source: "glow(position) {\n    [0_t => 2_t] : { mark: dot, size: 0.6 + 0.2*position },\n}\n".into(),
    query: "glow(1)".into(),
    at: "1".into(),
    ..Default::default()
};
let s = scene(&glow);
assert!(s.diagnostics.is_empty());
let Prop::Number { value, .. } = &s.marks[0].size else { panic!("a size") };
assert_eq!(value.key, "4/5");
```

`scene` compiles the program and reads the view once. A `Scene` serializes to the JSON above.
