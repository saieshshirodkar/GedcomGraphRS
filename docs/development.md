# Development

Forge is the local build tool for this repository. It wraps Cargo, compiles with its own backend, and shares compiled units through a store in `~/.forge/store`. Stock Cargo commands also work and are what CI runs.

## Commands

```sh
export PATH="$HOME/.forge/bin:$PATH"
forge doctor
forge build
forge test --fast
forge lint
forge fmt --check
```

All checks must pass. `.cargo/config.toml` sets `build.warnings = "deny"`, so any warning fails the build without extra command line flags. `clippy.toml` allows `unwrap` and `expect` in tests only. If Forge pins a toolchain without clippy, install the component for that toolchain, for example `rustup component add clippy --toolchain 1.100.1`. Warnings get fixed at the cause, never silenced with `allow`.

`forge test --fast` runs 298 tests, each in its own process. The suite covers unit tests inside `src`, synthetic family builders in `tests/`, and full runs over `example.ged` and `demo.ged`. `tests/common/mod.rs` holds a helper test that is compiled into every integration binary, which is why the run count is higher than the number of `#[test]` attributes.

## Coverage

No coverage tool is vendored. The stock toolchain can produce a report:

```sh
rm -f cov-*.profraw
RUSTFLAGS="-Cinstrument-coverage" LLVM_PROFILE_FILE="$PWD/cov-%p-%m.profraw" cargo test
llvm-profdata merge -sparse cov-*.profraw -o coverage.profdata
llvm-cov report --instr-profile=coverage.profdata --object <test-binary> --summary-only
```

Pass one `--object` per binary in `target/debug/deps`. `src/main.rs` shows zero coverage because the integration tests drive the library, not the binary.

## Release profile

`Cargo.toml` optimises for size: `opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`, `strip = "symbols"`, no incremental cache. The [Cargo profile reference](https://doc.rust-lang.org/stable/cargo/reference/profiles.html) notes that `"s"` and `"z"` are not always smaller, so both were measured on this crate. With Forge, `"z"` produced 594,688 bytes against 623,136 bytes for `"s"`. The stock Cargo and LLVM build produced 508,768 bytes against Forge's 594,688 bytes. [Forge's published benchmarks](https://github.com/0xtlt/forge/blob/main/docs/benchmarks.md) report smaller binaries on their workloads, but this crate is smaller with Cargo. Use Cargo for the smallest artifact; Forge stays faster for repeat builds. See [min-sized-rust](https://github.com/johnthagen/min-sized-rust) for further techniques.

```sh
cargo build --release
forge build --release
```

## House rules

- No comments in source. Names and Markdown carry the meaning.
- No dependencies. The crate is standard library only.
- Keep files near 100 to 200 lines. Split by topic when one grows past that.
- Fix warnings at the cause. Do not add `allow` attributes to hide them.
- Run `forge clean` at the end of a working session. It clears `target/` but leaves the shared store intact.
- Every push and pull request runs the Cargo equivalents of the four checks through `.github/workflows/ci.yml`.
