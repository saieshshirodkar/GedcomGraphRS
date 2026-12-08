# Architecture

GedcomGraphRS parses GEDCOM text into records, then runs a five stage layout pipeline over index based arenas. The stage order is fixed: each stage reads state the previous one created.

## Pipeline

Parsing happens before the pipeline. `parse_gedcom` builds a `GedcomData` of people and families with their links.

| Stage | Entry point | What it produces |
| ----- | ----------- | ---------------- |
| Walk | `Graph::walk` | Person and family nodes, sibling groups, ancestor unions, up to the configured generation limits |
| Measure | `measure_all` | Pixel width and height for every person node, from names, titles, and dates |
| Init | `Animator::init_nodes` | Family node sizes, generation rows, group and union links, connector lines, origin chains |
| Place | `Animator::place_nodes` | X and Y positions for every node, overlaps resolved, origin shifted to zero |
| Draw | `render_svg` | SVG text with cards, borders, ribbons, bonds, curves, back lines, and duplicate connectors |

Measure must run before init because family nodes take their size from their partners. Init must run before place because placement walks groups, unions, and lines that init creates.

The CLI sets the limits to 10 for every relative category, enables spouses, numbers, and duplicate lines, and uses left to right layout. The library defaults are smaller; see [usage.md](usage.md).

## Identity by index

The original implementation links objects with references and has cycles everywhere: nodes point at groups, groups point back at nodes, lines point at both. Rust cannot borrow that graph directly, so this port stores everything in vectors and links by `u32` index.

- `NodeId` is either `Person(u32)` or `Family(u32)`.
- `Animator` owns the arenas. `Graph` owns the `GedcomData`, the `Animator`, and the display settings.
- Methods that need two arenas copy small `Copy` values out first or borrow disjoint fields.
- There is no `Rc`, no `RefCell`, and no `unsafe` in the crate.

| Arena | Contents |
| ----- | -------- |
| `persons`, `families` | Instantiated nodes and their bonds |
| `groups`, `group_rows` | Sibling rows and their generation buckets |
| `unions`, `union_rows` | Ancestor columns and their generation buckets |
| `lines`, `back_lines`, `duplicate_lines` | Connector geometry |
| `line_rows`, `back_rows` | Line bucketing by vertical band and bitmap width |

## Module boundaries

Each source folder has a README that owns its local detail.

| Folder | Responsibility |
| ------ | -------------- |
| [config](../src/config/README.md) | Shared enums and spacing constants |
| [core](../src/core/README.md) | `NodeId` and `NodeBase` |
| [model](../src/model/README.md) | GEDCOM records, lookups, kinship helpers, person flags |
| [parser](../src/parser/README.md) | Text to records |
| [nodes](../src/nodes/README.md) | Person and family node state |
| [layout](../src/layout/README.md) | Groups, unions, rows, and their placement helpers |
| [lines](../src/lines/README.md) | Connector segments and bucketing |
| [engine](../src/engine/README.md) | Facade, walkers, animator state, placement |
| [render](../src/render/README.md) | Fonts, measurement, SVG |

## Invariants

- `start_from` resets the animator, so each walk begins with clean arenas.
- `init_nodes` and `place_nodes` are idempotent, so calling either twice leaves the same SVG.
- Every non mini node belongs to a union after init.
- After place, every node rectangle has finite coordinates and the minimum x and y are zero.
- Person sizes come from `measure_all` in the SVG path. The text summary path uses a uniform fallback when no font loads.
- Every file offset read from a font is range checked before use.

## File organization

Files stay near 100 to 200 lines. When a module outgrows that, its `impl` blocks move to a sibling file named for the behavior they own. `Animator` methods live in `engine` under names such as query, links, geometry, position, slide, init, rows, and unions. Line bucketing lives beside the other line code in `lines/distribute.rs`. Explanatory text lives in Markdown, not in source comments.

## Where to make a change

- New relative type: the walker files in `engine`, plus node factories in `graph_nodes.rs` or `graph_families.rs`.
- New connector shape: `lines/segments.rs`, `lines/update.rs`, and `render/svg.rs`.
- New card content: `render/texts.rs`, `render/measure.rs`, and `render/svg_cards.rs`.
- New spacing knob: `config/spacing.rs` and the placement helpers that consume it.
- New GEDCOM tag: `parser/link.rs` and the record fields in `model/gedcom.rs`.
