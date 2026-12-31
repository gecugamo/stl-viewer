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
