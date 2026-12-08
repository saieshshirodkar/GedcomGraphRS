# core

The smallest module in the crate. It holds the identity and shared geometry of a node. All behaviour that reads or moves those fields lives with `Animator` in [engine](../engine/README.md).

## Files

| File | Contents |
| ---- | -------- |
| `node_base.rs` | `NodeId` and `NodeBase` |

`NodeId` is `Person(u32)` or `Family(u32)`. The number is an index into the matching `Animator` arena. `NodeBase` is the state both node kinds share: `x`, `y`, `w`, `h`, `generation`, `mini`, `is_ancestor`, `married_siblings`, `union`, `group`, `youth`, `prev`, `next`, `stamp`, `origins`, `force`, `column_shift`, and `spouse_family`.

## Helpers

`center_x`, `center_rel_simple`, `right`, and `bottom` are geometry shortcuts. `shift` moves only `x`. `is_multi_marriage` reads the `Match` stamp. `has_finite_rect` checks that all four rectangle values are finite, which placement asserts indirectly through its own checks.

## Invariants

- A `NodeId` is only meaningful together with the arena it indexes.
- `origins` is set during init and read during placement. It is `None` before `init_nodes`.
- `force` accumulates movement during a placement iteration and is cleared between iterations.
- Mini nodes still carry a rectangle, even though they render only a number.

## Change guide

Adding a field here usually means updating the node factories in `engine/graph_nodes.rs` and `engine/graph_families.rs`, the placement code, and the render path. Keep the field on `NodeBase` only when both person and family nodes need it.
