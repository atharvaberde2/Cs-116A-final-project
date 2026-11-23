use glam::Vec3;
use crate::shape::{Shape, HitRecord};
use crate::ray::Ray;
use crate::transform::Transform;
use crate::mesh::Mesh;
use crate::material::Material;
use crate::plane::Plane;
use crate::disc::Disc;
use crate::scene::Scene;

pub const POOL_TABLE_WIDTH: f32 = 0.64;
pub const POOL_TABLE_HEIGHT: f32 = 1.27;
pub const POOL_TABLE_CUSHION_WIDTH: f32 = 0.05;
pub const POOL_TABLE_CUSHION_HEIGHT: f32 = 0.037;
pub const POOL_TABLE_RAIL_WIDTH: f32 = 0.12;
pub const POOL_TABLE_RAIL_HEIGHT: f32 = 0.045;
pub const POOL_TABLE_POCKET_RADIUS: f32 = 0.05;
pub const POOL_TABLE_POCKET_DEPTH: f32 = 0.1;
pub const BALL_RADIUS: f32 = 0.028575;

// Create a pool table scene with cushions, rails, pockets, and a floor.
fn feeling() -> Material {
    Material::new(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.9, 0.9, 0.9), 32.0)
}

fn cushion() -> Material {
    Material::new(Vec3::new(0.1, 0.1, 0.1), Vec3::new(0.9, 0.9, 0.9), 32.0)
}

fn wood() -> Material {
    Material::new(Vec3::new(0.4, 0.2, 0.1), Vec3::new(0.9, 0.9, 0.9), 32.0)
}

fn pocket() -> Material {
    Material::new(Vec3::new(0.005, 0.005, 0.005), Vec3::ZERO, 16.0)
}

fn floor() -> Material {
    Material::new(Vec3::new(0.32, 0.34, 0.37), Vec3::new(0.04, 0.04, 0.04), 16.0)
}

fn wall() -> Material {
    Material::new(Vec3::new(0.5, 0.5, 0.5), Vec3::new(0.9, 0.9, 0.9), 32.0)
}

