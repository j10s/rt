use crate::{
    material::Material,
    ray::Ray,
    sphere::Sphere,
    vec3::{Color, Point3, Vec3},
};

use getset::Getters;
use rand::{rng, RngExt};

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

#[derive(new, Getters)]
#[get = "pub"]
pub struct Scene {
    objects: Vec<Box<dyn Hittable>>,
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

impl Hittable for Scene {
    fn hit(&self, r: &Ray, t_min: f32, t_max: f32) -> Option<(HitRecord, &Material)> {
        let mut closest_so_far = t_max;
        let mut result = None;

        for object in self.objects.iter() {
            if let Some((hit_record, material)) = object.hit(r, t_min, closest_so_far) {
                closest_so_far = *hit_record.t();
                result = Some((hit_record, material));
            }
        }

        return result;
    }
}

impl Scene {
    pub fn weekend_cover() -> Self {
        let mut rng = rng();
        let mut scene: Vec<Box<dyn Hittable>> = Vec::new();

        let ground_material = Material::Lambertian(Color::broadcast(0.5));
        scene.push(Box::new(Sphere::new(
            Point3::new(0.0, -1000.0, 0.0),
            1000.0,
            ground_material,
        )));

        for a in -11..11 {
            for b in -11..11 {
                let choose_mat = rng.random::<f32>();
                let center = Point3::new(
                    a as f32 + 0.9 * rng.random::<f32>(),
                    0.2,
                    b as f32 + 0.9 * rng.random::<f32>(),
                );

                if (center - Vec3::new(4.0, 0.2, 0.0)).mag() > 0.9 {
                    let material: Material;

                    if choose_mat < 0.8 {
                        let albedo = Color::new(
                            rng.random::<f32>(),
                            rng.random::<f32>(),
                            rng.random::<f32>(),
                        ) * Color::new(
                            rng.random::<f32>(),
                            rng.random::<f32>(),
                            rng.random::<f32>(),
                        );
                        material = Material::Lambertian(albedo);
                    } else if choose_mat < 0.95 {
                        let albedo = Color::new(
                            rng.random_range(0.5..1.0),
                            rng.random_range(0.5..1.0),
                            rng.random_range(0.5..1.0),
                        );
                        let fuzz = rng.random_range(0.0..0.5);
                        material = Material::Metal(albedo, fuzz);
                    } else {
                        material = Material::Dielectric(1.5);
                    }

                    scene.push(Box::new(Sphere::new(center, 0.2, material)));
                }
            }
        }

        let dielectric = Material::Dielectric(1.5);
        scene.push(Box::new(Sphere::new(Point3::unit_y(), 1.0, dielectric)));

        let lambertian = Material::Lambertian(Color::new(0.4, 0.2, 0.1));
        scene.push(Box::new(Sphere::new(
            Point3::new(-4.0, 1.0, 0.0),
            1.0,
            lambertian,
        )));

        let metal = Material::Metal(Color::new(0.7, 0.6, 0.5), 0.0);
        scene.push(Box::new(Sphere::new(
            Point3::new(4.0, 1.0, 0.0),
            1.0,
            metal,
        )));

        Scene::new(scene)
    }
}
