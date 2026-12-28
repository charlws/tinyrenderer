#![allow(dead_code)]

use glam::Vec3;

use crate::framebuffer::{Color, grey_scale};

pub trait Builder {
    /// Given face `f` and normals `vn` in obj coord,
    /// returns a function that returns color of pixel located by `bary`.
    fn build(&self, f: [&Vec3; 3], vn: [&Vec3; 3]) -> impl Shader;
}

pub trait Shader {
    fn fragment(&self, bary: [f32; 3]) -> Color;
}

impl<F: Fn([f32; 3]) -> Color> Shader for F {
    fn fragment(&self, bary: [f32; 3]) -> Color {
        self(bary)
    }
}

pub struct Config {
    pub eye: Vec3,
    pub center: Vec3,
    pub ambient: f32,
    pub sun: Vec3,
    pub exp_specular: f32,
}

/// Basic triangular greyscale shading
pub struct Basic(pub Config);
/// Smooth greyscale shading
pub struct Smooth(pub Config);

impl Builder for Basic {
    fn build(&self, [v1, v2, v3]: [&Vec3; 3], _: [&Vec3; 3]) -> impl Shader {
        let config = &self.0;

        move |[alpha, beta, gamma]: [f32; 3]| -> Color {
            let p = alpha * v1 + beta * v2 + gamma * v3;
            let n = (v2 - v1).cross(v3 - v1).normalize(); // normal vector
            let diffuse = n.dot(config.sun).max(0.0);
            let r = (2.0 * n * (n.dot(config.sun)) - config.sun).normalize(); // reflection vector
            let v = (config.eye - p).normalize(); // viewing vector (towards camera)
            let specular = if diffuse > 0.0 {
                v.dot(r).max(0.0).powf(config.exp_specular)
            } else {
                0.0 // facing against sun, then no specular light
            };
            let light = (config.ambient + 0.4 * diffuse + 0.9 * specular).min(1.0);
            grey_scale(light)
        }
    }
}

impl Builder for Smooth {
    fn build(&self, [v1, v2, v3]: [&Vec3; 3], [n1, n2, n3]: [&Vec3; 3]) -> impl Shader {
        let config = &self.0;

        move |[alpha, beta, gamma]: [f32; 3]| -> Color {
            let p = alpha * v1 + beta * v2 + gamma * v3;
            let n = (alpha * n1 + beta * n2 + gamma * n3).normalize();
            let diffuse = n.dot(config.sun).max(0.0);
            let r = (2.0 * n * (n.dot(config.sun)) - config.sun).normalize(); // reflection vector
            let v = (config.eye - p).normalize(); // viewing vector (towards camera)
            let specular = if diffuse > 0.0 {
                v.dot(r).max(0.0).powf(config.exp_specular)
            } else {
                0.0 // facing against sun, then no specular light
            };
            let light = (config.ambient + 0.4 * diffuse + 0.9 * specular).min(1.0);
            grey_scale(light)
        }
    }
}
