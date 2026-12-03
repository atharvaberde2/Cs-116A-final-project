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
use rand::Rng;

use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::scene::Scene;  

const WIDTH: usize = 200;
const HEIGHT: usize = 150;
const BackgroundColor: Vec3 = Vec3::new(0.2, 0.4, 0.8);
const AMBIENT: Vec3 = Vec3::new(0.5, 0.5, 0.5);
const Subdivisions: usize = 4;
const LIGHT_SUBDIVISIONS: usize = 2;
const DEPTH_OF_FIELD: bool = false;
const APERTURE: f32 = 0.02;
const MAX_DEPTH: usize = 1;
const GLOSSY_REFLECTION: bool = true;

pub struct Camera {
    pub eye: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
    pub lower_left_corner: Vec3,
    pub horizontal: Vec3,
    pub vertical: Vec3,
    pub lens_radius: f32,
    pub focus_dist: f32,
}

impl Camera {
    pub fn new(eye: Vec3, look_at: Vec3, up: Vec3, fov: f32, aspect_ratio: f32, aperture: f32, focus_dist: f32) -> Self {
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
            vertical,
            lens_radius: aperture / 2.0,
            focus_dist,
        }
    }

    fn sample_lens(&self, rng: &mut rand::rngs::ThreadRng) -> Vec3 {
        let r = self.lens_radius * rng.gen::<f32>().sqrt();
        let theta = rng.gen_range(0.0..std::f32::consts::TAU);
        let x = r * theta.cos();
        let y = r * theta.sin();
        self.u * x + self.v * y
    }



    pub fn get_ray(&self, s: f32, t: f32, rng: &mut rand::rngs::ThreadRng) -> Ray {
        let offset = if DEPTH_OF_FIELD {
            self.sample_lens(rng)
        } else {
            Vec3::ZERO
        };
        let image_point = self.lower_left_corner + s * self.horizontal + t * self.vertical;
        let focus_point = self.eye + (image_point - self.eye) * self.focus_dist;
        let direction = (focus_point - self.eye - offset).normalize();

        Ray::new(self.eye + offset, direction)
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
    pub width: f32,
    pub height: f32,
}

fn sample_light(light: &Light,x: f32, z: f32, rng: &mut rand::rngs::ThreadRng) -> Vec3 {
    let rx = rng.gen_range(0.0..1.0);
    let rz = rng.gen_range(0.0..1.0);
    let u = (x + rx) / LIGHT_SUBDIVISIONS as f32;
    let v = (z + rz) / LIGHT_SUBDIVISIONS as f32;
    let sampled_x = light.position.x - light.width / 2.0 + u * light.width;
    let sampled_z = light.position.z - light.height / 2.0 + v * light.height;
    Vec3::new(sampled_x, light.position.y, sampled_z)
}

