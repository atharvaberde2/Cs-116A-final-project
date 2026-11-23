use glam::{Mat4, Vec3, EulerRot};
use crate::material::Material;

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

impl Transform {
    pub fn new(position: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) -> Self {
        Transform { position, rotation, scale }
    }

    pub fn to_matrix(&self) -> Mat4 {
        let translation = Mat4::from_translation(Vec3::from(self.position));
        let rotation_x = Mat4::from_rotation_x(self.rotation[0]);
        let rotation_y = Mat4::from_rotation_y(self.rotation[1]);
        let rotation_z = Mat4::from_rotation_z(self.rotation[2]);
        let scale = Mat4::from_scale(Vec3::from(self.scale));

        translation * rotation_z * rotation_y * rotation_x * scale
    }

    pub fn inverse_matrix(&self) -> Mat4 {
        self.to_matrix().inverse()
    }
}

