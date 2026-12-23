mod framebuffer;
mod obj;

use crate::framebuffer::{FrameBuffer, random_color};
use crate::obj::{Obj, Vertex, lookat, perspective, viewport};

const FILENAME: &str = if cfg!(feature = "zbuffer") {
    "zbuffer.png"
} else {
    "framebuffer.png"
};

fn main() {
    let width: u32 = 2000;
    let height: u32 = 2000;
    let eye = Vertex::new(-1.0, 0.0, 2.0);
    let center = Vertex::new(0.0, 0.0, 0.0);
    let up = Vertex::new(0.0, 1.0, 0.0);

    let mut framebuffer = FrameBuffer::new(width, height);

    let obj = Obj::load(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/obj/diablo3_pose/diablo3_pose.obj"
    ))
    .map_err(|e| {
        eprintln!("Unable to parse obj file: {e}");
        std::process::exit(1);
    })
    .unwrap();
    for face in obj.faces.iter() {
        let [v1, v2, v3] = obj
            .face_vertices(face)
            .map(|&v| v.extend(1.0)) // homogenize
            .map(|v| {
                viewport(width / 16, height / 16, width * 7 / 8, height * 7 / 8)
                    * perspective((eye - center).length())
                    * lookat(eye, center, up)
                    * v
            })
            .map(|v| v.truncate() / v.w) // dehomogenize
            .map(|v| v.into());
        framebuffer.draw_triangle(v1, v2, v3, random_color());
    }

    framebuffer.save(FILENAME);
}
