use glam::Vec3;
use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::transform::Transform;
use crate::material::Material;

pub struct Disc {
    pub material: Material,
    pub transform: Transform
}
    
impl Disc {
    pub fn new(material: Material, transform: Transform) -> Self {
        Disc { material, transform }
    }
}

impl Shape for Disc {
    fn hit(&self, ray: &Ray) -> Option<HitRecord> {
        let inv_transform = self.transform.inverse_matrix();
        let local_origin = inv_transform.transform_point3(ray.origin);
        let local_direction = inv_transform.transform_vector3(ray.direction);

        if local_direction.y.abs() < 1e-6 {
            return None; // Ray is parallel to the disc
        }

        let t = -local_origin.y / local_direction.y;
        if t < 0.0 {
            return None; 
        }

        let hit_point = local_origin + local_direction * t;
         if hit_point.x * hit_point.x + hit_point.z * hit_point.z > 1.0 {
            return None;
        }

        let normal = inv_transform.transpose().transform_vector3(Vec3::Y).normalize();
        let point = self.transform.to_matrix().transform_point3(hit_point);

        Some(HitRecord {
            point,
            normal,
            t,
            material: self.material.clone(),
            transform: self.transform.clone(),
        })
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }
}