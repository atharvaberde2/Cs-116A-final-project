
use glam::Vec3;
use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::transform::Transform;
use crate::material::Material;
use std::f32::consts::PI;


const EPSILON: f32 = 1e-6;
const DET_A_THRESHOLD: f32 = 1e-9;

pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub normal: Vec3,

    pub normal_a: Vec3,
    pub normal_b: Vec3,
    pub normal_c: Vec3
}

impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
        let ab = b - a;
        let ac = c - a;
        let normal = ab.cross(ac).normalize();
        Triangle { a, b, c, normal, normal_a: normal, normal_b: normal, normal_c: normal }
    }

    //cramers rule
    pub fn intersect(&self, ray: &Ray) -> Option<(f32, f32, f32)> {
        let d = ray.direction;
        let e = ray.origin;

        let a_minus_b = self.a - self.b;
        let a_minus_c = self.a - self.c;
        let a_minus_e = self.a - e;

        let det_a = a_minus_b.cross(a_minus_c).dot(d);
        if det_a.abs() < DET_A_THRESHOLD {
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

        Some((t, beta, gamma))
    }
}

pub struct Mesh {
    pub triangles: Vec<Triangle>,
    pub material: Material,
    pub transform: Transform,
}

impl Mesh {
    pub fn new(triangles: Vec<Triangle>, material: Material) -> Self {
        let transform = Transform::new([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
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
        transform: Transform::new([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
    }
}

impl Shape for Mesh {
    fn hit(&self, ray: &Ray) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = f32::INFINITY;
        for triangle in &self.triangles {
            if let Some((t, beta, gamma)) = triangle.intersect(ray) {
                if t < closest_t {
                    closest_t = t;
                    let hit_point = ray.origin + ray.direction * t;
                    let alpha = 1.0 - beta - gamma;
                    let interpolated_normal = (triangle.normal_a * alpha + triangle.normal_b * beta + triangle.normal_c * gamma).normalize();
                    closest_hit = Some(HitRecord {
                        point: hit_point,
                        normal: interpolated_normal,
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

impl Mesh {
    fn sphere_vertex(center: Vec3, radius: f32, theta: f32, phi: f32) -> Vec3 {
        let x = center.x + radius * phi.cos() * theta.sin();
        let y = center.y + radius * theta.cos();
        let z = center.z + radius * phi.sin() * theta.sin();
        Vec3::new(x, y, z)
    }

    fn sphere_triangle(center: Vec3, radius: f32, theta1: f32, phi1: f32, theta2: f32, phi2: f32, smooth_normals: bool) -> Triangle {
        let mut triangle = Triangle::new(
            Self::sphere_vertex(center, radius, theta1, phi1),
            Self::sphere_vertex(center, radius, theta2, phi2),
            Self::sphere_vertex(center, radius, theta2, phi1),
        );
        if smooth_normals {
            triangle.normal_a = (triangle.a - center).normalize();
            triangle.normal_b = (triangle.b - center).normalize();
            triangle.normal_c = (triangle.c - center).normalize();
        }

        triangle
    }

    pub fn new_sphere_mesh(center: Vec3, radius: f32, segments: usize, material: Material, smooth_normals: bool) -> Mesh {
        let mut triangles = Vec::new();
        for i in 0..segments {
            let theta1 = i as f32 * PI / segments as f32;
            let theta2 = (i + 1) as f32 * PI / segments as f32;
            for j in 0..segments {
                let phi1 = j as f32 * 2.0 * PI / segments as f32;
                let phi2 = (j + 1) as f32 * 2.0 * PI / segments as f32;

                let a = Self::sphere_vertex(center, radius, theta1, phi1);
                let b = Self::sphere_vertex(center, radius, theta2, phi1);
                let c = Self::sphere_vertex(center, radius, theta2, phi2);
                let d = Self::sphere_vertex(center, radius, theta1, phi2);

                if i != 0 {
                    let mut triangle1 = Triangle::new(a, d, c);
                    if smooth_normals {
                        triangle1.normal_a = (triangle1.a - center).normalize();
                        triangle1.normal_b = (triangle1.b - center).normalize();
                        triangle1.normal_c = (triangle1.c - center).normalize();
                    }
                    triangles.push(triangle1);
                }
                    if i != segments - 1 {
                        let mut triangle2 = Triangle::new(a, c, b);
                        if smooth_normals {
                            triangle2.normal_a = (triangle2.a - center).normalize();
                            triangle2.normal_b = (triangle2.b - center).normalize();
                            triangle2.normal_c = (triangle2.c - center).normalize();
                        }
                        triangles.push(triangle2);
                    }
                }
        }

        Mesh::new(triangles, material)
        
        
    }
}

