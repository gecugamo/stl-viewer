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

    /// Every corner of every triangle, as x, y, z, x, y, z, ...
    pub fn corner_positions(&self) -> Vec<f32> {
        let mut positions = Vec::with_capacity(self.mesh.triangles.len() * (3 * 3));
        for triangle in &self.mesh.triangles {
            for corner in &triangle.corners {
                positions.extend([corner.x, corner.y, corner.z]);
            }
        }
        positions
    }
}

#[cfg(test)]
mod tests;
