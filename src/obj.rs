#![allow(dead_code)]

use anyhow::{Result, anyhow};
use glam::{Mat3, Vec3};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub struct Obj {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<Face>,
}

pub type Vertex = Vec3;

/// Return `v` rotated counterclockwise for `deg` degrees (viewing from +y).
pub fn rotate(v: &Vertex, deg: f32) -> Vertex {
    Mat3::from_rotation_y(deg.to_radians()) * v
}

/// Return `v` projected onto camera at `(0,0,c)`.
pub fn project(v: &Vertex, c: f32) -> Vertex {
    v / (1.0 - v.z / c)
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
