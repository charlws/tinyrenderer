use image::{Rgba, RgbaImage};
use std::path::Path;

pub type Color = Rgba<u8>;
#[expect(unused, reason = "not there yet")]
pub const WHITE: Color = Rgba([255, 255, 255, 255]);
pub const RED: Color = Rgba([255, 0, 0, 255]);
#[expect(unused, reason = "not there yet")]
pub const GREEN: Color = Rgba([0, 255, 0, 255]);
#[expect(unused, reason = "not there yet")]
pub const BLUE: Color = Rgba([64, 128, 255, 255]);
#[expect(unused, reason = "not there yet")]
pub const YELLOW: Color = Rgba([255, 200, 0, 255]);

#[derive(Copy, Clone)]
pub struct Vertex {
    x: u32,
    y: u32,
}

impl Vertex {
    /// Create a vertex.
    #[expect(unused, reason = "debug function")]
    pub fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone)]
pub struct FrameBuffer {
    /// Underlying `image`
    img: RgbaImage,
    /// Width
    w: u32,
    /// Height
    h: u32,
}

impl FrameBuffer {
    /// Create a new framebuffer.
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            img: RgbaImage::new(w, h),
            w,
            h,
        }
    }

    /// Save framebuffer to `path`.
    pub fn save<P>(&self, path: P)
    where
        P: AsRef<Path>,
    {
        // note: we use (x,y) from bottom-left, but `image` uses (x,y) from top-left
        let flipped = image::imageops::flip_vertical(&self.img);
        flipped.save(path).unwrap();
    }

    /// Convert `.obj` vertex `v` to framebuffer vertex.
    pub fn vertex_from_obj(&self, v: &crate::obj::Vertex) -> Vertex {
        let cvt = |f: f32, s: u32| -> u32 { ((f + 1.0) * (s >> 1) as f32).round() as u32 };
        Vertex {
            x: cvt(v.x, self.w),
            y: cvt(v.y, self.h),
        }
    }

    /// Set `color` of pixel `a` in the framebuffer.
    pub fn set_pixel(&mut self, a: Vertex, color: Color) {
        self.img.put_pixel(a.x, a.y, color)
    }

    /// Draw line `a-b` with `color` in the framebuffer.
    pub fn draw_line(&mut self, mut a: Vertex, mut b: Vertex, color: Color) {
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
                false if tx < self.w && ty < self.h => {
                    self.set_pixel(Vertex { x: tx, y: ty }, color)
                }
                true if ty < self.w && tx < self.h => {
                    self.set_pixel(Vertex { x: ty, y: tx }, color)
                }
                _ => {} // skip if out of bound
            }
        }
    }
}
