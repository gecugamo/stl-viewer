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
        let mesh = Mesh::parse(file_bytes)?;
        Ok(Model { mesh })
    }

    pub fn triangle_count(&self) -> usize {
        self.mesh.triangles.len()
    }

    pub fn volume_cm3(&self) -> f64 {
        self.mesh.volume() / 1000.0
    }

    pub fn dimensions(&self) -> Option<Vec<f32>> {
        let size = self.mesh.dimensions()?;
        Some(vec![size.width, size.depth, size.height])
    }
}

#[cfg(test)]
mod tests;
