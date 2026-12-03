use glam::Vec3;

#[derive(Clone)]
pub struct Material {
    pub diffuse_color: Vec3,
    pub specular_color: Vec3,
    pub phong_coefficient: f32,
    pub reflectivity: f32,
    pub roughness: f32,
}

impl Material {
    pub fn new(diffuse_color: Vec3, specular_color: Vec3, phong_coefficient: f32) -> Self {
        Material { diffuse_color, specular_color, phong_coefficient, reflectivity: 0.0, roughness: 0.0 }
    }

    pub fn shade(&self, normal: Vec3, light_dir: Vec3, view_dir: Vec3, light_intensity: f32) -> Vec3 {
        let normal = normal.normalize();
        let light_dir = light_dir.normalize();
        let view_dir = view_dir.normalize();

        let ambient = self.diffuse_color * 0.1; 

        // Calculate the diffuse component
        let diffuse = self.diffuse_color * f32::max(0.0, normal.dot(light_dir));

        // Calculate the halfway vector
        let halfway = (light_dir + view_dir).normalize();

        // Calculate the specular component
        let specular = self.specular_color * f32::powf(f32::max(0.0, normal.dot(halfway)), self.phong_coefficient);

        // Combine the components with light intensity
        ((ambient + diffuse + specular) * light_intensity).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

impl Default for Material {
    fn default() -> Self {
        Material {
            diffuse_color: Vec3::new(0.8, 0.8, 0.8),
            specular_color: Vec3::new(1.0, 1.0, 1.0),
            phong_coefficient: 32.0,
            reflectivity: 0.0,
            roughness: 0.0,
        }
    }
}