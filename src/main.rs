use image::{Rgba, RgbaImage};

mod models;
use crate::models::{Obj, Vertex};

type Color = Rgba<u8>;
type Coord = (u32, u32);
const WIDTH: u32 = 2000;
const HEIGHT: u32 = 2000;
const RED: Color = Rgba([255, 0, 0, 255]);

/// Draw (ax, ay) - (bx, by) line with `color` in `framebuffer`.
fn draw_line(
    (mut ax, mut ay): Coord,
    (mut bx, mut by): Coord,
    framebuffer: &mut RgbaImage,
    color: Color,
) {
    let (w, h) = framebuffer.dimensions();

    // transpose to ensure for-loop is on long axis
    let transpose = by.abs_diff(ay) > bx.abs_diff(ax);
    if transpose {
        ((ax, ay), (bx, by)) = ((ay, ax), (by, bx));
    }

    // ensure left-to-right
    if ax > bx {
        ((ax, ay), (bx, by)) = ((bx, by), (ax, ay));
    }

    for tx in ax..=bx {
        let t = (tx - ax) as f32 / (bx - ax) as f32;
        let ty = (ay as f32 + ((by as i32 - ay as i32) as f32 * t)).round() as u32;
        match transpose {
            false if tx < w && ty < h => framebuffer.put_pixel(tx, ty, color),
            true if ty < w && tx < h => framebuffer.put_pixel(ty, tx, color),
            _ => {} // skip if out of bound
        }
    }
}

/// Convert `.obj` vertex (x,y) coordinates to `framebuffer` (x,y) coordinates.
fn convert_coords(v: &Vertex, framebuffer: &RgbaImage) -> Coord {
    let convert_one = |f: f32, s: u32| -> u32 { ((f + 1.0) * (s >> 1) as f32).round() as u32 };
    let (w, h) = framebuffer.dimensions();
    (convert_one(v.x, w), convert_one(v.y, h))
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
        let [v1, v2, v3] = obj.face_vertices(face);
        let v1 = convert_coords(v1, &img);
        let v2 = convert_coords(v2, &img);
        let v3 = convert_coords(v3, &img);
        draw_line(v1, v2, &mut img, RED);
        draw_line(v1, v3, &mut img, RED);
        draw_line(v2, v3, &mut img, RED);
    }

    // note: we use (x,y) from bottom-left
    // `image` use (x,y) from top-left
    image::imageops::flip_vertical_in_place(&mut img);
    img.save("framebuffer.png").unwrap();
}
