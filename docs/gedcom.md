# GEDCOM support

The parser reads GEDCOM 5.5.1 line format: level, optional `@id@`, tag, value. Person and family ids keep their file form without the `@` signs, so `@I3@` becomes `I3`. References to records that are missing are ignored rather than failing the parse.

## Parser behaviour

`HEAD` records carry a `GEDC` -> `VERS` value. A major version of 5 selects the 5.5.1 dialect, 7 selects version 7, and anything else stays unknown. Duplicate person or family xrefs keep the first record and skip later ones. `CONT` and `CONC` fold into the previous value only when that node has no children and sits exactly one level deeper. Unknown tags are kept as generic facts with their `DATE` and `PLAC` children.

## Person records

| Tag | Use |
| --- | --- |
| `NAME` | Display name. Only the given part renders, with surname text between `/` marks removed |
| `GIVN`, `SURN`, `NICK`, `NPFX`, `NSFX`, `SPFX` | Name pieces used when no `NAME` value exists |
| `SEX` | `M` is male, `F` is female, `U` is undefined, `X` is non binary, other values are other, missing is none |
| `BIRT` | Birth date from its `DATE` child |
| `CHR`, `BAPM` | Christening date, used when no birth date exists |
| `DEAT`, `BURI` | Death. Marks the card dead and draws the ribbon |
| `TITL` | Title lines, one per value |
| `FAMC` | Parent family link |
| `FAMS` | Spouse family link |
| `RESN` | Privacy marker, described below |

Any other level 1 tag lands in the generic fact list with its value, date, and place children.

## Family records

| Tag | Use |
| --- | --- |
| `HUSB` | Husband link, in file order |
| `WIFE` | Wife link, in file order |
| `CHIL` | Child link |
| `MARR` | Marriage date from its `DATE` child, shown on the bond |
| `RESN` | Privacy marker |

Spouse lookup takes the first husband, then the first wife, then any extra partners, capped at two people per family. When one spouse is excluded the result is capped at one. Children are sorted oldest first by estimated birth year, then by name; children without a birth year go last.

## Dates on cards

A birth date renders with a `★` prefix, a christening with `≈`, and a death with `✛`. Birth and death share one line when both strings are 7 characters or fewer, counted in characters rather than bytes. Longer dates stack on two lines. With no birth, christening, or death date, the card uses the first dated fact except `CHAN`.

Year estimation handles plain dates, `ABT`, `CAL`, `EST`, `AFT`, `BEF`, `TO`, `BET` ranges, `FROM` periods, calendar prefixes, and `BCE` and `CE` suffixes. Ranges use their midpoint and signed years stay negative.

## Privacy

`RESN` with the value `confidential` or `privacy` marks a person or family restricted. Restricted people render as `[Restricted]` with no titles or dates. Restricted families hide the marriage date on the bond.
