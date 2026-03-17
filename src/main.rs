use core::f64;
use std::io::{self, Write};

mod color;
mod hittable;
mod hittable_list;
mod ray;
mod sphere;
mod util;
mod vec3;
mod interval;

use color::Color;
use hittable::Hittable;
use hittable_list::HittableList;
use ray::Ray;
use sphere::Sphere;
use vec3::Point3;
use vec3::Vec3;

use crate::interval::Interval;

// Use the linear lerp formula: blendedValue=(1−a)⋅startValue+a⋅endValue
fn ray_color(r: Ray, world: &dyn Hittable) -> Color {
    let ray_t = Interval::new(0.0, f64::INFINITY);
    if let Some(rec) = world.hit(&r, &ray_t) {
        return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
    }

    let unit_direction = vec3::Vec3::unit_vector(r.direction());
    let a = 0.5 * (unit_direction.y + 1.0);
    (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
}

fn main() {
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;
    let mut image_height = (image_width as f64 / aspect_ratio) as i32;
    image_height = image_height.max(1);

    let mut world = HittableList::new();
    world.add(Box::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5)));
    world.add(Box::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0)));

    // Distance from camera to viewport
    let focal_length = 1.0;

    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f64) / (image_height as f64);
    let camera_center = Point3::new(0.0, 0.0, 0.0);

    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);

    // The Y coordinates of images usually increases as it goes downwards,
    // but in this world coordinates, Y is up. To account for this, Y is inverted here,
    // so that the j scanline loop moves downward.
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    // Subdivide the viewport. This calculates how many units we need to move in the world
    // coordinate if we move i or j unit in the image loop.
    let pixel_delta_u = viewport_u / image_width as f64;
    let pixel_delta_v = viewport_v / image_height as f64;

    let viewport_upper_left =
        camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    println!("P3\n{image_width} {image_height}\n255");

    for j in 0..image_height {
        eprint!("\rScanlines remaining: {:3} ", image_height - j);
        io::stderr().flush().unwrap();
        for i in 0..image_width {
            let pixel_center =
                pixel00_loc + (i as f64 * pixel_delta_u) + (j as f64 * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;
            let r = Ray::new(camera_center, ray_direction);

            let pixel_color = ray_color(r, &world);
            color::write_color(pixel_color);
        }
    }

    eprintln!("\nDone.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_color_hit() {
        let mut world = HittableList::new();
        world.add(Box::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5)));

        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let pixel_color = ray_color(r, &world);

        let expected = Color::new(0.5, 0.5, 1.0);

        assert!((pixel_color.x - expected.x).abs() < 1e-10);
        assert!((pixel_color.y - expected.y).abs() < 1e-10);
        assert!((pixel_color.z - expected.z).abs() < 1e-10);
    }

    #[test]
    fn test_ray_color_sky_top() {
        let world = HittableList::new();

        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let pixel_color = ray_color(r, &world);

        let expected_blue = Color::new(0.5, 0.7, 1.0);

        assert!((pixel_color.x - expected_blue.x).abs() < 1e-10);
        assert!((pixel_color.y - expected_blue.y).abs() < 1e-10);
        assert!((pixel_color.z - expected_blue.z).abs() < 1e-10);
    }

    #[test]
    fn test_ray_color_sky_bottom() {
        let world = HittableList::new();

        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let pixel_color = ray_color(r, &world);

        let expected_white = Color::new(1.0, 1.0, 1.0);

        assert!((pixel_color.x - expected_white.x).abs() < 1e-10);
        assert!((pixel_color.y - expected_white.y).abs() < 1e-10);
        assert!((pixel_color.z - expected_white.z).abs() < 1e-10);
    }
}
