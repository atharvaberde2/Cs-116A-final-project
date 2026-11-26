mod disc;
mod plane;
mod pool_table;
mod ray;
mod material;
mod shape;
mod transform;
mod sphere;
mod scene;
mod mesh;

use glam::Vec3;

use crate::shape::Shape;
use crate::ray::Ray;
use crate::scene::Scene;  

const WIDTH: usize = 800;
const HEIGHT: usize = 600;
const BackgroundColor: Vec3 = Vec3::new(0.2, 0.4, 0.8);
const AMBIENT: Vec3 = Vec3::new(0.5, 0.5, 0.5);

pub struct Camera {
    pub eye: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
    pub lower_left_corner: Vec3,
    pub horizontal: Vec3,
    pub vertical: Vec3
}

impl Camera {
    pub fn new(eye: Vec3, look_at: Vec3, up: Vec3, fov: f32, aspect_ratio: f32) -> Self {
        let theta = fov.to_radians();
        let half_height = (theta / 2.0).tan();
        let half_width = aspect_ratio * half_height;

        let w = (eye - look_at).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let lower_left_corner = eye - half_width * u - half_height * v - w;
        let horizontal = 2.0 * half_width * u;
        let vertical = 2.0 * half_height * v;

        Camera {
            eye,
            u,
            v,
            w,
            lower_left_corner,
            horizontal,
            vertical
        }
    }

    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        Ray::new(self.eye, (self.lower_left_corner + s * self.horizontal + t * self.vertical - self.eye).normalize())
    }
}

pub struct Film {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Vec3>,
}

impl Film {
    pub fn new(width: usize, height: usize) -> Self {
        Film {
            width,
            height,
            pixels: vec![Vec3::ZERO; width * height],
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: Vec3) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> Vec3 {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x]
        } else {
            Vec3::ZERO
        }
    }

    pub fn save_to_png(&self, filename: &str) {
        use image::{ImageBuffer, Rgb};
        let mut imgbuf = ImageBuffer::new(self.width as u32, self.height as u32);
        for (x, y, pixel) in imgbuf.enumerate_pixels_mut() {
            let color = self.get_pixel(x as usize, y as usize);
            let r = (color.x.clamp(0.0, 1.0) * 255.0) as u8;
            let g = (color.y.clamp(0.0, 1.0) * 255.0) as u8;
            let b = (color.z.clamp(0.0, 1.0) * 255.0) as u8;
            *pixel = Rgb([r, g, b]);
        }
        imgbuf.save(filename).expect("Failed to save image");
    }
}   

pub struct Light {
    pub position: Vec3,
    pub intensity: Vec3,
}

fn in_shadow(point: Vec3, light: &Light, scene: &Scene) -> bool {
    let direction_to_light = (light.position - point).normalize();
    let distance_to_light = (light.position - point).length();

    let shadow_ray = Ray::new(point + direction_to_light * 1e-3, direction_to_light);

    for shape in &scene.shapes {
        if let Some(hit) = shape.hit(&shadow_ray) {
            if hit.t < distance_to_light - 1e-3 {
                return true; // Point is in shadow
            }
        }
    }

    false // Point is not in shadow
}

fn color(ray: &Ray, scene: &Scene, lights: &[Light]) -> Vec3 {
    if let Some(hit) = scene.hit(ray) {
        let mut color = AMBIENT * hit.material.diffuse_color;

        for light in lights {
            if !in_shadow(hit.point, light, scene) {
                let to_light = (light.position - hit.point).normalize();
                let lambertian = hit.normal.dot(to_light).max(0.0);
                color += lambertian * hit.material.diffuse_color * light.intensity;

                // Blinn-Phong specular
                let view_dir = -ray.direction.normalize();
                let half_vector = (to_light + view_dir).normalize();
                let spec_angle = hit.normal.dot(half_vector).max(0.0);
                let specular = spec_angle.powf(hit.material.phong_coefficient) * hit.material.specular_color;
                color += specular * light.intensity;
            }
        }

        color.clamp(Vec3::ZERO, Vec3::ONE) 
    } else {
        BackgroundColor
    }
}

fn main(){
    let scene = pool_table::build_pool_table();
    println!("Number of shapes: {}", scene.shapes.len());

    let ball_center = Vec3::new(-0.1, 0.028575, -0.1);
    let camera = Camera::new(
        Vec3::new(-0.1, 0.108575, -0.15),
        Vec3::new(-0.2, 0.028575, -0.3),
        Vec3::new(0.0, 1.0, 0.0),
        42.0,
        WIDTH as f32 / HEIGHT as f32,
    );

    let light = vec![
        Light {
            position: Vec3::new(0.0, 2.4, 0.0),
            intensity: Vec3::new(1.3, 1.3, 1.25),
        },
        Light {
            position: Vec3::new(1.8, 1.8, 2.2),
            intensity: Vec3::new(0.45, 0.5, 0.5),
        },
    ];

    let mut film = Film::new(WIDTH, HEIGHT);
    let mut hit_count = 0;
    for j in 0..HEIGHT {
        for i in 0..WIDTH {
            let u = (i as f32 + 0.5) / (WIDTH - 1) as f32;
            let v = 1.0 - (j as f32 + 0.5) / (HEIGHT - 1) as f32;
            let ray = camera.get_ray(u, v);
            if scene.hit(&ray).is_some() {
                hit_count += 1;
            }
            let pixel_color = color(&ray, &scene, &light);
            film.set_pixel(i, j, pixel_color);
        }
    }
    film.save_to_png("after_smooth_mesh_shading.png");
}

