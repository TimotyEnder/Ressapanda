use std::collections::HashSet;

use cgmath::{Point3, Vector3, vec3};
use rand::fill;

use crate::voxel_scene::{VoxelScene, VoxelScenePosition};
#[derive(Clone, Copy)]
pub enum ExtendFillDirection {
    XPlane,
    YPlane,
    ZPlane,
}
impl ExtendFillDirection {
    pub fn from_voxel_and_intercept_position(
        voxel_position: &Vector3<f32>,
        intercept_position: Point3<f32>,
    ) -> Self {
        let x_diff = (voxel_position.x - intercept_position.x).abs();
        let y_diff = (voxel_position.y - intercept_position.y).abs();
        let z_diff = (voxel_position.z - intercept_position.z).abs();
        let mut diff_to_dir = [
            (x_diff, ExtendFillDirection::XPlane),
            (y_diff, ExtendFillDirection::YPlane),
            (z_diff, ExtendFillDirection::ZPlane),
        ];
        diff_to_dir.sort_by(|a, b| a.0.total_cmp(&b.0));
        return diff_to_dir[2].1.clone();
    }
}
pub fn fill_positions_from_a_to_b(
    a_op_pos: Vector3<f32>,
    b_op_pos: Vector3<f32>,
) -> Vec<Vector3<f32>> {
    let mut filled_operating_positions = Vec::<Vector3<f32>>::new();
    for x in a_op_pos.x.min(b_op_pos.x) as i32..=a_op_pos.x.max(b_op_pos.x) as i32 {
        for y in a_op_pos.y.min(b_op_pos.y) as i32..=a_op_pos.y.max(b_op_pos.y) as i32 {
            for z in a_op_pos.z.min(b_op_pos.z) as i32..=a_op_pos.z.max(b_op_pos.z) as i32 {
                filled_operating_positions.push(Vector3::new(x as f32, y as f32, z as f32));
            }
        }
    }
    filled_operating_positions
}
pub fn fill_line_from_a_to_b(a_op_pos: Vector3<f32>, b_op_pos: Vector3<f32>) -> Vec<Vector3<f32>> {
    //bresenham_line_algorithm in 3D! This is always fun to implement tbh ^u^
    let a_rounded = [
        a_op_pos.x.round() as i32,
        a_op_pos.y.round() as i32,
        a_op_pos.z.round() as i32,
    ];
    let b_rounded = [
        b_op_pos.x.round() as i32,
        b_op_pos.y.round() as i32,
        b_op_pos.z.round() as i32,
    ];

    let mut p = a_rounded;
    let mut delta = [0i32; 3];
    let mut abs_delta = [0i32; 3];
    let mut step = [0i32; 3];
    for i in 0..3 {
        delta[i] = b_rounded[i] - a_rounded[i];
        abs_delta[i] = delta[i].abs();
        step[i] = delta[i].signum();
    }

    //the longest axis drives the loop, the other two are the ones we can step
    let (major, u, v) = if abs_delta[0] >= abs_delta[1] && abs_delta[0] >= abs_delta[2] {
        (0, 1, 2)
    } else if abs_delta[1] >= abs_delta[2] {
        (1, 2, 0)
    } else {
        (2, 0, 1)
    };

    let steps = abs_delta[major];
    let mut err = [
        2 * abs_delta[u] - abs_delta[major],
        2 * abs_delta[v] - abs_delta[major],
    ];

    let mut filled_operating_positions = Vec::<Vector3<f32>>::with_capacity(steps as usize + 1);
    for _ in 0..=steps {
        filled_operating_positions.push(Vector3::new(p[0] as f32, p[1] as f32, p[2] as f32));

        if err[0] > 0 {
            err[0] -= 2 * abs_delta[major];
            p[u] += step[u];
        }
        if err[1] > 0 {
            err[1] -= 2 * abs_delta[major];
            p[v] += step[v];
        }
        p[major] += step[major];
        err[0] += 2 * abs_delta[u];
        err[1] += 2 * abs_delta[v];
    }
    filled_operating_positions
}
pub fn magic_fill_from_a(a: Vector3<f32>, scene: &VoxelScene) -> Vec<Vector3<f32>> {
    let Some(base_color_to_match) = scene
        .color_of_top_current_selection_voxel_at_pos(VoxelScenePosition::from_voxel_position(a))
    else {
        return Vec::new();
    };
    let mut selected_positions: HashSet<VoxelScenePosition> = HashSet::new();
    let mut directions: Vec<Vector3<f32>> = vec![
        Vector3::new(-1.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, -1.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 0.0, -1.0),
        Vector3::new(0.0, 0.0, 1.0),
    ];

    if scene.get_skewed_mode_status() {
        directions.extend([
            Vector3::new(-1.0, -1.0, 0.0),
            Vector3::new(-1.0, 1.0, 0.0),
            Vector3::new(1.0, -1.0, 0.0),
            Vector3::new(1.0, 1.0, 0.0),
            Vector3::new(-1.0, 0.0, -1.0),
            Vector3::new(-1.0, 0.0, 1.0),
            Vector3::new(1.0, 0.0, -1.0),
            Vector3::new(1.0, 0.0, 1.0),
            Vector3::new(0.0, -1.0, -1.0),
            Vector3::new(0.0, -1.0, 1.0),
            Vector3::new(0.0, 1.0, -1.0),
            Vector3::new(0.0, 1.0, 1.0),
            Vector3::new(-1.0, -1.0, -1.0),
            Vector3::new(-1.0, -1.0, 1.0),
            Vector3::new(-1.0, 1.0, -1.0),
            Vector3::new(-1.0, 1.0, 1.0),
            Vector3::new(1.0, -1.0, -1.0),
            Vector3::new(1.0, -1.0, 1.0),
            Vector3::new(1.0, 1.0, -1.0),
            Vector3::new(1.0, 1.0, 1.0),
        ]);
    }
    let mut queue = Vec::new();
    queue.push(VoxelScenePosition::from_voxel_position(a));
    while let Some(poped) = queue.pop() {
        if let Some(voxel_color) = scene.color_of_top_current_selection_voxel_at_pos(poped) {
            if base_color_to_match == voxel_color {
                selected_positions.insert(poped);
                for dir in directions.iter() {
                    let new_pos = poped + VoxelScenePosition::from_voxel_position(*dir);
                    if !selected_positions.contains(&new_pos) {
                        queue.push(new_pos);
                    }
                }
            }
        }
    }
    selected_positions
        .to_owned()
        .into_iter()
        .map(|scene_pos| vec3(scene_pos.x as f32, scene_pos.y as f32, scene_pos.z as f32))
        .collect::<Vec<Vector3<f32>>>()
}
//use n=0 for temporary voxel for the extrusion select tool
pub fn fill_plane_face_nth_extrusion(
    scene: &VoxelScene,
    extrusion: f32,
    voxel_position: Vector3<f32>,
    fill_direction: ExtendFillDirection,
) -> Vec<Vector3<f32>> {
    let start_pos = VoxelScenePosition::from_voxel_position(voxel_position);
    if !scene.has_voxel_at(start_pos) {
        return Vec::new();
    }
    let mut selected_positions: HashSet<VoxelScenePosition> = HashSet::new();
    let mut directions: Vec<Vector3<f32>> = match fill_direction {
        ExtendFillDirection::XPlane => vec![
            Vector3::new(0.0, -1.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(0.0, 0.0, -1.0),
            Vector3::new(0.0, 0.0, 1.0),
        ],
        ExtendFillDirection::YPlane => vec![
            Vector3::new(-1.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(0.0, 0.0, -1.0),
            Vector3::new(0.0, 0.0, 1.0),
        ],
        ExtendFillDirection::ZPlane => vec![
            Vector3::new(-1.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(0.0, -1.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
        ],
    };

    if scene.get_skewed_mode_status() {
        match fill_direction {
            ExtendFillDirection::XPlane => directions.extend([
                Vector3::new(0.0, -1.0, -1.0),
                Vector3::new(0.0, -1.0, 1.0),
                Vector3::new(0.0, 1.0, -1.0),
                Vector3::new(0.0, 1.0, 1.0),
            ]),
            ExtendFillDirection::YPlane => directions.extend([
                Vector3::new(-1.0, 0.0, -1.0),
                Vector3::new(-1.0, 0.0, 1.0),
                Vector3::new(1.0, 0.0, -1.0),
                Vector3::new(1.0, 0.0, 1.0),
            ]),
            ExtendFillDirection::ZPlane => directions.extend([
                Vector3::new(-1.0, -1.0, 0.0),
                Vector3::new(-1.0, 1.0, 0.0),
                Vector3::new(1.0, -1.0, 0.0),
                Vector3::new(1.0, 1.0, 0.0),
            ]),
        }
    }

    let mut queue = Vec::new();
    queue.push(start_pos);
    while let Some(poped) = queue.pop() {
        if selected_positions.contains(&poped) {
            continue;
        }
        if scene.has_voxel_at(poped) {
            selected_positions.insert(poped);
            if voxel_is_part_of_face(&poped, &fill_direction, scene) {
                for dir in directions.iter() {
                    let new_pos = poped + VoxelScenePosition::from_voxel_position(*dir);
                    if !selected_positions.contains(&new_pos)
                        && voxel_is_part_of_face(&new_pos, &fill_direction, scene)
                    {
                        queue.push(new_pos);
                    }
                }
            }
        }
    }
    let extrusion_direction: Vector3<i32> = match fill_direction {
        ExtendFillDirection::XPlane => vec3(1, 0, 0),
        ExtendFillDirection::YPlane => vec3(0, 1, 0),
        ExtendFillDirection::ZPlane => vec3(0, 0, 1),
    };
    //let sign: i32 = if extrusion >= 0.0 { 1 } else { -1 };
    let sign: i32 = extrusion.signum() as i32;
    let extrusion_amount: i32 = extrusion.abs().round() as i32;
    let base: Vec<VoxelScenePosition> = selected_positions.iter().copied().collect();
    for n in 1..=extrusion_amount {
        for pos in base.iter() {
            selected_positions.insert(VoxelScenePosition {
                x: pos.x + extrusion_direction.x * n * sign,
                y: pos.y + extrusion_direction.y * n * sign,
                z: pos.z + extrusion_direction.z * n * sign,
            });
        }
    }
    selected_positions
        .into_iter()
        .map(|scene_pos| vec3(scene_pos.x as f32, scene_pos.y as f32, scene_pos.z as f32))
        .collect::<Vec<Vector3<f32>>>()
}
//used  so inner voxels in a given plane are not considered a face
fn voxel_is_part_of_face(
    voxel_position: &VoxelScenePosition,
    fill_direction: &ExtendFillDirection,
    scene: &VoxelScene,
) -> bool {
    match fill_direction {
        ExtendFillDirection::XPlane => {
            return !scene.has_voxel_at(*voxel_position + VoxelScenePosition { x: 1, y: 0, z: 0 })
                || !scene.has_voxel_at(*voxel_position + VoxelScenePosition { x: -1, y: 0, z: 0 });
        }
        ExtendFillDirection::YPlane => {
            return !scene.has_voxel_at(*voxel_position + VoxelScenePosition { x: 0, y: 1, z: 0 })
                || !scene.has_voxel_at(*voxel_position + VoxelScenePosition { x: 0, y: -1, z: 0 });
        }
        ExtendFillDirection::ZPlane => {
            return !scene.has_voxel_at(*voxel_position + VoxelScenePosition { x: 0, y: 0, z: 1 })
                || !scene.has_voxel_at(*voxel_position + VoxelScenePosition { x: 0, y: 0, z: -1 });
        }
    }
}
