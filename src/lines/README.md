# lines

Connector geometry and bucketing. A line stores a `LineKind` and two endpoints; its coordinates are filled in after placement and grouped for drawing.

## Files

| File | Contents |
| ---- | -------- |
| `segments.rs` | `LineKind`, `LineSeg`, ordering and span helpers |
| `back_line.rs` | `BackCtx` and the dashed back connector geometry |
| `update.rs` | `LineSeg::update` dispatch and origin geometry |
| `duplicate.rs` | `DupLine`, the three point connector between repeated people |
| `distribute.rs` | Bucket lines into rows and bitmap sized groups |

## Line kinds

`Curve` joins a person to the origin of their card. `Vertical` drops from a marriage bond to the children. `Horizontal` links two spouses. `Next` links a marriage bond to a spouse in an extra marriage. `Back` draws dashed connectors for near, middle, and far stamps. `DupLine` is separate because it uses a quadratic control point rather than two endpoints.

`update` reads current node and bond positions, so it must run after placement. `distribute_into` sorts lines by their left edge, assigns them to rows by `y2`, and splits rows into buckets when the next line starts beyond the bitmap width. Negative `y2` values land in row zero.

## Invariants

- Line coordinates are finite once `update` runs on a placed graph.
- Lines are sorted by `left()` before bucketing.
- Buckets with no lines are not emitted into `line_groups` or `back_line_groups`.
- `max_bitmap_size` of zero skips distribution entirely and leaves `biggest_path_size` at zero.
- `biggest_path_size` accumulates the widest span seen, so it never shrinks within a run.

## Change guide

A new connector kind needs a variant in `segments.rs`, a geometry branch in `update.rs`, and an SVG branch in [render](../render/README.md). `engine/animator_rows.rs` decides which situations create a line.
