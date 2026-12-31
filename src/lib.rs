//! Reads binary STL files and measures the 3D models inside them.
mod stl_format;
mod wasm;

use std::fmt;
use stl_format::{BYTES_PER_TRIANGLE, TRIANGLES_START, read_triangle, read_triangle_count};

// ---------- Shapes ----------

/// A position in 3D space, in millimeters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point {
    /// Combines two points into a third, at right angles to both (math: a × b).
    pub fn cross_product(&self, other: &Point) -> Point {
        Point {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    /// Multiplies matching fields and adds the results (math: a · b).
    pub fn dot_product(&self, other: &Point) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

/// One flat face of a model.
#[derive(Debug)]
pub struct Triangle {
    pub corners: [Point; 3],
}

impl Triangle {
    /// Volume of the pyramid between this triangle and the origin (0, 0, 0).
    /// It is negative when the triangle faces the origin, so that adding up
    /// every triangle cancels out the space outside the model.
    pub fn signed_volume(&self) -> f32 {
        let [a, b, c] = &self.corners;
        a.dot_product(&b.cross_product(c)) / 6.0
    }
}

/// The size of the box that a model fits inside, in millimeters.
#[derive(Debug, PartialEq)]
pub struct Dimensions {
    pub width: f32,  // x
    pub depth: f32,  // y
    pub height: f32, // z
}

/// A whole 3D model: a surface made of triangles.
#[derive(Debug)]
pub struct Mesh {
    pub triangles: Vec<Triangle>,
}

impl Mesh {
    pub fn new(triangles: Vec<Triangle>) -> Mesh {
        Mesh { triangles }
    }

    /// Builds a mesh from the contents of a binary STL file.
    pub fn parse(file_bytes: &[u8]) -> Result<Mesh, StlError> {
        let triangle_count = read_triangle_count(file_bytes)?;
        let mut triangles = Vec::with_capacity(triangle_count as usize);

        for triangle_bytes in file_bytes[TRIANGLES_START..].chunks_exact(BYTES_PER_TRIANGLE) {
            triangles.push(read_triangle(triangle_bytes));
        }

        Ok(Mesh::new(triangles))
    }

    /// Volume in cubic millimeters.
    pub fn volume(&self) -> f64 {
        let mut total = 0.0;
        for triangle in &self.triangles {
            // f64 limits rounding error over many triangles
            total += triangle.signed_volume() as f64;
        }
        total.abs()
    }

    /// Returns `None` if the mesh has no triangles.
    pub fn dimensions(&self) -> Option<Dimensions> {
        let first_corner = self.triangles.first()?.corners[0];
        let mut min = first_corner;
        let mut max = first_corner;

        for triangle in &self.triangles {
            for corner in &triangle.corners {
                min.x = min.x.min(corner.x);
                min.y = min.y.min(corner.y);
                min.z = min.z.min(corner.z);

                max.x = max.x.max(corner.x);
                max.y = max.y.max(corner.y);
                max.z = max.z.max(corner.z);
            }
        }

        Some(Dimensions {
            width: max.x - min.x,
            depth: max.y - min.y,
            height: max.z - min.z,
        })
    }
}

// ---------- Errors ----------

/// Everything that can be wrong with an STL file.
#[derive(Debug, PartialEq)]
pub enum StlError {
    TooShort { actual: u64 },
    SizeMismatch { expected: u64, actual: u64 },
}

/// Lets `?` convert our error into a general-purpose one.
impl std::error::Error for StlError {}

/// The message people see, like `to_s` in Ruby.
impl fmt::Display for StlError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StlError::TooShort { actual } => {
                write!(
                    f,
                    "file is only {actual} bytes, but needs at least {TRIANGLES_START}"
                )
            }
            StlError::SizeMismatch { expected, actual } => {
                write!(f, "expected {expected} bytes, got {actual}")
            }
        }
    }
}

#[cfg(test)]
mod tests;
