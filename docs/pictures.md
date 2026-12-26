# Related field sketches

These piano-roll and Gantt-chart sketches use ordinary ISN streams, point families, and VISN's existing `line` mark; neither adds syntax. They are **not** implementations of ROADMAP III's six-pictures-from-Lanes item and do not count toward it.

The requests below use standalone family views. VISN currently reads one selected query with one spread mode; it has no view-to-view composition that would let these family views reuse marks emitted by Lanes. Lanes is a stream-spread view that emits `dot` marks, while these sketches use point-family spread to emit `line` marks. Copying Lanes' definition into either request would not make it participate in the picture.

Each example is a request for `visn scene`:

```sh
visn scene < examples/piano-roll.json
visn scene < examples/gantt.json
```

The examples spread over points to draw all authored intervals in one scene. The views specify only positions and mark type: size and fill remain absent for the renderer's theme to handle.

## Piano roll

[`examples/piano-roll.json`](../examples/piano-roll.json) has three MIDI pitches, each with an onset and finish. Its focused test asserts line segments from `(0, 60)` to `(2, 60)`, `(1, 64)` to `(3, 64)`, and `(3, 67)` to `(4, 67)`. The segments overlap in time, as notes in a piano roll can. The request coordinate is `0`; family spread emits the full set of three note marks there.

## Gantt chart

[`examples/gantt.json`](../examples/gantt.json) has three tasks, their start and finish times, and their row positions. With `gap` set to 10, its focused test asserts segments from `(0, 0)` to `(3, 0)`, `(2, 10)` to `(5, 10)`, and `(3, 20)` to `(6, 20)`. The example's row legend is: row 0, design; row 1, implementation; row 2, verification. The request coordinate is `0`; family spread emits the full set of three task marks there.

[`tests/visn.rs`](../tests/visn.rs) sends both request files through the current scene implementation and checks their line coordinates and diagnostics. These sketches do not demonstrate pictures built from Lanes, and do not satisfy any part of that roadmap item.
