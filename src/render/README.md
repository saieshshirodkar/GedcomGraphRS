# render

Text measurement and SVG output. This folder owns stage 2 and stage 5 of the pipeline described in [docs/architecture.md](../../docs/architecture.md).

## Font reading

| File | Contents |
| ---- | -------- |
| `font_read.rs` | Bounds checked big endian readers and the sfnt directory walk |
| `font_cmap.rs` | cmap format 4 and format 12 lookup |
| `font_file.rs` | `Font`, table offsets, advances, glyph bounds |
| `font_simple.rs` | Glyph outline decoding, including composite glyphs |
| `font_draw.rs` | Platform font discovery, `Fonts`, `Style`, text measurement |

Every offset from a font file is checked before it is used. A truncated or corrupt face returns `None` instead of panicking, and outline decoding has a depth cap for composite glyphs. `Fonts` loads regular, bold, and italic faces, falls back to regular for missing styles, and tries each loaded face when a glyph is absent.

## Text and size

| File | Contents |
| ---- | -------- |
| `theme.rs` | Colour palette, `Scale`, padding and line height values |
| `texts.rs` | Given name, title, and date line construction |
| `measure.rs` | `measure_all`, person card sizing from text and scale |

`texts.rs` owns the `★`, `≈`, and `✛` date prefixes and the rule that shares a line between short birth and death dates. `measure_all` writes sizes through `Graph::set_person_size`, so it must run before `init_nodes`.

## SVG output

| File | Contents |
| ---- | -------- |
| `svg.rs` | `render_svg`: background, lines, bonds, duplicate connectors, card handoff |
| `svg_cards.rs` | Cards, death ribbons, names, titles, dates, mini counts |
| `svg_text.rs` | `Ink`, `push_text_el`, border colour, truncation |
| `svg_fmt.rs` | Float rounding, hex colour, alpha, XML escaping |
| `embed.rs` | Base64 `@font-face` embedding for the regular face |

`render_svg` scales and offsets every placed coordinate, then emits deterministic strings. It embeds the regular face when the bytes carry a recognised TrueType or OpenType signature and stay under 6 MB. `push_fx1` and `push_fx0` round with the same rule as the original renderer and fall back to standard formatting for extreme values.

## Invariants

- No font read panics, whatever the file contains.
- Measurement and drawing use the same `Scale` and the same text helpers, so widths match the emitted glyphs.
- Output for a given graph, fonts, and scale is stable, which `tests/state_idempotency.rs` checks.
- XML special characters in names, titles, and dates are escaped at the point of writing.

## Change guide

New visual content goes in `svg_cards.rs` or `svg_text.rs`; new font handling goes in the `font_*` files. Keep number formatting in `svg_fmt.rs` so every emitted attribute rounds the same way.
