# nodes

Instantiated node records stored in the `Animator` arenas. These are layout objects, not GEDCOM records; the data they refer to stays in [model](../model/README.md).

## Files

| File | Contents |
| ---- | -------- |
| `person.rs` | `PersonNodeData`: one person card, mini or full |
| `family.rs` | `FamilyNodeData` and `BondData`: a partner pair and its connector |

A person node holds the GEDCOM person index, an origin node, its family node, a `Card` kind, and flags for acquired, dead, duplicate, and half sibling state. Mini cards also hold `amount`, the count used for ancestry or progeny labels. `label` formats a full name, a duplicate marker, or the mini count.

A family node holds partner indices, an optional bond, a side, and the layout direction. `bond_width` chooses between the mini, plain, and dated widths. `BondData::label` shows the marriage year tail or `-•-` when no date exists.

## Invariants

- `base.mini` is set from the card kind at construction. Ancestry and progeny cards are mini; fulcrum and regular cards are not.
- `apply_x` accumulates the delta into `base.force`, which `place_nodes` clears between iterations. `apply_y` does not.
- A family with one partner and a `Main` stamp gets no bond; all other cases do.
- Node widths and heights start at zero and are filled by `measure_all` or `set_all_person_sizes` before init.

## Change guide

Add per node state here only when both placement and render need it. Shared geometry belongs in `core/node_base.rs`; GEDCOM facts belong in `model/gedcom.rs`.
