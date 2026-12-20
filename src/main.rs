use image::{Rgba, RgbaImage};

mod models;
use crate::models::{Obj, Vertex};

#[derive(Copy, Clone)]
struct Point {
    x: u32,
    y: u32,
}
type Color = Rgba<u8>;
const WIDTH: u32 = 2000;
const HEIGHT: u32 = 2000;
const RED: Color = Rgba([255, 0, 0, 255]);

/// Draw `a-b` line with `color` in `framebuffer`.
fn draw_line(mut a: Point, mut b: Point, framebuffer: &mut RgbaImage, color: Color) {
    let (w, h) = framebuffer.dimensions();

    // transpose to ensure for-loop is on long axis
    let transpose = b.y.abs_diff(a.y) > b.x.abs_diff(a.x);
    if transpose {
        ((a.x, a.y), (b.x, b.y)) = ((a.y, a.x), (b.y, b.x));
    }

    // ensure left-to-right
    if a.x > b.x {
        (a, b) = (b, a);
    }

    for tx in a.x..=b.x {
        let t = (tx - a.x) as f32 / (b.x - a.x) as f32;
        let ty = (a.y as f32 + ((b.y as i32 - a.y as i32) as f32 * t)).round() as u32;
        match transpose {
            false if tx < w && ty < h => framebuffer.put_pixel(tx, ty, color),
            true if ty < w && tx < h => framebuffer.put_pixel(ty, tx, color),
            _ => {} // skip if out of bound
        }
    }
}

/// Convert `.obj` vertex (x,y) to `framebuffer` point (x,y).
fn vertex2point(v: &Vertex, framebuffer: &RgbaImage) -> Point {
    let convert_one = |f: f32, s: u32| -> u32 { ((f + 1.0) * (s >> 1) as f32).round() as u32 };
    let (w, h) = framebuffer.dimensions();
    Point {
        x: convert_one(v.x, w),
        y: convert_one(v.y, h),
    }
}

fn main() {
    let mut img = RgbaImage::new(WIDTH, HEIGHT);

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
        let [v1, v2, v3] = obj.face_vertices(face).map(|v| vertex2point(v, &img));
        draw_line(v1, v2, &mut img, RED);
        draw_line(v1, v3, &mut img, RED);
        draw_line(v2, v3, &mut img, RED);
    }

    // note: we use (x,y) from bottom-left
    // `image` use (x,y) from top-left
    image::imageops::flip_vertical_in_place(&mut img);
    img.save("framebuffer.png").unwrap();
}
