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

const WIDTH: usize = 400;
const HEIGHT: usize = 300;
const BackgroundColor: Vec3 = Vec3::new(0.2, 0.4, 0.8);
const AMBIENT: Vec3 = Vec3::new(0.5, 0.5, 0.5);
const APERTURE: f32 = 0.01;
const MAX_DEPTH: usize = 1;


#[derive(Clone, Copy)]
struct RenderSettings {
    smooth_normals: bool,
    jittered_sampling: bool,
    soft_shadows: bool,
    depth_of_field: bool,
    glossy_reflection: bool,
}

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




    pub fn get_ray(&self, s: f32, t: f32, rng: &mut rand::rngs::ThreadRng, depth_of_field: bool) -> Ray {
        let offset = if depth_of_field {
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

fn sample_light(light: &Light,x: f32, z: f32, rng: &mut rand::rngs::ThreadRng, light_subdivisions: usize) -> Vec3 {
    let rx = rng.gen_range(0.0..1.0);
    let rz = rng.gen_range(0.0..1.0);
    let u = (x + rx) / light_subdivisions as f32;
    let v = (z + rz) / light_subdivisions as f32;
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

fn glossy_reflection(ray: &Ray, hit: &HitRecord, scene: &Scene, lights: &[Light], rng: &mut rand::rngs::ThreadRng, depth: usize, settings: RenderSettings) -> Vec3 {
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
        color(&glossy_ray, scene, lights, rng, depth + 1, settings)
    } else {
        Vec3::ZERO
    }
}

fn color(ray: &Ray, scene: &Scene, lights: &[Light], rng: &mut rand::rngs::ThreadRng, depth: usize, settings: RenderSettings) -> Vec3 {
    if let Some(hit) = scene.hit(ray) {
        let mut color = AMBIENT * hit.material.diffuse_color;
        let light_subdivisions = if settings.soft_shadows { 2 } else { 1 };

        for light in lights {
            let mut light_contribution = Vec3::ZERO;
            for x in 0..light_subdivisions {
                for z in 0..light_subdivisions {
                    let sampled_light_pos = if settings.soft_shadows {
                        sample_light(light, x as f32, z as f32, rng, light_subdivisions)
                    } else {
                        light.position
                    };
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
            light_contribution /= (light_subdivisions * light_subdivisions) as f32;
            color += light_contribution;
        }
        
        if settings.glossy_reflection && hit.material.reflectivity > 0.0 && depth < MAX_DEPTH {
            let reflection_color = glossy_reflection(ray, &hit, scene, lights, rng, depth, settings);
            let reflectivity_hit = hit.material.reflectivity;
            color = color * (1.0 - reflectivity_hit) + reflection_color * reflectivity_hit;
        }

        color.clamp(Vec3::ZERO, Vec3::ONE) 
    } else {
        BackgroundColor
    }
}

fn render(settings: RenderSettings,filename: &str) {
    let scene = pool_table::build_pool_table(settings.smooth_normals);

    let eye = Vec3::new(-0.10, 0.18, 0.02);
    let look_at = Vec3::new(-0.20, 0.028575, -0.30);
    let focus_target = if settings.depth_of_field {
        println!("Select focus target: 1. Pool balls, 2. Backround Rail");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim() {
            "1" => look_at,
            "2" => Vec3::new(-0.20, 0.045, -1.27), // Center of Table
            _ => {
                println!("Invalid choice, defaulting to Center of Table.");
                Vec3::new(-0.20, 0.028575, -0.30) // Default to Center of Table
            }
        }
    }else {
            look_at
    };
    let forward = (look_at - eye).normalize();
    let focus_dist = (focus_target - eye).dot(forward);
    let camera = Camera::new(eye, look_at, Vec3::Y, 55.0, WIDTH as f32 / HEIGHT as f32, APERTURE, focus_dist);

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
    let subdivisions = if settings.jittered_sampling { 4} else { 1 };
    let mut rng = rand::thread_rng();
    println!("Rendering {} with settings: smooth_normals={}, jittered_sampling={}, soft_shadows={}, depth_of_field={}, glossy_reflection={}", filename, settings.smooth_normals, settings.jittered_sampling, settings.soft_shadows, settings.depth_of_field, settings.glossy_reflection);
    let start = std::time::Instant::now();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let mut pixel_color = Vec3::ZERO;
            for sub_x in 0..subdivisions {
                for sub_y in 0..subdivisions {
                    let rx = if settings.jittered_sampling{
                        rng.gen::<f32>()
                    }
                    else{
                        0.5
                    };
                    let ry = if settings.jittered_sampling{
                        rng.gen::<f32>()
                    }
                    else{
                        0.5
                    };
                    let u = (x as f32 + (sub_x as f32 + rx) / subdivisions as f32) / WIDTH as f32;
                    let v = 1.0 - (y as f32 + (sub_y as f32 + ry) / subdivisions as f32) / HEIGHT as f32;
                    let ray = camera.get_ray(u, v, &mut rng, settings.depth_of_field);
                    pixel_color += color(&ray, &scene, &light, &mut rng, 0, settings);
                }
            }
            pixel_color /= (subdivisions * subdivisions) as f32;
            film.set_pixel(x, y, pixel_color);
        }
    }
    let elapsed = start.elapsed();
    film.save_to_png(filename);
    println!("Rendering completed in {:.2?} seconds. Saved to {}", elapsed, filename);
    println!("{:2} s", start.elapsed().as_secs_f32());
    println!("Resolution: {}x{}", WIDTH, HEIGHT);
    println!("Settings: smooth_normals={}, jittered_sampling={}, soft_shadows={}, depth_of_field={}, glossy_reflection={}", settings.smooth_normals, settings.jittered_sampling, settings.soft_shadows, settings.depth_of_field, settings.glossy_reflection);
    println!("Sample subdivisions: {}", subdivisions);
    println!("Samples per pixel: {}", subdivisions * subdivisions);
    println!("Samples per light: {}", subdivisions * subdivisions);
    
    

    
}

fn main() {
    let mut settings = RenderSettings { smooth_normals: false, jittered_sampling: false, soft_shadows: false, depth_of_field: false, glossy_reflection: false };

    loop {
        println!("1. smooth shading: {}", settings.smooth_normals);
        println!("2. jittered sampling: {}", settings.jittered_sampling);
        println!("3. soft shadows: {}", settings.soft_shadows);
        println!("4. depth of field: {}", settings.depth_of_field);
        println!("5. glossy reflection: {}", settings.glossy_reflection);
        println!("6. Render and save image");

        println!("7. Exit");
        println!("Enter your choice (1-7): ");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");
        let choice: u32 = input.trim().parse().expect("Please enter a valid number");

        match choice {
            1 => settings.smooth_normals = !settings.smooth_normals,
            2 => settings.jittered_sampling = !settings.jittered_sampling,
            3 => settings.soft_shadows = !settings.soft_shadows,
            4 => settings.depth_of_field = !settings.depth_of_field,
            5 => settings.glossy_reflection = !settings.glossy_reflection,
            6 => {
                
                render(settings, "output.png");
                break;
            }
            7 => break,
            _ => println!("Invalid choice. Please enter a number between 1 and 7."),
        }

    }
}

