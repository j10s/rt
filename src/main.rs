#[macro_use]
extern crate derive_new;

mod app;
mod camera;
mod hittable;
mod image;
mod material;
mod ray;
mod scene;
mod sphere;
mod vec3;

use app::Opts;
use camera::Camera;
use image::Image;
use scene::Scene;
use vec3::*;

use indicatif::{ParallelProgressIterator, ProgressBar};
use rand::{rng, RngExt};
use rayon::prelude::*;
use structopt::StructOpt;

fn main() {
    const ASPECT_RATIO: f32 = 16.0 / 9.0;
    const IMAGE_WIDTH: usize = 384;
    const IMAGE_HEIGHT: usize = (IMAGE_WIDTH as f32 / ASPECT_RATIO) as usize;
    const SAMPLES_PER_PIXEL: usize = 100;
    const MAX_DEPTH: usize = 50;

    let opts = Opts::from_args();
    let progress_bar = if opts.progress {
        ProgressBar::new((IMAGE_HEIGHT * IMAGE_WIDTH) as u64)
    } else {
        ProgressBar::hidden()
    };

    let scene = Scene::weekend_cover();
    let mut image = Image::new(IMAGE_HEIGHT, IMAGE_WIDTH);
    let camera = Camera::new(
        Point3::new(13.0, 2.0, 3.0), //look_from
        Point3::zero(),              //look_at
        Vec3::unit_y(),              //v_up
        20.0,                        //v_fov
        ASPECT_RATIO,
        0.1,  //aperture
        10.0, //focus_distance
    );

    image
        .pixels_mut()
        .par_iter_mut()
        .enumerate()
        .progress_with(progress_bar)
        .for_each(|(i, pixel)| {
            let x = i % IMAGE_WIDTH;
            let y = IMAGE_HEIGHT - (i / IMAGE_WIDTH);

            let mut rng = rng();
            let mut color = Color::zero();

            for _ in 0..SAMPLES_PER_PIXEL {
                let u = (x as f32 + rng.random::<f32>()) / (IMAGE_WIDTH as f32 - 1.0);
                let v = (y as f32 + rng.random::<f32>()) / (IMAGE_HEIGHT as f32 - 1.0);

                let r = camera.get_ray(u, v);
                color += r.trace(&scene, MAX_DEPTH);
            }

            *pixel = color.to_rgb(SAMPLES_PER_PIXEL);
        });

    image.save(opts.output).unwrap();
}
