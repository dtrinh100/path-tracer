use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

pub struct Sphere {
    center: Point3,
    radius: f64,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64) -> Self {
        Self {
            center,
            radius: radius.max(0.0),
        }
    }
}

impl Hittable for Sphere {
    // ray_t_min represents the near clip. Should be set to a small value to prevent
    // shadow acne. ray_t_max represents the far clip, which helps determine if a
    // ray actually hits the object and whether it should be rendered.
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        let oc = self.center - r.origin();
        let a = r.direction().length_squared();
        let h = Vec3::dot(r.direction(), oc);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = h * h - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();

        // Looking at the front of the sphere
        let mut root = (h - sqrtd) / a;
        if !ray_t.surrounds(root) {
            // Looking at the back of the sphere
            root = (h + sqrtd) / a;

            // The ray has already hit something closer than this sphere, so
            // we don't render it. Think of it as a depth buffer in WebGPU.
            if !ray_t.surrounds(root) {
                return None;
            }
        }

        let t = root;
        let p = r.at(t);

        // Dividing by the radius makes it a unit vector
        let outward_normal = (p - self.center) / self.radius;

        let mut rec = HitRecord {
            t,
            p,
            normal: Vec3::new(0.0, 0.0, 0.0),
            front_face: false,
        };

        rec.set_face_normal(r, outward_normal);

        Some(rec)
    }
}

#[cfg(test)]
mod tests {
    use core::f64;

    use super::*;

    #[test]
    fn test_sphere_hit() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5);
        let ray_t = Interval::new(0.0, f64::INFINITY);

        let ray_direct = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit_result = sphere.hit(&ray_direct, &ray_t);

        assert!(hit_result.is_some(), "Ray should have hit the sphere");

        let rec = hit_result.unwrap();
        assert!((rec.t - 0.5).abs() < 1e-10, "Hit distance should be 0.5");
        assert_eq!(rec.p, Point3::new(0.0, 0.0, -0.5));
        assert!(rec.front_face, "Should be hitting the front face");

        let ray_miss = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, -1.0));
        let miss_result = sphere.hit(&ray_miss, &ray_t);

        assert!(miss_result.is_none(), "Ray should have missed the sphere");
    }

    #[test]
    fn test_sphere_inside_hit() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);
        let ray_inside = Ray::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let ray_t = Interval::new(0.0, f64::INFINITY);

        let hit_result = sphere.hit(&ray_inside, &ray_t);
        let rec = hit_result.expect("Should hit from inside");

        assert!(!rec.front_face, "Should be hitting the back face (inside)");
        assert_eq!(rec.normal, Vec3::new(0.0, 0.0, -1.0));
    }
}
