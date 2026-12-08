# layout

Data types and placement helpers for groups, unions, and generation rows. These files hold no standalone pipeline stage; [engine](../engine/README.md) calls them from `init_nodes` and `place_nodes`.

## Files

| File | Contents |
| ---- | -------- |
| `group.rs` | `Group` plus membership, origin, first and last, and width helpers |
| `group_place.rs` | Place group nodes, ancestors, origins, and refresh group bounds |
| `rows.rs` | `GroupRow`, `UnionRow`, and `Genus` containers |
| `row_ops.rs` | Row level operations: centres, overlap, youth placement, outdistance |
| `union.rs` | `Union` plus origins, width, height, and x movement |
| `union_ascend.rs` | Descendant and youth lists, ascending and descending moves |
| `union_columns.rs` | Ancestor column spacing and recursive shift search |
| `union_spread.rs` | Align a union between origins and spread nodes over youth groups |

## Concepts

A group is one sibling row. Its `list` holds the nodes in left to right order, and its `origin` is the parent node whose youth link points back to it. `first` and `last` identify the edge people that drive centering, with branch rules for paternal and maternal ancestors.

A union is one ancestor column on a generation row. Its `list` holds nodes that share an ancestor, and its `ancestor` field points at that node. `prev` and `next` link unions inside a row. `descendants` and `youths` record which lower unions and groups this column must stay clear of.

`GroupRow` and `UnionRow` bucket these objects by generation. Row zero tracks the fulcrum; negative generations sit above it.

## Invariants

- A group is added to `group_rows` only when it is not mini, not empty, and not a single empty ancestor.
- Every non mini node belongs to a union after `init_nodes`.
- `first`, `last`, and `origin` are set by `group_set_origin` before placement reads them.
- Width and height refreshes recompute from current node positions; cached values are not reused across iterations.

## Change guide

Center alignment, overlap, and column spacing belong here. Tree discovery and the iteration loop belong in `engine`.
