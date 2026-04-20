use rand::{rng, RngExt};
use rgb::RGB;
use std::f64::consts::PI;

pub type Color = ultraviolet::vec::Vec3;
pub type Point3 = ultraviolet::vec::Vec3;
pub type Vec3 = ultraviolet::vec::Vec3;

pub trait ColorExt {
    fn to_rgb(self, samples_per_pixel: usize) -> RGB<u8>;
}

impl ColorExt for Color {
    fn to_rgb(self, samples_per_pixel: usize) -> RGB<u8> {
        let scale = 1.0 / (samples_per_pixel as f32);

        let x = (self.x * scale).sqrt();
        let y = (self.y * scale).sqrt();
        let z = (self.z * scale).sqrt();

        let r = (256.0 * x.clamp(0.0, 0.999)) as u8;
        let g = (256.0 * y.clamp(0.0, 0.999)) as u8;
        let b = (256.0 * z.clamp(0.0, 0.999)) as u8;

        RGB::new(r, g, b)
    }
}

pub trait Vec3Ext {
    fn random_unit_vector() -> Vec3;
    fn random_in_unit_sphere() -> Vec3;
    fn random_in_hemisphere(normal: Vec3) -> Vec3;
    fn random_in_unit_disk() -> Vec3;
}

impl Vec3Ext for Vec3 {
    fn random_unit_vector() -> Vec3 {
        let mut rng = rng();
        let a = rng.random_range(0.0..2.0 * (PI as f32));
        let z: f32 = rng.random_range(-1.0..1.0);
        let r = (1.0 - z * z).sqrt();

        Vec3::new(r * a.cos(), r * a.sin(), z)
    }

    fn random_in_unit_sphere() -> Vec3 {
        let mut rng = rng();
        let mut p = Vec3::one();

        while p.mag_sq() >= 1.0 {
            let x = rng.random_range(-1.0..1.0);
            let y = rng.random_range(-1.0..1.0);
            let z = rng.random_range(-1.0..1.0);

            p = Vec3::new(x, y, z);
        }

        p
    }

    fn random_in_hemisphere(normal: Vec3) -> Vec3 {
        let in_unit_sphere = Vec3::random_in_unit_sphere();

        if in_unit_sphere.dot(normal) > 0.0 {
            return in_unit_sphere;
        }

        return -in_unit_sphere;
    }

    fn random_in_unit_disk() -> Vec3 {
        let mut rng = rng();

        loop {
            let p = Vec3::new(
                rng.random_range(-1.0..1.0),
                rng.random_range(-1.0..1.0),
                0.0,
            );
            if p.mag_sq() < 1.0 {
                return p;
            }
        }
    }
}
