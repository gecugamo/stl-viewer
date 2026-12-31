# STL viewer: where we are

_Last updated: 2026-12-31_

## Goal

Learn Rust and WebAssembly by building an in-browser STL viewer that reports a
model's dimensions and volume. Rust parses the file and does the math; Three.js
draws the model.

## How we're working

- Codecademy style: a short concept, code with blanks to fill in, then stop and check.
- Give hints before answers.
- Compare each new concept with TypeScript and Ruby.
- Prefer plain, descriptive names over math or Rust jargon.

**To resume:** start Claude Code in `~/Projects/stl-viewer` and say
"Read NOTES.md and let's continue."

## Done

| Lesson | Topic | What it added |
|---|---|---|
| 1 | Structs and methods | `Point`, `Triangle`, `signed_volume` |
| 2 | Ownership | `Mesh`, `volume` |
| 3 | Enums and errors | `StlError`, `read_triangle_count` |
| 4 | The `?` operator | `Mesh::parse`, `examples/inspect.rs` |
| 5 | `Option` and `mut` | `dimensions` |
| 6 | Rust in the browser | `Model` in `src/wasm/mod.rs`, `index.html` |
| 7 | Drawing the model | `corner_positions`, the Three.js viewer in `index.html` |
| - | Readability pass | Clearer names (`Vec3` became `Point`), sections, comments |

All 13 tests pass. Only binary STL files are supported, not ASCII ones.

Check that everything still works:

```bash
cargo test
cargo run --example inspect -- ~/Prints/utility/modular_desk_organizer_glue_stick.stl
```

Expected: 70784 triangles, 230.47 cm³, 194.00 × 130.00 × 81.70 mm.

## Run it in the browser

Tools, once per machine:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
```

Build and serve:

```bash
wasm-pack build --target web
python3 -m http.server 8000 --bind 127.0.0.1
```

Open http://localhost:8000 and choose the glue stick organizer: the numbers should
match the ones above. A text file renamed to end in `.stl` should show the `StlError`
message. Run `wasm-pack build` again after changing any Rust code.

## Next

- **Lesson 8:** estimate filament weight for PLA and PETG, using an `enum` with methods and `match`.
- **Small fix:** clear the old model from the page when a bad file is chosen.
- **Ideas for later:** drag and drop, ASCII STL support.
