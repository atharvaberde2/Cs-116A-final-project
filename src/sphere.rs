use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::transform::Transform;
use crate::material::Material;

pub struct Sphere {
    pub material: Material,
    pub transform: Transform,
}

impl Sphere {
    pub fn new(material: Material, transform: Transform) -> Self {
        Sphere { material, transform }
    }
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray) -> Option<HitRecord> {
        let inv_transform = self.transform.inverse_matrix();
        let local_origin = inv_transform.transform_point3(ray.origin);
        let local_direction = inv_transform.transform_vector3(ray.direction);

        let a = local_direction.dot(local_direction);
        let b = 2.0 * local_origin.dot(local_direction);
        let c = local_origin.dot(local_origin) - 1.0;

        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return None; // No intersection
        }

        let sqrt_discriminant = discriminant.sqrt();
        let t1 = (-b - sqrt_discriminant) / (2.0 * a);
        let t2 = (-b + sqrt_discriminant) / (2.0 * a);

        let t = if t1 >= 0.0 { t1 } else { t2 };
        if t < 0.0 {
            return None; // Intersection is behind the ray origin
        }

        let hit_point = local_origin + local_direction * t;
        let point = self.transform.to_matrix().transform_point3(hit_point);
        let normal = (inv_transform.transpose().transform_vector3(hit_point)).normalize();

        Some(HitRecord {
            point,
            normal,
            t,
            material: self.material.clone(),
            transform: self.transform,
        })
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }
}