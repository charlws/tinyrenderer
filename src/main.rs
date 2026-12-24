mod framebuffer;
mod obj;

use crate::framebuffer::{FrameBuffer, random_color};
use crate::obj::{Obj, Vertex, lookat, perspective, viewport};

fn main() {
    let width: u32 = 2000;
    let height: u32 = 2000;
    let eye = Vertex::new(-1.0, 0.0, 2.0);
    let center = Vertex::new(0.0, 0.0, 0.0);
    let up = Vertex::new(0.0, 1.0, 0.0);

    let mut framebuffer = FrameBuffer::new(width, height);

    let args: Vec<String> = std::env::args().collect();
    let obj = Obj::load(args.get(1).unwrap_or_else(|| {
        eprintln!("Usage: tinyrenderer <obj-file>");
        std::process::exit(1);
    }))
    .unwrap_or_else(|e| {
        eprintln!("Unable to parse obj file: {e}");
        std::process::exit(1);
    });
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
        framebuffer.rasterize_face(v1, v2, v3, random_color());
    }

    framebuffer.save("framebuffer.png");
    framebuffer.save_zbuffer("zbuffer.png");
}
