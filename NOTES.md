# STL viewer: where we are

_Last updated: 2026-12-29_

## Goal

Learn Rust and WebAssembly by building an in-browser STL viewer that reports a
model's dimensions and volume. Rust parses the file and does the math; Three.js
will draw the model.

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
| - | Readability pass | Clearer names (`Vec3` became `Point`), sections, comments |

All 10 tests pass. Only binary STL files are supported, not ASCII ones.

Check that everything still works:

```bash
cargo test
cargo run --example inspect -- ~/Prints/utility/modular_desk_organizer_glue_stick.stl
```

Expected: 70784 triangles, 230.47 cm³, 194.00 × 130.00 × 81.70 mm.

## Before Lesson 6

- [ ] Read `src/lib.rs` top to bottom and list any lines that are unclear.
- [x] Make a first commit.

## Next: Lesson 6, Rust in the browser

### 1. Install the tools

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
cargo add wasm-bindgen
```

### 2. Add to `Cargo.toml`

```toml
[lib]
crate-type = ["cdylib", "rlib"]
```

`cdylib` is for WASM; `rlib` keeps `inspect` and the tests working.

### 3. Fill in the blanks

`#[wasm_bindgen]` exposes Rust to JavaScript and generates TypeScript types:

| Rust | What JavaScript sees |
|---|---|
| `&[u8]` | `Uint8Array` |
| `Option<Vec<f32>>` | `Float32Array \| undefined` |
| `Err(JsError)` | A thrown `Error` |

Add `mod wasm;` to `src/lib.rs`, just above `use std::fmt;`. Then create `src/wasm.rs`:

```rust
use crate::Mesh; // `crate` means this project
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Model {
    mesh: Mesh, // no `pub`, so it's private
}

#[wasm_bindgen]
impl Model {
    #[wasm_bindgen(constructor)]
    pub fn new(file_bytes: &[u8]) -> Result<Model, JsError> {
        let mesh = ___; // TODO 1: parse, passing any error up
        Ok(Model { mesh })
    }

    pub fn triangle_count(&self) -> usize {
        self.mesh.triangles.len()
    }

    pub fn volume_cm3(&self) -> f64 {
        ___ // TODO 2: convert mm³ to cm³, as in inspect.rs
    }

    pub fn dimensions(&self) -> Option<Vec<f32>> {
        let size = ___; // TODO 3: get the dimensions, or return None early
        Some(vec![size.width, size.depth, size.height])
    }
}
```

Hint: TODOs 1 and 3 both end in the same character.

### 4. Create `index.html` beside `Cargo.toml`

```html
<!DOCTYPE html>
<meta charset="utf-8">
<title>STL viewer</title>
<input type="file" id="file" accept=".stl">
<pre id="out">Choose an STL file</pre>

<script type="module">
  import init, { Model } from "./pkg/stl_viewer.js";
  await init();

  const out = document.querySelector("#out");
  document.querySelector("#file").addEventListener("change", async (event) => {
    const file = event.target.files[0];
    if (!file) return;
    try {
      const model = new Model(new Uint8Array(await file.arrayBuffer()));
      const size = model.dimensions();
      out.textContent = [
        `${model.triangle_count()} triangles`,
        `${model.volume_cm3().toFixed(2)} cm³`,
        size ? `${[...size].map((n) => n.toFixed(2)).join(" × ")} mm` : "empty model",
      ].join("\n");
      model.free(); // JavaScript owns the Model, so it hands the memory back
    } catch (error) {
      out.textContent = `Error: ${error.message}`;
    }
  });
</script>
```

### 5. Build and serve

```bash
wasm-pack build --target web
python3 -m http.server 8000 --bind 127.0.0.1
```

The first build takes about a minute. Open http://localhost:8000 and choose the glue
stick organizer: the numbers should match the ones above. Then rename a small text
file to end in `.stl` and choose it: the `StlError` message should appear.

## After that

- **Lesson 7:** draw the model with Three.js, passing the triangles from Rust to JavaScript.
- **Ideas for later:** drag and drop, ASCII STL support, a filament weight estimate.