fn in_shadow(point: Vec3, light: Vec3, scene: &Scene) -> bool {
    let direction_to_light = (light - point).normalize();
    let distance_to_light = (light - point).length();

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

fn glossy_reflection(ray: &Ray, hit: &HitRecord, scene: &Scene, lights: &[Light], rng: &mut rand::rngs::ThreadRng, depth: usize) -> Vec3 {
    let normal = hit.normal;
    let reflect_dir = ray.direction - 2.0 * ray.direction.dot(normal) * normal;
    let roughness = hit.material.roughness;
    let random_offset = roughness * Vec3::new(
        rng.gen_range(-1.0..1.0),
        rng.gen_range(-1.0..1.0),
        rng.gen_range(-1.0..1.0),
    );

    let mut glossy_dir = (reflect_dir + random_offset).normalize();
    if glossy_dir.dot(normal) <= 0.0 {
        glossy_dir = reflect_dir; // prevent reflection below the surface
    }
    let glossy_ray = Ray::new(hit.point + glossy_dir * 1e-3, glossy_dir);
    if depth < MAX_DEPTH {
        color(&glossy_ray, scene, lights, rng, depth + 1)
    } else {
        Vec3::ZERO
    }
}

fn color(ray: &Ray, scene: &Scene, lights: &[Light], rng: &mut rand::rngs::ThreadRng, depth: usize) -> Vec3 {
    if let Some(hit) = scene.hit(ray) {
        let mut color = AMBIENT * hit.material.diffuse_color;

        for light in lights {
            let mut light_contribution = Vec3::ZERO;
            for x in 0..LIGHT_SUBDIVISIONS {
                for z in 0..LIGHT_SUBDIVISIONS {
                    let sampled_light_pos = sample_light(light, x as f32, z as f32, rng);
                    if !in_shadow(hit.point, sampled_light_pos, scene) {
                        let light_dir = (sampled_light_pos - hit.point).normalize();
                        let diffuse_intensity = hit.normal.dot(light_dir).max(0.0);
                        light_contribution += diffuse_intensity * light.intensity * hit.material.diffuse_color;
                        let view_dir = -ray.direction.normalize();
                        let half_vector = (light_dir + view_dir).normalize();
                        let specular_intensity = hit.normal.dot(half_vector).max(0.0).powf(hit.material.phong_coefficient);
                        light_contribution += specular_intensity * light.intensity * hit.material.specular_color;

                    }
                }
            }
            light_contribution /= (LIGHT_SUBDIVISIONS * LIGHT_SUBDIVISIONS) as f32;
            color += light_contribution;
        }
        
        if GLOSSY_REFLECTION && hit.material.reflectivity > 0.0 && depth < MAX_DEPTH {
            let reflection_color = glossy_reflection(ray, &hit, scene, lights, rng, depth);
            let reflectivity_hit = hit.material.reflectivity;
            color = color * (1.0 - reflectivity_hit) + reflection_color * reflectivity_hit;
        }

        color.clamp(Vec3::ZERO, Vec3::ONE) 
    } else {
        BackgroundColor
    }
}

fn main(){
    let scene = pool_table::build_pool_table();
    println!("Number of shapes: {}", scene.shapes.len());

    let eye = Vec3::new(-0.1, 0.108575, -0.15);
    let look_at = Vec3::new(-0.2, 0.028575, -0.3);
    let focus_target = Vec3::new(-0.2, 0.028575, -0.3);
    let forward = (look_at - eye).normalize();
    let focus_dist = (focus_target - eye).dot(forward);
    let camera = Camera::new(eye, look_at, Vec3::Y, 45.0, WIDTH as f32 / HEIGHT as f32, APERTURE, focus_dist);

    let light = vec![
        Light {
            position: Vec3::new(0.0, 2.4, 0.0),
            intensity: Vec3::new(1.3, 1.3, 1.25),
            width: 0.9,
            height: 1.2,
        },
        Light {
            position: Vec3::new(1.8, 1.8, 2.2),
            intensity: Vec3::new(0.45, 0.5, 0.5),
            width: 0.5,
            height: 0.5,
        },
    ];

    let mut film = Film::new(WIDTH, HEIGHT);
    let mut rng = rand::thread_rng();
    for j in 0..HEIGHT {
        for i in 0..WIDTH {
           let mut pixel_color = Vec3::ZERO;
            for y in 0..Subdivisions {
                for x in 0..Subdivisions {
                    let rx = rng.gen_range(0.0..1.0);
                    let ry = rng.gen_range(0.0..1.0);
                    let u = (i as f32 + (x as f32 + rx) / Subdivisions as f32) / WIDTH as f32;
                    let v = 1.0 - (j as f32 + (y as f32 + ry) / Subdivisions as f32) / HEIGHT as f32;
                    let ray = camera.get_ray(u, v, &mut rng);
                    pixel_color += color(&ray, &scene, &light, &mut rng, 0);
                }
            }
            pixel_color /= (Subdivisions * Subdivisions) as f32;
            film.set_pixel(i, j, pixel_color);
        }
    }
    film.save_to_png("with_glossy_reflection.png");
}

