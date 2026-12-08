# model

The GEDCOM data layer: record types, indexed stores, kinship helpers, and person flags. Nothing in this folder lays out or draws anything.

## Files

| File | Contents |
| ---- | -------- |
| `gedcom.rs` | `Name`, `Fact`, `NamePiece`, `PersonId`, `FamilyId`, `GPerson`, `GFamily`, `GedcomData`, `essence` |
| `store.rs` | `empty`, `reindex`, sorted lookup, child sorting, counts |
| `store_link.rs` | Spouse and child links between people and families |
| `kin.rs` | Ancestor and descendant counts, parent family, marriage date, spouse list |
| `flags.rs` | Dead, restricted, and gender helpers |

`GedcomData` owns two vectors and two index orders. `find_person` and `find_family` binary search the index orders, so a `PersonId` or `FamilyId` is a position in the vector, not the `@I3@` text from the file.

## Linking

`link_spouses` and `link_children` write both sides of a relation and skip duplicates. `link_spouse` also chooses husband or wife from the person's `SEX` value. `reindex` rebuilds the lookup orders and sorts every family's children by estimated birth year, then by display name. Children without a birth year go last.

## Invariants

- Pushing a record clears its lookup order. Calls to `find_person` or `find_family` return `None` until `reindex` runs again.
- Ancestor and descendant counts stop at 101 people, so hostile input cannot make them run forever.
- `spouses_of` returns at most two people, and at most one when one spouse is excluded.
- `family_marriage_date` returns `None` for a restricted family.
- A person is dead when a `DEAT` or `BURI` fact exists, and restricted when `RESN` contains `confidential` or `privacy` in any case.

## Change guide

New record fields belong in `gedcom.rs`, new derived lookups in `store.rs`, and new person predicates in `flags.rs`. The parser and render paths are the usual callers; see [parser](../parser/README.md) and [render](../render/README.md).
