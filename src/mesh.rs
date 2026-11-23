
use glam::Vec3;
use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::transform::Transform;
use crate::material::Material;


const EPSILON: f32 = 1e-6;

pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub normal: Vec3
}

impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
        let ab = b - a;
        let ac = c - a;
        let normal = ab.cross(ac).normalize();
        Triangle { a, b, c, normal }
    }

    //cramers rule
    pub fn intersect(&self, ray: &Ray) -> Option<f32> {
        let d = ray.direction;
        let e = ray.origin;

        let a_minus_b = self.a - self.b;
        let a_minus_c = self.a - self.c;
        let a_minus_e = self.a - e;

        let det_a = a_minus_b.cross(a_minus_c).dot(d);
        if det_a.abs() < EPSILON {
            return None; // Ray is parallel to the triangle
        }

        let beta = a_minus_e.cross(a_minus_c).dot(d) / det_a;
        if beta < 0.0 || beta > 1.0 {
            return None; // Intersection is outside the triangle
        }

        let gamma = a_minus_b.cross(a_minus_e).dot(d) / det_a;
        if gamma < 0.0 || beta + gamma > 1.0 {
            return None; // Intersection is outside the triangle
        }

        let t = a_minus_b.cross(a_minus_c).dot(a_minus_e) / det_a;
        if t < EPSILON {
            return None; // Intersection is behind the ray origin
        }

        Some(t)
    }
}

pub struct Mesh {
    pub triangles: Vec<Triangle>,
    pub material: Material,
    pub transform: Transform,
}

impl Mesh {
    pub fn new(triangles: Vec<Triangle>, material: Material) -> Self {
        let transform = Transform::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]);
        Mesh { triangles, material, transform }
    }
}

pub fn new_box(min: Vec3, max: Vec3, material: Material) -> Mesh {
    let a = Vec3::new(min.x, min.y, min.z);
    let b = Vec3::new(max.x, min.y, min.z);
    let c = Vec3::new(max.x, max.y, min.z);
    let d = Vec3::new(min.x, max.y, min.z);
    let e = Vec3::new(min.x, min.y, max.z);
    let f = Vec3::new(max.x, min.y, max.z);
    let g = Vec3::new(max.x, max.y, max.z);
    let h = Vec3::new(min.x, max.y, max.z);

    let triangles = vec![
        // Front face
        Triangle::new(a,c,b),
        Triangle::new(a,d,c),
        // Back face
        Triangle::new(e, f, g),
        Triangle::new(e, g, h),
        // Left face
        Triangle::new(a, h, d),
        Triangle::new(a, e, h),
        // Right face
        Triangle::new(b, g, f),
        Triangle::new(b, c, g),
        // Top face
        Triangle::new(d, g, c),
        Triangle::new(d, h, g),
        // Bottom face
        Triangle::new(a, f, e),
        Triangle::new(a, b, f),
    ];

    Mesh::new(triangles, material)
}

  
pub fn new_quad(x0: f32, x1: f32, y: f32, z0: f32, z1: f32) -> Mesh {
    let a = Vec3::new(x0, y, z0);
    let b = Vec3::new(x1, y, z0);
    let c = Vec3::new(x1, y, z1);
    let d = Vec3::new(x0, y, z1);

    let triangles = vec![
        Triangle::new(a, b, c),
        Triangle::new(a, c, d),
    ];

    Mesh {
        triangles,
        material: Material::default(),
        transform: Transform::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]),
    }
}

impl Shape for Mesh {
    fn hit(&self, ray: &Ray) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = f32::INFINITY;
        for triangle in &self.triangles {
            if let Some(t) = triangle.intersect(ray) {
                if t < closest_t {
                    closest_t = t;
                    let hit_point = ray.origin + ray.direction * t;
                    closest_hit = Some(HitRecord {
                        point: hit_point,
                        normal: triangle.normal,
                        t,
                        material: self.material.clone(),
                        transform: self.transform.clone(),
                    });
                }
            }
        }
        closest_hit
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }
}

