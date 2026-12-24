#![allow(dead_code)]

use glam::Vec3;
use image::{Rgba, RgbaImage};
use rand::RngExt;
use std::path::Path;

pub type Color = Rgba<u8>;
pub const WHITE: Color = Rgba([255, 255, 255, 255]);
pub const RED: Color = Rgba([255, 0, 0, 255]);
pub const GREEN: Color = Rgba([0, 255, 0, 255]);
pub const BLUE: Color = Rgba([64, 128, 255, 255]);
pub const YELLOW: Color = Rgba([255, 200, 0, 255]);

pub fn random_color() -> Color {
    let mut rng = rand::rng();
    Rgba([
        rng.random_range(0..=255),
        rng.random_range(0..=255),
        rng.random_range(0..=255),
        255,
    ])
}

pub fn grey_scale(x: f32) -> Color {
    let v = (x * 255.0).round() as u8;
    Rgba([v, v, v, 255])
}

#[derive(Copy, Clone)]
pub struct Vertex {
    /// `x` from left->right
    x: u32,
    /// `y` from bottom->top
    y: u32,
    /// Depth (negative -> back, positive -> front)
    z: f32,
}

impl From<Vec3> for Vertex {
    fn from(v: Vec3) -> Vertex {
        Vertex {
            x: v.x as u32,
            y: v.y as u32,
            z: v.z,
        }
    }
}

#[derive(Copy, Clone)]
pub struct IVertex {
    x: i32,
    y: i32,
}

impl From<Vertex> for IVertex {
    fn from(a: Vertex) -> IVertex {
        IVertex {
            x: a.x as i32,
            y: a.y as i32,
        }
    }
}

#[derive(Clone)]
pub struct FrameBuffer {
    /// Underlying `image`
    img: RgbaImage,
    /// Depth buffer: `zbuf[x][y] = z`
    zbuf: Vec<Vec<f32>>,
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
            zbuf: vec![vec![f32::MIN; w as usize]; h as usize],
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

    /// Save zbuffer to `path`.
    pub fn save_zbuffer<P>(&self, path: P)
    where
        P: AsRef<Path>,
    {
        let mut flipped = RgbaImage::new(self.w, self.h);
        for x in 0..self.w {
            for y in 0..self.h {
                let depth = self.zbuf[x as usize][y as usize];
                if depth > f32::MIN {
                    flipped.put_pixel(x, self.h - 1 - y, grey_scale((1.0 + depth) / 2.0));
                }
            }
        }
        flipped.save(path).unwrap();
    }

    /// Set `color` of pixel `a` if depth of `a` >= depth of existing pixel. Skips out-of-bound pixels.
    pub fn put_pixel(&mut self, a: Vertex, color: Color) {
        if a.x < self.w && a.y < self.h && self.zbuf[a.x as usize][a.y as usize] <= a.z {
            self.img.put_pixel(a.x, a.y, color);
            self.zbuf[a.x as usize][a.y as usize] = a.z;
        }
    }

    /// Draw line `a-b` with `color` in the framebuffer.
    pub fn rasterize_line(&mut self, mut a: Vertex, mut b: Vertex, color: Color) {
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
            let tz = a.z + ((b.z - a.z) * t);
            match transpose {
                false => self.put_pixel(
                    Vertex {
                        x: tx,
                        y: ty,
                        z: tz,
                    },
                    color,
                ),
                true => self.put_pixel(
                    Vertex {
                        x: ty,
                        y: tx,
                        z: tz,
                    },
                    color,
                ),
            }
        }
    }

    /// Draw triangle `a-b-c` filled with `color` in the framebuffer.
    pub fn rasterize_face(&mut self, a: Vertex, b: Vertex, c: Vertex, color: Color) {
        // bounding box, tl = top-left, br = bottom-right
        let bboxtl = Vertex {
            x: a.x.min(b.x).min(c.x),
            y: a.y.min(b.y).min(c.y),
            z: 0.0,
        };
        let bboxbr = Vertex {
            x: a.x.max(b.x).max(c.x),
            y: a.y.max(b.y).max(c.y),
            z: 0.0,
        };

        // signed trapezoid formula (without halving) in A-B-C order
        let double_triangle_area = |a: IVertex, b: IVertex, c: IVertex| -> f32 {
            ((b.y - a.y) * (b.x + a.x) + (c.y - b.y) * (c.x + b.x) + (a.y - c.y) * (a.x + c.x))
                as f32
        };
        let total_area_doubled = double_triangle_area(a.into(), b.into(), c.into());
        if total_area_doubled == 0.0 {
            // skip triangle with zero height/base
            return;
        }

        for x in bboxtl.x..=bboxbr.x {
            for y in bboxtl.y..=bboxbr.y {
                // barycentric coordinate for p = alpha * a + beta * b + gamma * c
                // alpha = PBC / ABC, beta = PCA / ABC, gamma = PAB / ABC (i.e. A-B-C cyclic order)
                let mut p = Vertex { x, y, z: 0.0 };
                let alpha = double_triangle_area(p.into(), b.into(), c.into()) / total_area_doubled;
                let beta = double_triangle_area(p.into(), c.into(), a.into()) / total_area_doubled;
                let gamma = double_triangle_area(p.into(), a.into(), b.into()) / total_area_doubled;
                if alpha < 0.0 || beta < 0.0 || gamma < 0.0 {
                    // any ratio < 0 means p is on the other side of the base, so it is outside triangle
                    continue;
                }
                p.z = a.z * alpha + b.z * beta + c.z * gamma; // depth of pixel
                self.put_pixel(p, color);
            }
        }
    }
}
