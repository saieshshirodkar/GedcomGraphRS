# GedcomGraphRS

Give it a GEDCOM file and it draws your family tree as an SVG. Pick anyone to start from.

<img src="output.svg" width="800">

## Quick start

Forge wraps Cargo and swaps LLVM for its own code generation backend. Add it to `PATH` once per shell, then run the CLI:

```sh
export PATH="$HOME/.forge/bin:$PATH"
forge run -- example.ged output.svg 4 I3
```

Arguments after the input file are the output path, the pixel scale, and the starting person id. Scale defaults to 4. Leave off the output file to print a text summary:

```sh
forge run -- example.ged
```

Stock Cargo commands work too, and CI uses them.

## Checks

```sh
forge build
forge test --fast
forge lint
forge fmt --check
```

Warnings are denied by `.cargo/config.toml`, so `forge lint` needs no extra flags. `forge clean` clears `target/` when you are done. The shared Forge store lives in `~/.forge/store` and survives a clean.

## Library

```rust
let mut graph = Graph::with_gedcom(ged);
graph.max_ancestors(10).max_descendants(10);
graph.start_from(fulcrum);
measure_all(&mut graph, &fonts, &scale);
graph.init_nodes();
graph.place_nodes();
let svg = render_svg(&graph, &fonts, &scale, ox, oy, w, h);
```

No dependencies, standard library only. TrueType fonts load from the system at render time. `example.ged` is a 56 person tree across 7 generations; `demo.ged` is a smaller fixture.

## Documentation

Start with [the overview](docs/overview.md). The reference set covers [CLI and rendering options](docs/usage.md), [the layout pipeline](docs/architecture.md), [GEDCOM support](docs/gedcom.md), and [development](docs/development.md). Source module notes start at [src/README.md](src/README.md).

## Credits

Original Java implementation by [michelesalvador](https://github.com/michelesalvador). See [GedcomGraph](https://github.com/michelesalvador/GedcomGraph), [GedcomGraph-Canvas](https://github.com/michelesalvador/GedcomGraph-Canvas), and [FamilyGem](https://github.com/michelesalvador/FamilyGem).

## License

MIT. See [LICENSE](LICENSE).
