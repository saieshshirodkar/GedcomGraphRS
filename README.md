# GedcomGraphRS

Give it a GEDCOM file and it draws your family tree as an SVG. Pick anyone to start from.

<img src="output.svg" width="800">

## Quick start

Forge and Cargo take the same commands. Forge wraps Cargo with its own backend and build cache.

```sh
export PATH="$HOME/.forge/bin:$PATH"   # Forge only
forge run -- example.ged output.svg 4 I3
# or: cargo run -- example.ged output.svg 4 I3
```

After the input file come the output path, the scale (default 4), and the person id. Without an output path the program prints a text summary.

## Checks

```sh
forge build       # cargo build
forge test --fast # cargo test
forge lint        # cargo clippy --all-targets
forge fmt --check # cargo fmt --check
```

Warnings are denied by `.cargo/config.toml`.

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

No dependencies, standard library only.

## Docs

[Overview](docs/overview.md), [usage](docs/usage.md), [architecture](docs/architecture.md), [GEDCOM](docs/gedcom.md), [development](docs/development.md), [source modules](src/README.md).

## License

MIT. See [LICENSE](LICENSE).
