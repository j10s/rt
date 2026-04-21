use crate::{
    material::Material,
    ray::Ray,
    vec3::{Point3, Vec3},
};

use getset::Getters;

pub trait Hittable: Sync {
    fn hit(&self, r: &Ray, t_min: f32, t_max: f32) -> Option<(HitRecord, &Material)>;
}

#[derive(new, Getters)]
#[get = "pub"]
pub struct HitRecord {
    p: Point3,
    t: f32,
    #[new(default)]
    front_face: bool,
    #[new(default)]
    normal: Vec3,
}

impl HitRecord {
    pub fn set_face_normal(&mut self, r: &Ray, outward_normal: Vec3) {
        self.front_face = (*r.direction()).dot(outward_normal) < 0.0;
        self.normal = if self.front_face {
            outward_normal
        } else {
            -(outward_normal)
        }
    }
}
