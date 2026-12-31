//! Reads binary STL files and measures the 3D models inside them.
mod wasm;
use std::fmt;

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

// ---------- Reading the STL file format ----------
//
// Bytes 0..80    header (ignored)
// Bytes 80..84   number of triangles
// Bytes 84..     the triangles, 50 bytes each

const TRIANGLES_START: usize = 84;
const BYTES_PER_TRIANGLE: usize = 50;

/// Reads how many triangles the file claims to have, and checks that its size agrees.
fn read_triangle_count(file_bytes: &[u8]) -> Result<u32, StlError> {
    let actual = file_bytes.len() as u64;
    if actual < TRIANGLES_START as u64 {
        return Err(StlError::TooShort { actual });
    }

    let triangle_count = u32::from_le_bytes([
        file_bytes[80],
        file_bytes[81],
        file_bytes[82],
        file_bytes[83],
    ]);
    let expected = TRIANGLES_START as u64 + BYTES_PER_TRIANGLE as u64 * triangle_count as u64;
    if actual != expected {
        return Err(StlError::SizeMismatch { expected, actual });
    }

    Ok(triangle_count)
}

/// Skips bytes 0..12 (the direction the triangle faces) and 48..50 (spare).
fn read_triangle(bytes: &[u8]) -> Triangle {
    Triangle {
        corners: [
            read_point(&bytes[12..24]),
            read_point(&bytes[24..36]),
            read_point(&bytes[36..48]),
        ],
    }
}

fn read_point(bytes: &[u8]) -> Point {
    Point {
        x: read_f32(&bytes[0..4]),
        y: read_f32(&bytes[4..8]),
        z: read_f32(&bytes[8..12]),
    }
}

/// "le" is little-endian: the smallest byte comes first.
fn read_f32(bytes: &[u8]) -> f32 {
    f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

// ---------- Tests ----------

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f32, y: f32, z: f32) -> Point {
        Point { x, y, z }
    }

    /// A triangle whose signed volume is exactly 1.
    fn sample_triangle() -> Triangle {
        Triangle {
            corners: [
                point(6.0, 0.0, 0.0),
                point(0.0, 1.0, 0.0),
                point(0.0, 0.0, 1.0),
            ],
        }
    }

    #[test]
    fn dot_product_adds_matching_fields() {
        let a = point(1.0, 2.0, 3.0);
        let b = point(4.0, 5.0, 6.0);
        assert_eq!(a.dot_product(&b), 32.0);
    }

    #[test]
    fn triangle_has_signed_volume() {
        assert_eq!(sample_triangle().signed_volume(), 1.0);
    }

    #[test]
    fn mesh_volume_adds_up_triangles() {
        let mesh = Mesh::new(vec![sample_triangle(), sample_triangle()]);
        assert_eq!(mesh.volume(), 2.0);
        assert_eq!(mesh.volume(), 2.0); // still usable: volume only borrows
    }

    #[test]
    fn mesh_owns_its_triangles() {
        let triangles = vec![sample_triangle()];
        let mesh = Mesh::new(triangles); // `triangles` moves into the mesh
        assert_eq!(mesh.triangles.len(), 1);
    }

    #[test]
    fn measures_dimensions() {
        let mesh = Mesh::new(vec![sample_triangle()]);
        let expected = Dimensions {
            width: 6.0,
            depth: 1.0,
            height: 1.0,
        };
        assert_eq!(mesh.dimensions(), Some(expected));
    }

    #[test]
    fn empty_mesh_has_no_dimensions() {
        assert_eq!(Mesh::new(vec![]).dimensions(), None);
    }

    #[test]
    fn rejects_short_file() {
        let result = read_triangle_count(&[0; 10]);
        assert_eq!(result, Err(StlError::TooShort { actual: 10 }));
    }

    #[test]
    fn rejects_wrong_size() {
        let mut file = vec![0; 84];
        file[80] = 2; // claims 2 triangles, but contains none
        let error = read_triangle_count(&file).unwrap_err();
        assert_eq!(error.to_string(), "expected 184 bytes, got 84");
    }

    #[test]
    fn counts_triangles() {
        let mut file = vec![0; 184];
        file[80] = 2;
        assert_eq!(read_triangle_count(&file), Ok(2));
    }

    #[test]
    fn parses_corners() {
        let mut file = vec![0; 84 + 12]; // header, count, facing direction
        file[80] = 1;
        for n in 1..=9 {
            file.extend((n as f32).to_le_bytes());
        }
        file.extend([0, 0]); // spare bytes

        let mesh = Mesh::parse(&file).unwrap();
        let [a, b, c] = mesh.triangles[0].corners;
        assert_eq!(a, point(1.0, 2.0, 3.0));
        assert_eq!(b, point(4.0, 5.0, 6.0));
        assert_eq!(c, point(7.0, 8.0, 9.0));
    }
}
