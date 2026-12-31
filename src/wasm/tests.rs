use super::*;
use crate::{Point, Triangle};

fn sample_model() -> Model {
    let triangle = Triangle {
        corners: [
            Point {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
            Point {
                x: 0.0,
                y: 20.0,
                z: 0.0,
            },
            Point {
                x: 0.0,
                y: 0.0,
                z: 30.0,
            },
        ],
    };
    Model {
        mesh: Mesh::new(vec![triangle]),
    }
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

#[test]
fn flattens_corner_positions() {
    let expected: Vec<f32> = vec![10.0, 0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 30.0]; // TODO 3
    assert_eq!(sample_model().corner_positions(), expected);
}
