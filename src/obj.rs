#![allow(dead_code)]

use anyhow::{Result, anyhow};
use glam::{Mat4, Vec3};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub struct Obj {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<Face>,
}

pub type Vertex = Vec3;

/// Return modelview matrix looking from `eye` towards `center` with `up` pointing upwards.
#[rustfmt::skip]
pub fn lookat(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let n = (eye-center).normalize();
    let l = up.cross(n).normalize();
    let m = n.cross(l).normalize();
    Mat4::from_cols_array(&[
        l.x, l.y, l.z, 0.0,
        m.x, m.y, m.z, 0.0,
        n.x, n.y, n.z, 0.0,
        0.0, 0.0, 0.0, 1.0
    ]).transpose() * Mat4::from_cols_array(&[
        1.0, 0.0, 0.0, -center.x,
        0.0, 1.0, 0.0, -center.y,
        0.0, 0.0, 1.0, -center.z,
        0.0, 0.0, 0.0, 1.0
    ]).transpose()
}

/// Return perspective matrix for camera with focal length `f`.
#[rustfmt::skip]
pub fn perspective(f: f32) -> Mat4 {
    Mat4::from_cols_array(&[
       1.0, 0.0, 0.0, 0.0,
       0.0, 1.0, 0.0, 0.0,
       0.0, 0.0, 1.0, 0.0,
       0.0, 0.0, -1.0/f, 1.0
    ]).transpose()
}

/// Return viewport project matrix mapping `[-1,1]^2` obj to `w`-`h` framebuffer with `x`-`y` bottom-left.
#[rustfmt::skip]
pub fn viewport(x: u32, y: u32, w: u32, h: u32) -> Mat4 {
    Mat4::from_cols_array(&[
        (w>>1) as f32, 0.0, 0.0, (x+(w>>1)) as f32,
        0.0, (h>>1) as f32, 0.0, (y+(h>>1)) as f32,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]).transpose()
}

pub struct Face {
    pub v1: usize,
    pub v2: usize,
    pub v3: usize,
}

impl Obj {
    /// Load `.obj` file.
    pub fn load<P>(path: P) -> Result<Self>
    where
        P: AsRef<Path>,
    {
        let mut v = Vec::new();
        let mut f = Vec::new();

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        for line in reader.lines() {
            match line?.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["v", x, y, z] => v.push(Vertex {
                    x: x.parse()?,
                    y: y.parse()?,
                    z: z.parse()?,
                }),
                ["f", a, b, c] => {
                    let parse = |s: &str| -> Result<usize> {
                        Ok(s.split("/")
                            .next()
                            .ok_or(anyhow!("cannot parse face"))?
                            .parse()?)
                    };

                    f.push(Face {
                        v1: parse(a)?,
                        v2: parse(b)?,
                        v3: parse(c)?,
                    })
                }
                _ => {}
            }
        }

        Ok(Self {
            vertices: v,
            faces: f,
        })
    }

    /// Return reference to vertices given face.
    pub fn face_vertices(&self, f: &Face) -> [&Vertex; 3] {
        [
            &self.vertices[f.v1 - 1],
            &self.vertices[f.v2 - 1],
            &self.vertices[f.v3 - 1],
        ]
    }
}
