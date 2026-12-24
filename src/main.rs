mod framebuffer;
mod obj;

use crate::framebuffer::{FrameBuffer, grey_scale};
use crate::obj::{Obj, Vertex, lookat, perspective, viewport};

fn main() {
    let width: u32 = 2000;
    let height: u32 = 2000;

    // camera config (obj coord)
    let eye = Vertex::new(-1.0, 0.0, 2.0);
    let center = Vertex::new(0.0, 0.0, 0.0);
    let up = Vertex::new(0.0, 1.0, 0.0);
    // shading config (obj coord)
    let ambient = 0.1; // [0,1] intensity of ambient light
    let sun = Vertex::new(-1.0, 2.0, 2.0).normalize(); // sun vector (towards sun)
    let exp_specular = 16.0; // exponent for specular term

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

        // AB = v2 - v1, AC = v3 - v1
        // faces are ordered so that normal vector points outwards
        let n = (v2 - v1).cross(v3 - v1).normalize(); // normal vector
        let diffuse = n.dot(sun).max(0.0);
        let r = (2.0 * n * (n.dot(sun)) - sun).normalize(); // reflection vector
        let v = (eye - center).normalize(); // viewing vector (towards camera)
        let specular = if diffuse > 0.0 {
            v.dot(r).max(0.0).powf(exp_specular)
        } else {
            0.0 // facing against sun, then no specular light
        };
        let light = ambient + diffuse + specular;
        let color = grey_scale(light);

        let [v1, v2, v3] = [v1, v2, v3]
            .map(|&v| v.extend(1.0)) // homogenize
            .map(|v| perspective((eye - center).length()) * lookat(eye, center, up) * v) // obj coord
            .map(|v| viewport(width / 16, height / 16, width * 7 / 8, height * 7 / 8) * v) // framebuffer coord
            .map(|v| v.truncate() / v.w) // dehomogenize
            .map(|v| v.into());
        framebuffer.rasterize_face(v1, v2, v3, color);
    }

    framebuffer.save("framebuffer.png");
    framebuffer.save_zbuffer("zbuffer.png");
}
