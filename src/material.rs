use crate::{ray::Ray, hittable::HitRecord, vec3::*};

use rand::{Rng, thread_rng};

pub enum Material {
    Lambertian(Color),
    Metal(Color, f32),
    Dielectric(f32)
}

impl Material {
    pub fn scatter(&self, r: &Ray, rec: &HitRecord) -> Option<(Ray, Color)> {
        match self {
            Material::Lambertian(attenuation) => {
                let scatter_direction = *rec.normal() + Vec3::random_unit_vector();
                return Some((Ray::new(*rec.p(), scatter_direction), *attenuation));
            },
            Material::Metal(attenuation, f) => {
                let fuzziness = if *f < 1.0 { *f } else { 1.0 };
                let reflected = (*r.direction()).normalized().reflected(*rec.normal());
                let scattered = Ray::new(*rec.p(), reflected + fuzziness * Vec3::random_in_unit_sphere());

                if scattered.direction().dot(*rec.normal()) > 0.0 {
                    return Some((scattered, *attenuation))
                }

                return None;
            },
            Material::Dielectric(ior) => {
                let attenuation = Color::one();
                let eta = if *rec.front_face() { 1.0 / *ior } else { *ior };

                let unit_direction = (*r.direction()).normalized();
                let cos_theta = 1.0f32.min((-unit_direction).dot(*rec.normal()));
                let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

                if eta * sin_theta > 1.0 {
                    let reflected = unit_direction.reflected(*rec.normal());
                    let scattered = Ray::new(*rec.p(), reflected);
                    return Some((scattered, attenuation));
                }

                let reflect_prob = schlick(cos_theta, eta);
                if thread_rng().gen::<f32>() < reflect_prob {
                    let reflected = unit_direction.reflected(*rec.normal());
                    let scattered = Ray::new(*rec.p(), reflected);
                    return Some((scattered, attenuation));
                }

                //TODO wait for new library release with fix
                //let refracted = unit_direction.refracted(*rec.normal(), eta);
                let refracted = unit_direction.refract(*rec.normal(), eta);
                let scattered = Ray::new(*rec.p(), refracted);
                return Some((scattered, attenuation));
            }
        }
    }
}

fn schlick(cosine: f32, idx: f32) -> f32 {
    let mut r0 = (1.0 - idx) / (1.0 + idx);
    r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}