pub fn build_pool_table() -> Scene {
    let mut scene = Scene::new();

    // Add the pool table play area (felt surface)
    let play_area_transform = Transform::new(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [POOL_TABLE_WIDTH, 1.0, POOL_TABLE_HEIGHT],
    );
    let play_area = Plane::new(feeling(), play_area_transform);
    scene.add_shape(Box::new(play_area));

    // Add cushions
      let cushion_material = cushion();
      let side_segment_half_length = (POOL_TABLE_HEIGHT - POOL_TABLE_POCKET_RADIUS) / 2.0;
      let side_segment_center= (POOL_TABLE_HEIGHT + POOL_TABLE_POCKET_RADIUS) / 2.0;
       let cushion_positions = [
        // Left side, two segments 
        (
            [-POOL_TABLE_WIDTH - POOL_TABLE_CUSHION_WIDTH / 2.0, POOL_TABLE_CUSHION_HEIGHT / 2.0, -side_segment_center],
            [0.0, 0.0, -std::f32::consts::FRAC_PI_2],
            [POOL_TABLE_CUSHION_HEIGHT / 2.0, 1.0, side_segment_half_length]
        ),
        (
            [-POOL_TABLE_WIDTH - POOL_TABLE_CUSHION_WIDTH / 2.0, POOL_TABLE_CUSHION_HEIGHT / 2.0, side_segment_center],
            [0.0, 0.0, std::f32::consts::FRAC_PI_2],
            [POOL_TABLE_CUSHION_HEIGHT / 2.0, 1.0, side_segment_half_length]
        ),

        // Right side two segments
        (
            [POOL_TABLE_WIDTH + POOL_TABLE_CUSHION_WIDTH / 2.0, POOL_TABLE_CUSHION_HEIGHT / 2.0, -side_segment_center],
            [0.0, 0.0, std::f32::consts::FRAC_PI_2],
            [POOL_TABLE_CUSHION_HEIGHT / 2.0, 1.0, side_segment_half_length]
        ),
        (
            [POOL_TABLE_WIDTH + POOL_TABLE_CUSHION_WIDTH / 2.0, POOL_TABLE_CUSHION_HEIGHT / 2.0, side_segment_center],
            [0.0, 0.0, -std::f32::consts::FRAC_PI_2],
            [POOL_TABLE_CUSHION_HEIGHT / 2.0, 1.0, side_segment_half_length]
        ),

        // Back cushion
         (
            [0.0, POOL_TABLE_CUSHION_HEIGHT / 2.0, -POOL_TABLE_HEIGHT],
            [std::f32::consts::FRAC_PI_2, 0.0, 0.0],
            [POOL_TABLE_WIDTH - POOL_TABLE_POCKET_RADIUS, 1.0, POOL_TABLE_CUSHION_HEIGHT / 2.0]
        ),

        // Front short-side cushion
        (
            [0.0, POOL_TABLE_CUSHION_HEIGHT / 2.0, POOL_TABLE_HEIGHT],
            [-std::f32::consts::FRAC_PI_2, 0.0, 0.0],
            [POOL_TABLE_WIDTH - POOL_TABLE_POCKET_RADIUS, 1.0, POOL_TABLE_CUSHION_HEIGHT / 2.0]
        ),
    ];

    for (position, rotation, scale) in cushion_positions.iter() {
        let transform = Transform::new(*position, *rotation, *scale);
        let cushion = Plane::new(cushion_material.clone(), transform);
        scene.add_shape(Box::new(cushion));
    }

    let wood_material = wood();
    let rail_width = POOL_TABLE_RAIL_WIDTH;
    let rail_y = 0.045;

    let wooden_rails = [
        // Left wooden rail
        (
            [-POOL_TABLE_WIDTH - rail_width / 2.0, rail_y, 0.0],
            [0.0, 0.0, 0.0],
            [rail_width / 2.0, 1.0, POOL_TABLE_HEIGHT + rail_width]
        ),
        // Right wooden rail
        (
            [POOL_TABLE_WIDTH + rail_width / 2.0, rail_y, 0.0],
            [0.0, 0.0, 0.0],
            [rail_width / 2.0, 1.0, POOL_TABLE_HEIGHT + rail_width]
        ),
        // Back wooden rail
        (
            [0.0, rail_y, -POOL_TABLE_HEIGHT - rail_width / 2.0],
            [0.0, 0.0, 0.0],
            [POOL_TABLE_WIDTH + rail_width, 1.0, rail_width / 2.0]
        ),
        // Front wooden rail
        (
            [0.0, rail_y, POOL_TABLE_HEIGHT + rail_width / 2.0],
            [0.0, 0.0, 0.0],
            [POOL_TABLE_WIDTH + rail_width, 1.0, rail_width / 2.0]
        ),
    ];
   
    for (position, rotation, scale) in wooden_rails.iter() {
        let transform = Transform::new(*position, *rotation, *scale);
        let rail = Plane::new(wood_material.clone(), transform);
        scene.add_shape(Box::new(rail));
    }

    //four wooden legs at the corners of the table
    let leg_material = Material::new(
        Vec3::new(0.65, 0.35, 0.15), //diffuse color
        Vec3::new(0.05, 0.05, 0.05), //specular color
        16.0
    );  //light brown color
    let leg_width = 0.15;
    let leg_top = -0.045;
    let leg_bottom = -0.76;

    let leg_height = leg_top - leg_bottom;
    let leg_center_y = (leg_top + leg_bottom) / 2.0;

    let leg_positions = [
        [-POOL_TABLE_WIDTH + 0.09, leg_center_y, -POOL_TABLE_HEIGHT + 0.12],
        [POOL_TABLE_WIDTH - 0.09, leg_center_y, -POOL_TABLE_HEIGHT + 0.12],
        [-POOL_TABLE_WIDTH + 0.09, leg_center_y, POOL_TABLE_HEIGHT -0.12],
        [POOL_TABLE_WIDTH -0.09, leg_center_y, POOL_TABLE_HEIGHT -0.12],
    ];

    for leg in leg_positions.iter() {
        let x = leg[0];
        let y = leg[1];
        let z = leg[2];
        let leg_faces = [
            //front face
            ([x, y, z - leg_width / 2.0], [std::f32::consts::FRAC_PI_2, 0.0, 0.0], [leg_width / 2.0, 1.0, leg_height / 2.0]),
            //back face
            ([x, y, z + leg_width / 2.0], [-std::f32::consts::FRAC_PI_2, 0.0, 0.0], [leg_width / 2.0, 1.0, leg_height / 2.0]),
            //left face
            ([x - leg_width / 2.0, y, z], [0.0, 0.0, -std::f32::consts::FRAC_PI_2], [leg_height / 2.0, 1.0, leg_width / 2.0]),
            //right face    
            ([x + leg_width / 2.0, y, z], [0.0, 0.0, std::f32::consts::FRAC_PI_2], [leg_height / 2.0, 1.0, leg_width / 2.0]),
        ];

        for (position, rotation, scale) in leg_faces.iter() {
            let transform = Transform::new(*position, *rotation, *scale);
            let leg_face = Plane::new(leg_material.clone(), transform);
            scene.add_shape(Box::new(leg_face));
        }
    }


    // Add pockets (discs)
    let pocket_material = pocket();
    let pocket_positions = [
        // Four corner pockets
        [-POOL_TABLE_WIDTH + 0.065, 0.0002, -POOL_TABLE_HEIGHT + 0.065],
        [POOL_TABLE_WIDTH - 0.065, 0.0002, -POOL_TABLE_HEIGHT + 0.065],
        [-POOL_TABLE_WIDTH + 0.065, 0.0002, POOL_TABLE_HEIGHT - 0.065],
        [POOL_TABLE_WIDTH - 0.065, 0.0002, POOL_TABLE_HEIGHT - 0.065],
        // Two side pockets
        // Two side pockets, centered along the long sides
        [-POOL_TABLE_WIDTH + 0.065, 0.0002, 0.0],
        [POOL_TABLE_WIDTH - 0.065, 0.0002, 0.0],
    ];

    for position in pocket_positions.iter() {
        let transform = Transform::new(*position, [0.0, 0.0, 0.0], [0.065, 1.0, 0.065]);
        let pocket = Disc::new(pocket_material.clone(), transform);
        scene.add_shape(Box::new(pocket));
    }
    //large grey floor beneath the table
    let floor_transform = Transform::new([0.0, -0.76, 0.0], [0.0, 0.0, 0.0], [10.0, 1.0, 10.0]);
    let floor = Plane::new(floor(), floor_transform);
    scene.add_shape(Box::new(floor));

    scene
}