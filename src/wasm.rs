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
mod tests {
    use super::*;
    use crate::{Point, Triangle};

    fn sample_model() -> Model {
        let triangle = Triangle {
            corners: [
                Point { x: 10.0, y: 0.0, z: 0.0 },
                Point { x: 0.0, y: 20.0, z: 0.0 },
                Point { x: 0.0, y: 0.0, z: 30.0 },
            ],
        };
        Model { mesh: Mesh::new(vec![triangle]) }
    }

    #[test]
    fn converts_volume_to_cm3() {
        let expected = 1.0;
        assert_eq!(sample_model().volume_cm3(), expected);
    }

    #[test]
    fn lists_width_depth_height_in_order() {
        let expected: Option<Vec<f32>> = Some(vec![10.0, 20.0, 30.0]);
        assert_eq!(sample_model().dimensions(), expected);
    }
}