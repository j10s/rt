use crate::{hittable::{HitRecord, Hittable}, material::Material, ray::Ray, vec3::Point3};

#[derive(new)]
pub struct Sphere {
    center: Point3,
    radius: f32,
    material: Material
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, t_min: f32, t_max: f32) -> Option<(HitRecord, &Material)> {
        let oc = *r.origin() - self.center;
        let a = r.direction().mag_sq();
        let half_b = oc.dot(*r.direction());
        let c = oc.mag_sq() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant.is_sign_positive() {
            let root = discriminant.sqrt();
            let mut temp = (-half_b - root) / a;

            if temp < t_max && temp > t_min {
                let mut rec = HitRecord::new(r.at(temp), temp);
                let outward_normal = (*rec.p() - self.center) / self.radius;
                rec.set_face_normal(r, outward_normal);
                return Some((rec, &self.material));
            }

            temp = (-half_b + root) / a;
            if temp < t_max && temp > t_min {
                let mut rec = HitRecord::new(r.at(temp), temp);
                let outward_normal = (*rec.p() - self.center) / self.radius;
                rec.set_face_normal(r, outward_normal);
                return Some((rec, &self.material));
            }
        }

        return None;
    }
}
