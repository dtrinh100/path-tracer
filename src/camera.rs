use crate::{
    color::{self, Color},
    hittable::Hittable,
    interval::Interval,
    ray::Ray,
    vec3::{Point3, Vec3},
};

use std::io::{self, Write};

pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: i32,

    center: Point3,
    image_height: i32,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}

impl Camera {
    pub fn new(aspect_ratio: f64, image_width: i32) -> Self {
        let mut cam = Self {
            aspect_ratio,
            image_width,
            image_height: 0,
            center: Point3::new(0.0, 0.0, 0.0),
            pixel00_loc: Point3::new(0.0, 0.0, 0.0),
            pixel_delta_u: Vec3::new(0.0, 0.0, 0.0),
            pixel_delta_v: Vec3::new(0.0, 0.0, 0.0),
        };

        cam.initialize();
        cam
    }

    pub fn render(&self, world: &dyn Hittable) {
        println!("P3\n{} {}\n255", self.image_width, self.image_height);

        for j in 0..self.image_height {
            eprint!("\rScanlines remaining: {:3} ", self.image_height - j);
            io::stderr().flush().unwrap();
            for i in 0..self.image_width {
                let pixel_center = self.pixel00_loc
                    + (i as f64 * self.pixel_delta_u)
                    + (j as f64 * self.pixel_delta_v);
                let ray_direction = pixel_center - self.center;
                let r = Ray::new(self.center, ray_direction);

                let pixel_color = self.ray_color(&r, world);
                color::write_color(pixel_color);
            }
        }

        eprintln!("\nDone.");
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as i32;
        self.image_height = self.image_height.max(1);

        // Distance from camera to viewport
        let focal_length = 1.0;

        let viewport_height = 2.0;
        let viewport_width =
            viewport_height * (self.image_width as f64) / (self.image_height as f64);
        self.center = Point3::new(0.0, 0.0, 0.0);

        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);

        // The Y coordinates of images usually increases as it goes downwards,
        // but in this world coordinates, Y is up. To account for this, Y is inverted here,
        // so that the j scanline loop moves downward.
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        // Subdivide the viewport. This calculates how many units we need to move in the world
        // coordinate if we move i or j unit in the image loop.
        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        let viewport_upper_left =
            self.center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);
    }

    // Use the linear lerp formula: blendedValue=(1−a)⋅startValue+a⋅endValue
    fn ray_color(&self, r: &Ray, world: &dyn Hittable) -> Color {
        let ray_t = Interval::new(0.0, f64::INFINITY);
        if let Some(rec) = world.hit(r, &ray_t) {
            return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
        }

        let unit_direction = Vec3::unit_vector(r.direction());
        let a = 0.5 * (unit_direction.y + 1.0);
        (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use crate::{hittable_list::HittableList, sphere::Sphere};

    use super::*;

    #[test]
    fn test_ray_color_hit() {
        let cam = Camera::new(1.0, 100);
        let mut world = HittableList::new();
        world.add(Box::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5)));

        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let pixel_color = cam.ray_color(&r, &world);

        let expected = Color::new(0.5, 0.5, 1.0);

        assert!((pixel_color.x - expected.x).abs() < 1e-10);
        assert!((pixel_color.y - expected.y).abs() < 1e-10);
        assert!((pixel_color.z - expected.z).abs() < 1e-10);
    }

    #[test]
    fn test_ray_color_sky_top() {
        let cam = Camera::new(1.0, 100);
        let world = HittableList::new();

        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let pixel_color = cam.ray_color(&r, &world);

        let expected_blue = Color::new(0.5, 0.7, 1.0);

        assert!((pixel_color.x - expected_blue.x).abs() < 1e-10);
        assert!((pixel_color.y - expected_blue.y).abs() < 1e-10);
        assert!((pixel_color.z - expected_blue.z).abs() < 1e-10);
    }

    #[test]
    fn test_ray_color_sky_bottom() {
        let cam = Camera::new(1.0, 100);
        let world = HittableList::new();

        let r = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let pixel_color = cam.ray_color(&r, &world);

        let expected_white = Color::new(1.0, 1.0, 1.0);

        assert!((pixel_color.x - expected_white.x).abs() < 1e-10);
        assert!((pixel_color.y - expected_white.y).abs() < 1e-10);
        assert!((pixel_color.z - expected_white.z).abs() < 1e-10);
    }
}
