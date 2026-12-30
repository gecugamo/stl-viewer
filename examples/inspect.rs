use std::error::Error;
use stl_viewer::Mesh;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("usage: inspect <file.stl>")?;
    let bytes = std::fs::read(&path)?;
    let mesh = Mesh::parse(&bytes)?;

    println!("{} triangles", mesh.triangles.len());
    println!("{:.2} cm³", mesh.volume() / 1000.0);

    match mesh.dimensions() {
        Some(size) => println!(
            "{:.2} × {:.2} × {:.2} mm",
            size.width, size.depth, size.height
        ),
        None => println!("empty model"),
    }

    Ok(())
}
