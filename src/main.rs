use std::io::{self, Write};

mod color;
mod ray;
mod vec3;

use color::Color;
use ray::Ray;
use vec3::Point3;
use vec3::Vec3;

// Based on the sphere intersection equation, we end up with a quadratic formula.
// Using the quadratic formula's discriminant, we can then figure out if the ray intersects
// with the sphere by checking the solution of the discriminant. If it's negative,
// it has no roots/solution and therefore the ray does not intersect with sphere. If it's zero,
// then there is 1 root/solution meaning it barely touches the sphere. If it has 2 roots/solutions,
// then ray lies somewhere in the sphere.
// Note to self: While we could use this formula in shader code, learn to use signed
// distance functions instead.
fn hit_sphere(center: Point3, radius: f64, r: &Ray) -> f64 {
    let origin_center = center - r.origin();
    let a = Vec3::dot(r.direction(), r.direction());
    let b = -2.0 * Vec3::dot(r.direction(), origin_center);
    let c = Vec3::dot(origin_center, origin_center) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;

    // Return -1.0 if it's a miss, otherwise return the solution to the quadratic equation
    if discriminant < 0.0 {
        -1.0
    } else {
        (-b - discriminant.sqrt()) / (2.0 * a)
    }
}

// Use the linear lerp formula: blendedValue=(1−a)⋅startValue+a⋅endValue
fn ray_color(r: Ray) -> Color {
    let t = hit_sphere(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        },
        0.5,
        &r,
    );

    if t > 0.0 {
        // The formula for the normal vector here is the ray point minus the center.
        // The value of the surface normal is between -1.0 and 1.0
        let normal_vector = Vec3::unit_vector(r.at(t) - Vec3::new(0.0, 0.0, -1.0));
        return 0.5
            * Color::new(
                normal_vector.x + 1.0,
                normal_vector.y + 1.0,
                normal_vector.z + 1.0,
            );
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

            let pixel_color = ray_color(r);
            color::write_color(pixel_color);
        }
    }

    eprintln!("\nDone.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hit_sphere() {
        let center = Point3::new(0.0, 0.0, -1.0);
        let radius = 0.5;

        let ray_direct = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let t = hit_sphere(center, radius, &ray_direct);
        assert!(t > 0.0, "Ray should have hit the sphere");
        assert!((t - 0.5).abs() < 1e-10, "Hit distance should be 0.5");

        let ray_miss = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, -1.0));
        assert_eq!(hit_sphere(center, radius, &ray_miss), -1.0);
    }

    #[test]
    fn test_ray_color_hit() {
        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let pixel_color = ray_color(r);

        // We use epsilon checks here too, as unit_vector() involves a sqrt()
        let expected = Color::new(0.5, 0.5, 1.0);
        assert!((pixel_color.x - expected.x).abs() < 1e-10);
        assert!((pixel_color.y - expected.y).abs() < 1e-10);
        assert!((pixel_color.z - expected.z).abs() < 1e-10);
    }

    #[test]
    fn test_ray_color_background() {
        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let pixel_color = ray_color(r);

        let expected_blue = Color::new(0.5, 0.7, 1.0);

        // Using a small epsilon to avoid floating point precision errors
        assert!((pixel_color.x - expected_blue.x).abs() < 1e-10);
        assert!((pixel_color.y - expected_blue.y).abs() < 1e-10);
        assert!((pixel_color.z - expected_blue.z).abs() < 1e-10);
    }
}
