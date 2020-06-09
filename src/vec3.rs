use rand::{Rng, thread_rng};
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

        let r = (256.0 * clamp(x, 0.0, 0.999)) as u8;
        let g = (256.0 * clamp(y, 0.0, 0.999)) as u8;
        let b = (256.0 * clamp(z, 0.0, 0.999)) as u8;

        RGB::new(r, g, b)
    }
}

pub trait Vec3Ext {
    fn random_unit_vector() -> Vec3;
    fn random_in_unit_sphere() -> Vec3;
    fn random_in_hemisphere(normal: Vec3) -> Vec3;
    fn random_in_unit_disk() -> Vec3;
    fn refract(self, normal: Vec3, eta: f32) -> Vec3;
}

impl Vec3Ext for Vec3 {
    fn random_unit_vector() -> Vec3 {
        let mut rng = thread_rng();
        let a = rng.gen_range(0.0, 2.0 * (PI as f32));
        let z: f32 = rng.gen_range(-1.0, 1.0);
        let r = (1.0 - z*z).sqrt();

        Vec3::new(r * a.cos(), r * a.sin(), z)
    }

    fn random_in_unit_sphere() -> Vec3 {
        let mut rng = thread_rng();
        let mut p = Vec3::one();

        while p.mag_sq() >= 1.0 {
            let x = rng.gen_range(-1.0, 1.0);
            let y = rng.gen_range(-1.0, 1.0);
            let z = rng.gen_range(-1.0, 1.0);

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
        let mut rng = thread_rng();

        loop {
            let p = Vec3::new(rng.gen_range(-1.0, 1.0), rng.gen_range(-1.0, 1.0), 0.0);
            if p.mag_sq() < 1.0 {
                return p;
            }
        }
    }

    fn refract(self, normal: Vec3, eta: f32) -> Vec3 {
        let n = normal;
        let i = self;
        let ndi = n.dot(i);
        let k = 1.0 - eta * eta * (1.0 - ndi * ndi);
        if k < 0.0 {
            Vec3::zero()
        } else {
            i * eta - (eta * ndi + k.sqrt()) * n
        }
    }
}

fn clamp(x: f32, min: f32, max: f32) -> f32 {
    if x < min { return min };
    if x > max { return max };
    x
}
