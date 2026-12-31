use crate::{Point, StlError, Triangle};

// ---------- Reading the STL file format ----------
//
// Bytes 0..80    header (ignored)
// Bytes 80..84   number of triangles
// Bytes 84..     the triangles, 50 bytes each

pub(crate) const TRIANGLES_START: usize = 84;
pub(crate) const BYTES_PER_TRIANGLE: usize = 50;

/// Reads how many triangles the file claims to have, and checks that its size agrees.
pub(crate) fn read_triangle_count(file_bytes: &[u8]) -> Result<u32, StlError> {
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
pub(crate) fn read_triangle(bytes: &[u8]) -> Triangle {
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
