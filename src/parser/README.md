# parser

Text to records. The parser builds a level tree, then links people and families into a `GedcomData` that the rest of the crate can query.

## Files

| File | Contents |
| ---- | -------- |
| `reader.rs` | `RawNode`, `Arena`, line parsing, tree building, child value helpers |
| `link.rs` | `parse_gedcom`, record creation, relation linking, version detection |
| `date.rs` | `estimate_year` for plain dates, modifiers, ranges, calendars, and epochs |

`build_arena` turns each non empty line into a node with a level, xref, tag, and value. A stack of levels assigns parents. `CONT` folds a newline into the previous value and `CONC` appends to it, but only when the previous node has no children and the level is exactly one greater.

`parse_gedcom` walks the roots. Duplicate xrefs keep the first record and shadow the rest. Person links become `FAMC` and `FAMS` entries; family links become `HUSB`, `WIFE`, and `CHIL` entries. References to ids that were never declared are dropped. Unknown tags are kept as facts with their date and place children.

## Invariants

- Parsing never panics on malformed lines, absurd levels, or missing references.
- `strip_ats` removes one leading and one trailing `@`; `VOID` and empty pointers resolve to nothing.
- `estimate_year` uses `i64` arithmetic for range midpoints, then converts back to `i32` with a fallback.
- A parsed `GedcomData` is reindexed before it is returned, so lookup orders are valid immediately.

## Change guide

New tags go in `link.rs`, new record fields in [model](../model/README.md), and new date shapes in `date.rs`. GEDCOM coverage is summarised in [docs/gedcom.md](../../docs/gedcom.md).
