# Source tree

Nine folders carry the crate from GEDCOM text to SVG. Each folder owns one slice of that path and has a README with local detail. The pipeline itself is documented in [docs/architecture.md](../docs/architecture.md).

| Folder | Owns |
| ------ | ------ |
| [config](config/README.md) | Shared enums and spacing constants |
| [core](core/README.md) | `NodeId` and `NodeBase` |
| [model](model/README.md) | GEDCOM records, lookups, kinship helpers, person flags |
| [parser](parser/README.md) | GEDCOM text to records |
| [nodes](nodes/README.md) | Instantiated person and family nodes |
| [layout](layout/README.md) | Groups, unions, generation rows, placement helpers |
| [lines](lines/README.md) | Connector segments and bucketing |
| [engine](engine/README.md) | Facade, walkers, animator state, placement |
| [render](render/README.md) | Fonts, measurement, SVG output |

## Entry points

`lib.rs` declares the modules and re-exports the public API. `main.rs` is the CLI: it loads a GEDCOM file, picks a fulcrum, measures text, runs layout, and writes the SVG.

## Conventions

- Nodes link to each other by `u32` index into `Animator` arenas, never by reference.
- The crate has no dependencies, no `unsafe`, no `Rc`, and no `RefCell`.
- Source carries no comments. Names carry the meaning and Markdown carries the explanation.
- Files stay near 100 to 200 lines. Impl blocks split into sibling files named for their behavior.
- Tests live in `#[cfg(test)]` blocks at the bottom of a file or in the `tests/` directory.
