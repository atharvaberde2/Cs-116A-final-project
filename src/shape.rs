use glam::Vec3;
use crate::transform::Transform;
use crate::ray::Ray;
use crate::material::Material;


pub struct HitRecord {
    pub point: Vec3,
    pub normal: Vec3,
    pub t: f32,
    pub material: Material,
    pub transform: Transform
}

pub trait Shape {
    fn hit(&self, ray: &Ray) -> Option<HitRecord>;
    fn transform(&self) -> &Transform;
    fn material(&self) -> &Material;
}