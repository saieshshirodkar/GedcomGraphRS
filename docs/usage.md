# Usage

## CLI

```sh
forge run -- <input.ged> [output.svg] [scale] [personId]
```

`input.ged` is the only required argument. With no output path the program prints a text summary: canvas size, node counts, and one line per node with its generation, x position, and label.

| Argument | Default | Meaning |
| -------- | ------- | ------- |
| `output.svg` | none | Write an SVG render instead of printing a text summary |
| `scale` | 4 | Pixel scale of the render, clamped to 0.5 through 64 |
| `personId` | auto picked | GEDCOM id to start from, without `@` signs, such as `I3` |

```sh
forge run -- example.ged output.svg 4 I3
forge run -- demo.ged demo.svg 4 I14
forge run -- example.ged
```

An unknown person id prints a warning to stderr and falls back to the first person who has both a parent family and a spouse family, then to the first person in the file. An empty file exits with status 1. An input ending in `.svg` or `.png` is rejected as an input. A `.png` output path is no longer supported; use `.svg`. A non finite or non positive scale prints an error and leaves the file untouched.

## Render settings

The SVG path always uses the same configuration, which mirrors the original renderer:

- 10 ancestor generations, 10 great uncle generations, and 10 descendant generations
- 10 sibling and nephew generations, plus 10 uncle and cousin generations
- spouses, numbers, and duplicate lines on
- left to right layout
- bitmap grouping size 1000

The library uses smaller defaults from `Graph::default`: 3 ancestors, 2 great uncle generations, 3 descendants, 2 sibling and nephew generations, 2 uncle and cousin generations, and right to left layout. Builder methods chain on `&mut Graph`: `max_ancestors`, `max_great_uncles`, `max_descendants`, `max_siblings_nephews`, `max_uncles_cousins`, `display_spouses`, `display_numbers`, `display_duplicate_lines`, and `set_layout_direction`.

## Card sizes

The engine does not measure text itself. The render path measures every person node with the loaded fonts and calls `set_person_size`. When you drive `Graph` directly, set sizes before `init_nodes` or cards lay out at zero width. `set_all_person_sizes` applies one uniform size instead.

The text summary path uses a uniform 60 by 40 fallback when no system font loads. `init_nodes` and `place_nodes` are both idempotent, so calling either twice leaves the layout and SVG unchanged. `start_from` resets the animator first, so walking a second person produces a clean tree.

## Fonts

Text measurement needs TrueType fonts at run time. The loader searches platform directories for known family stems, preferring DejaVu Sans, then Liberation Sans, Noto Sans, FreeSans, Roboto, and common system faces. It accepts `.ttf`, `.otf`, and `.ttc`, reads cmap formats 4 and 12, and falls back to the regular face for bold and italic when no separate face exists.

| Platform | Directories |
| -------- | ----------- |
| Linux | `/usr/share/fonts`, `/usr/local/share/fonts`, plus `TTF`, `liberation`, `liberation2`, `noto`, and `dejavu` subdirectories |
| macOS | `/System/Library/Fonts`, `/System/Library/Fonts/Supplemental`, `/Library/Fonts` |
| Windows | `C:\Windows\Fonts`, `C:\Windows\Fonts\truetype` |

The regular face is embedded in the SVG as an `@font-face` rule when its bytes start with a recognised TrueType or OpenType signature and stay under 6 MB. The `★`, `≈`, and `✛` date symbols come from whichever loaded face has them, falling back across faces per glyph. If no regular face loads, the SVG path exits with status 1.
