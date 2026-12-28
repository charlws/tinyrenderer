use glam::Vec3;

mod framebuffer;
mod obj;
mod shader;

use crate::framebuffer::FrameBuffer;
use crate::obj::{Obj, lookat, perspective, viewport};
use crate::shader::Builder;

fn main() {
    let width: u32 = 2000;
    let height: u32 = 2000;

    // camera config (obj coord)
    let eye = Vec3::new(-1.0, 0.0, 2.0);
    let center = Vec3::new(0.0, 0.0, 0.0);
    let up = Vec3::new(0.0, 1.0, 0.0);
    // shading config (obj coord)
    let ambient = 0.1; // [0,1] intensity of ambient light
    let sun = Vec3::new(-1.0, 2.0, 2.0).normalize(); // sun vector (towards sun)
    let exp_specular = 16.0; // exponent for specular term

    let shader = shader::Smooth(shader::Config {
        eye,
        center,
        ambient,
        sun,
        exp_specular,
    });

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
        let [v1, v2, v3] = obj.face_vertices(face);
        let vn = obj.face_normals(face);
        let shader = shader.build([v1, v2, v3], vn);

        let [v1, v2, v3] = [v1, v2, v3]
            .map(|&v| v.extend(1.0)) // homogenize
            .map(|v| perspective((eye - center).length()) * lookat(eye, center, up) * v) // obj coord
            .map(|v| viewport(width / 16, height / 16, width * 7 / 8, height * 7 / 8) * v) // framebuffer coord
            .map(|v| v.truncate() / v.w); // dehomogenize
        framebuffer.rasterize([v1, v2, v3].each_ref(), &shader);
    }

    framebuffer.save("framebuffer.png");
    framebuffer.save_zbuffer("zbuffer.png");
}
