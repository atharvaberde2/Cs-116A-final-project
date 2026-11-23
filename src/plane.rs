use glam::Vec3;
use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::transform::Transform;
use crate::material::Material;

pub struct Plane {
    pub material: Material,
    pub transform: Transform,
}

impl Plane {
    pub fn new(material: Material, transform: Transform) -> Self {
        Plane { material, transform }
    }
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray) -> Option<HitRecord> {
        let inv_transform = self.transform.inverse_matrix();
        let local_origin = inv_transform.transform_point3(ray.origin);
        let local_direction = inv_transform.transform_vector3(ray.direction);

        if local_direction.y.abs() < 1e-6 {
            return None; 
        }

        let t = -local_origin.y / local_direction.y;
        if t < 0.0 {
            return None; 
        }

        let local_hit_point = local_origin + local_direction * t;
        if local_hit_point.x.abs() > 1.0 || local_hit_point.z.abs() > 1.0 {
            return None;
}
        let world_hit_point = self.transform.to_matrix().transform_point3(local_hit_point);
        let normal = self.transform.inverse_matrix().transpose().transform_vector3(Vec3::Y).normalize();

        Some(HitRecord {
            point: world_hit_point,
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