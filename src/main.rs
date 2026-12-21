mod framebuffer;
mod obj;
use crate::framebuffer::{FrameBuffer, random_color};
use crate::obj::Obj;

const WIDTH: u32 = 2000;
const HEIGHT: u32 = 2000;

fn main() {
    let mut framebuffer = FrameBuffer::new(WIDTH, HEIGHT);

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
            .map(|v| framebuffer.vertex_from_obj(v));
        framebuffer.draw_triangle(v1, v2, v3, random_color());
        framebuffer.draw_line(v1, v2, random_color());
        framebuffer.draw_line(v1, v3, random_color());
        framebuffer.draw_line(v2, v3, random_color());
    }

    framebuffer.save("framebuffer.png");
}
