#![allow(dead_code)]

use glam::Vec3;
use image::{Rgba, RgbaImage};
use rand::RngExt;
use std::path::Path;

use crate::shader::Shader;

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
    pub fn put_pixel(&mut self, v: Vec3, color: Color) {
        let (x, y) = (v.x as u32, v.y as u32);
        if x < self.w && y < self.h && self.zbuf[x as usize][y as usize] <= v.z {
            self.img.put_pixel(x, y, color);
            self.zbuf[x as usize][y as usize] = v.z;
        }
    }

    /// Draw face `f` with normals `vn` filled by `shader`.
    pub fn rasterize(&mut self, [v1, v2, v3]: [&Vec3; 3], shader: &impl Shader) {
        // bounding box, tl = top-left, br = bottom-right
        let bboxtl = Vec3::new(v1.x.min(v2.x).min(v3.x), v1.y.min(v2.y).min(v3.y), 0.0);
        let bboxbr = Vec3::new(v1.x.max(v2.x).max(v3.x), v1.y.max(v2.y).max(v3.y), 0.0);

        // signed trapezoid formula (without halving) in A-B-C order
        let double_triangle_area = |a: &Vec3, b: &Vec3, c: &Vec3| -> f32 {
            (b.y - a.y) * (b.x + a.x) + (c.y - b.y) * (c.x + b.x) + (a.y - c.y) * (a.x + c.x)
        };
        let total_area_doubled = double_triangle_area(v1, v2, v3);
        if total_area_doubled == 0.0 {
            // skip triangle with zero height/base
            return;
        }

        for x in bboxtl.x as u32..=bboxbr.x as u32 {
            for y in bboxtl.y as u32..=bboxbr.y as u32 {
                // barycentric coordinate for p = alpha * a + beta * b + gamma * c
                // alpha = PBC / ABC, beta = PCA / ABC, gamma = PAB / ABC (i.e. A-B-C cyclic order)
                let mut p = Vec3::new(x as f32, y as f32, 0.0);
                let alpha = double_triangle_area(&p, v2, v3) / total_area_doubled;
                let beta = double_triangle_area(&p, v3, v1) / total_area_doubled;
                let gamma = double_triangle_area(&p, v1, v2) / total_area_doubled;
                if alpha < 0.0 || beta < 0.0 || gamma < 0.0 {
                    // any ratio < 0 means p is on the other side of the base, so it is outside triangle
                    continue;
                }
                p.z = v1.z * alpha + v2.z * beta + v3.z * gamma; // depth of pixel
                self.put_pixel(p, shader.fragment([alpha, beta, gamma]));
            }
        }
    }
}
