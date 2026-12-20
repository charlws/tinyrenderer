use anyhow::{Result, anyhow};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Data of object file.
pub struct Obj {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<Face>,
}

/// Vertex with [-1, 1] domain.
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    #[expect(unused, reason = "not there yet")]
    pub z: f32,
}

/// Triangle face with index to vertex.
pub struct Face {
    pub v1: usize,
    pub v2: usize,
    pub v3: usize,
}

impl Obj {
    /// Loads `.obj` file.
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

    /// Returns reference to vertices given face.
    pub fn face_vertices(&self, f: &Face) -> [&Vertex; 3] {
        [
            &self.vertices[f.v1 - 1],
            &self.vertices[f.v2 - 1],
            &self.vertices[f.v3 - 1],
        ]
    }
}
