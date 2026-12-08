# engine

The facade, the tree walker, and the animator that turns walked nodes into placed nodes. This folder owns stages 1, 3, and 4 of the pipeline described in [docs/architecture.md](../../docs/architecture.md).

## Public facade

| File | Contents |
| ---- | -------- |
| `graph.rs` | `Graph` settings, `start_from`, `init_nodes`, `place_nodes`, group creation |
| `graph_view.rs` | Public accessors, node labels, counts, `spouses`, `are_siblings`, person sizes |

`Graph` owns the `GedcomData`, the `Animator`, and the display settings. Builder methods return `&mut Graph`. `start_from` resets the animator before walking, so a second fulcrum never inherits state from the first.

## Node factories

| File | Contents |
| ---- | -------- |
| `graph_nodes.rs` | Person nodes, couple nodes, partner links, marriage bonds |
| `graph_families.rs` | Parent family nodes and extra marriage family nodes |
| `graph_duplicates.rs` | Duplicate detection and duplicate connector creation |

A person node can expand into a family node when the person has a spouse family and spouses are enabled. `Match` decides whether that family is the main bond or an extra one. Duplicate detection runs as nodes are created, using the person id and the generation and family pair as keys.

## Walker

| File | Contents |
| ---- | -------- |
| `walker.rs` | Fulcrum walk, siblings, half siblings, generation limits |
| `walker_ancestors.rs` | Parents above the fulcrum, origin assignment |
| `walker_desc.rs` | Children below a node, mini cutoffs |
| `walker_genus.rs` | Multi marriage handling for a person or ancestor |
| `walker_side.rs` | Uncles, aunts, cousins, left and right placement |

The walker creates groups and adds nodes to them. It never measures or positions anything.

## Animator state

| File | Contents |
| ---- | -------- |
| `animator.rs` | Arena definitions, `fresh`, `reset_run`, `alloc_*`, `bond_views` |
| `animator_query.rs` | Read access to node geometry, generations, groups, and flags |
| `animator_links.rs` | Group, youth, union, previous, and next setters |
| `animator_geometry.rs` | Left widths and relative or absolute centres |
| `animator_position.rs` | X and Y setters, descending moves, mini child placement |
| `animator_slide.rs` | Overlap sliding, origin chains, acquired origin placement |
| `animator_init.rs` | `init_nodes`, family sizing, generation rows, line creation, union build |
| `animator_rows.rs` | Connector creation, group rows, previous and next chains |
| `animator_unions.rs` | Union build and union row links |

`init_nodes` sizes families from their partners, builds rows, assigns origins, creates lines, and builds unions. It clears its own derived state first, so calling it twice produces the same graph.

## Placement

| File | Contents |
| ---- | -------- |
| `placer.rs` | `place_nodes`, vertical placement, bounded force loop |
| `placer_finish.rs` | Origin normalisation, horizontal mirror, duplicate line update |

`place_nodes` positions ancestors over descendants, resolves overlaps over at most 100 iterations, then normalises the tree so the minimum x and y are zero. Right to left layout mirrors the result at the end.

## Invariants

- The walker writes nodes and groups. Init writes rows, unions, lines, and origins. Placement writes positions. Do not cross those boundaries.
- Methods that need two arenas copy small `Copy` values out or borrow disjoint fields. There is no interior mutability in the crate.
- `init_nodes` and `place_nodes` are idempotent; tests in `tests/state_idempotency.rs` guard this.
- Person sizes must be set before `init_nodes` or family nodes size themselves from zero width cards.
