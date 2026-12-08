# Overview

GedcomGraphRS turns a GEDCOM file and a starting person into a family tree SVG. It is a Rust port of an original Java implementation by way of a TypeScript version, and it uses the standard library alone.

The engine walks relatives from the starting person, groups them by generation, places them with a bounded overlap pass, and hands the result to a renderer that emits SVG. The renderer reads TrueType fonts from the system at run time and embeds the regular face in the output.

## Run it

```sh
export PATH="$HOME/.forge/bin:$PATH"
forge run -- example.ged output.svg 4 I3
```

That reads `example.ged`, starts from `I3`, and writes `output.svg` at scale 4. Arguments after the input file are the output path, the scale, and the starting person id. Without a person id the program picks the first person who has both a parent family and a spouse family. Without an output file it prints a text summary instead.

## Where to go next

| Question | Document |
| -------- | -------- |
| What flags and render settings exist? | [usage.md](usage.md) |
| How does data flow from GEDCOM to SVG? | [architecture.md](architecture.md) |
| Which GEDCOM tags are read? | [gedcom.md](gedcom.md) |
| How do I build, test, and lint? | [development.md](development.md) |
| What lives in each source folder? | [../src/README.md](../src/README.md) |

The source tree is split by responsibility, and every folder has its own README.

```text
src/
  config/   shared enums and spacing constants
  core/     node id and shared node state
  model/    GEDCOM records, stores, kinship helpers, person flags
  parser/   GEDCOM lines into records
  nodes/    instantiated person and family nodes
  layout/   groups, unions, and generation rows
  lines/    connector segments and bucketing
  engine/   graph facade, walkers, animator state, placement
  render/   font reading, text measurement, SVG output
tests/      integration suites and shared builders
docs/       this document set
```

`example.ged` is the 56 person, 7 generation fixture used above. `demo.ged` is a smaller fixture.

The layout is a Rust port of an original Java implementation by [michelesalvador](https://github.com/michelesalvador). See [GedcomGraph](https://github.com/michelesalvador/GedcomGraph), [GedcomGraph-Canvas](https://github.com/michelesalvador/GedcomGraph-Canvas), and [FamilyGem](https://github.com/michelesalvador/FamilyGem).
