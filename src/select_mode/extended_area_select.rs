use cgmath::{MetricSpace, Point3, Vector3, point3, vec3};

use crate::{
    brushes::brush::Brush,
    filler::{ExtendFillDirection, fill_plane_face_nth_extrusion, fill_positions_from_a_to_b},
    raycast::{
        find_first_voxel_to_intersect_ray, find_pos_of_ray_vectors_closest_point_to_voxel_pos,
        raycast_compute_from_mouse_position,
    },
    select_mode::select_mode::{
        SelectMode, clamp_voxel_selection_to_maintain_ascpect_ratio_mod_key_conditional,
    },
    tools::key_input_manager::ModifierKeysStatus,
};

pub struct ExtendedAreaSelectMode {
    face_selected: bool,
    fill_direction: Option<ExtendFillDirection>,
    face_voxel_pos: Option<Vector3<f32>>,
}
impl ExtendedAreaSelectMode {
    pub fn new() -> Self {
        Self {
            face_selected: false,
            fill_direction: None,
            face_voxel_pos: None,
        }
    }
}
impl SelectMode for ExtendedAreaSelectMode {
    fn mouse_down(
        &mut self,
        mouse_x: f64,
        mouse_y: f64,
        _modifier_key_status: ModifierKeysStatus,
        camera: &crate::camera::Camera,
        scene: &mut crate::voxel_scene::VoxelScene,
        config: &wgpu::SurfaceConfiguration,
        tool: &mut Box<dyn crate::tools::tool::Tool>,
        brush: &Brush,
    ) {
        let ray = raycast_compute_from_mouse_position(
            camera,
            mouse_x,
            mouse_y,
            config.width as f64,
            config.height as f64,
        );
        if self.face_selected {
            if let Some(face_voxel_pos) = self.face_voxel_pos
                && let Some(fill_dir) = self.fill_direction
            {
                let closest_point =
                    find_pos_of_ray_vectors_closest_point_to_voxel_pos(ray, face_voxel_pos);
                let extrusion = match fill_dir {
                    ExtendFillDirection::XPlane => closest_point.x - face_voxel_pos.x,
                    ExtendFillDirection::YPlane => closest_point.y - face_voxel_pos.y,
                    ExtendFillDirection::ZPlane => closest_point.z - face_voxel_pos.z,
                };
                for pos in fill_plane_face_nth_extrusion(scene, extrusion, face_voxel_pos, fill_dir)
                {
                    tool.operate_with_position(pos, scene, brush);
                }
                self.face_selected = false;
                self.face_voxel_pos = None;
                self.face_selected = false;
            }
        } else {
            let hit = find_first_voxel_to_intersect_ray(ray, scene);
            if let Some((intercept_pos, voxel_pos)) = hit {
                self.fill_direction = Some(ExtendFillDirection::from_voxel_and_intercept_position(
                    &voxel_pos,
                    &intercept_pos,
                ));
                self.face_selected = true;
                self.face_voxel_pos = Some(voxel_pos);
            }
        }
    }
    fn mouse_up(
        &mut self,
        mouse_x: f64,
        mouse_y: f64,
        modifier_key_status: ModifierKeysStatus,
        camera: &crate::camera::Camera,
        scene: &mut crate::voxel_scene::VoxelScene,
        config: &wgpu::SurfaceConfiguration,
        tool: &mut Box<dyn crate::tools::tool::Tool>,
        brush: &Brush,
    ) {
        //nothing
    }

    fn temp_draw_on_mouse_hover(
        &mut self,
        mouse_x: f64,
        mouse_y: f64,
        modifier_key_status: ModifierKeysStatus,
        camera: &crate::camera::Camera,
        scene: &mut crate::voxel_scene::VoxelScene,
        config: &wgpu::SurfaceConfiguration,
        tool: &mut Box<dyn crate::tools::tool::Tool>,
        brush: &Brush,
    ) {
        let ray = raycast_compute_from_mouse_position(
            camera,
            mouse_x,
            mouse_y,
            config.width as f64,
            config.height as f64,
        );
        let hit = find_first_voxel_to_intersect_ray(ray, scene);
        if self.face_selected {
            if let Some(face_voxel_pos) = self.face_voxel_pos
                && let Some(fill_dir) = self.fill_direction
            {
                let closest_point =
                    find_pos_of_ray_vectors_closest_point_to_voxel_pos(ray, face_voxel_pos);
                let extrusion = match fill_dir {
                    ExtendFillDirection::XPlane => closest_point.x - face_voxel_pos.x,
                    ExtendFillDirection::YPlane => closest_point.y - face_voxel_pos.y,
                    ExtendFillDirection::ZPlane => closest_point.z - face_voxel_pos.z,
                };
                for pos in fill_plane_face_nth_extrusion(scene, extrusion, face_voxel_pos, fill_dir)
                {
                    tool.temp_operate_with_position(pos, scene, brush);
                }
            }
        } else if let Some((intercept_pos, voxel_pos)) = hit
            && let Some(voxel) =
                scene.get_voxel_from_position_prioritizing_first_selected_set(voxel_pos)
            && !voxel.is_grid()
        {
            for pos in fill_plane_face_nth_extrusion(
                scene,
                0.0,
                voxel_pos,
                ExtendFillDirection::from_voxel_and_intercept_position(&voxel_pos, &intercept_pos),
            ) {
                scene.select_voxel_at_position(pos);
            }
        } else {
            scene.force_voxel_scene_update();
        }
    }
    fn cursor_name(&self) -> &'static str {
        if self.face_selected { "xee" } else { "xe" }
    }

    fn name(&self) -> &'static str {
        "Extended"
    }

    fn tooltip(&self) -> &'static str {
        "Extended Area Select(Shortcut:E)\n(Shift) to clamp initial selection  to square/cube"
    }
}
