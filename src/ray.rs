use crate::{hittable::Hittable, vec3::{Color, Point3, Vec3}};

use getset::Getters;

#[derive(new, Getters)]
#[get = "pub"]
pub struct Ray {
    origin: Point3,
    direction: Vec3
}

impl Ray {
    pub fn at(&self, t: f32) -> Point3 {
        return self.origin + t * self.direction;
    }

    pub fn trace(&self, world: &dyn Hittable, depth: usize) -> Color {
        if depth <= 0 {
            return Color::zero();
        }

        if let Some((rec, material)) = world.hit(&self, 0.001, f32::INFINITY) {
            if let Some((scattered, color)) = material.scatter(&self, &rec) {
                return color * scattered.trace(world, depth - 1);
            }

            return Color::zero();
        }

        let unit_direction = (self.direction()).normalized();
        let t = 0.5 * (unit_direction.y + 1.0);
        return (1.0 - t) * Color::one() + t * Color::new(0.5, 0.7, 1.0);
    }
}
