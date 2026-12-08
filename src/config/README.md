# config

Shared vocabulary and spacing numbers used by layout and render. Nothing loads runtime configuration here; user settings live on `Graph` in [engine](../engine/README.md).

## Files

| File | Contents |
| ---- | -------- |
| `cards.rs` | `Card`, `Match`, `Branch`, `Side`, and the `Match` selection rules |
| `gender.rs` | `Gender` and its mapping from a `SEX` value or person record |
| `spacing.rs` | Vertical and horizontal distances, bond sizes, and `Spacing::numbered` |

## How the types are used

`Card` marks a node as fulcrum, regular, ancestry, or progeny. Ancestry and progeny cards are mini cards and carry a count of ancestors or descendants.

`Match` stamps a family with `Main`, `Near`, `Middle`, or `Far`. The stamp decides which connector shape appears between spouses. `Match::get` handles spouse order for a person with several marriages; `Match::for_ancestors` does the same for ancestors. `Branch` marks an ancestor group as paternal or maternal so origin and edge selection can follow the correct side.

`Gender` comes from the first `SEX` fact on a person and drives card border colour. `Spacing::numbered` halves the vertical and little group distances when numbers are hidden, because mini cards no longer need room for a number line.

## Invariants

- All four card enums are `repr(u8)`, `Copy`, `Eq`, and `Default`.
- `Match::is_multi` is true for near, middle, and far; only `Main` is a single straight bond.
- Spacing constants are positive, and `UNION_DISTANCE` is larger than `HORIZONTAL_SPACE`.

## Change guide

A new enum variant needs its behaviour added at every match site, starting with render and layout. A new spacing constant belongs here and must be consumed by a placement helper rather than hard coded in render.
