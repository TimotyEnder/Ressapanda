use cgmath::{InnerSpace, Vector3};

use crate::{
    brushes::brush::Brush,
    filler::{ExtendFillDirection, fill_plane_face_nth_extrusion},
    raycast::{
        Ray, find_first_voxel_to_intersect_ray, ray_axis_signed_distance, ray_plane_intersection,
        raycast_compute_from_mouse_position,
    },
    select_mode::select_mode::SelectMode,
    tools::key_input_manager::ModifierKeysStatus,
};

pub struct ExtrusionSelectMode {
    face_selected: bool,
    fill_direction: Option<ExtendFillDirection>,
    face_voxel_pos: Option<Vector3<f32>>,
}
impl ExtrusionSelectMode {
    pub fn new() -> Self {
        Self {
            face_selected: false,
            fill_direction: None,
            face_voxel_pos: None,
        }
    }

    fn extrusion_from_ray(
        &self,
        ray: &Ray,
        face_voxel_pos: Vector3<f32>,
        fill_dir: ExtendFillDirection,
    ) -> Option<f32> {
        let axis = match fill_dir {
            ExtendFillDirection::XPlane => Vector3::new(1.0, 0.0, 0.0),
            ExtendFillDirection::YPlane => Vector3::new(0.0, 1.0, 0.0),
            ExtendFillDirection::ZPlane => Vector3::new(0.0, 0.0, 1.0),
        };
        let (n1, n2) = match fill_dir {
            ExtendFillDirection::XPlane => {
                (Vector3::new(0.0, 1.0, 0.0), Vector3::new(0.0, 0.0, 1.0))
            }
            ExtendFillDirection::YPlane => {
                (Vector3::new(1.0, 0.0, 0.0), Vector3::new(0.0, 0.0, 1.0))
            }
            ExtendFillDirection::ZPlane => {
                (Vector3::new(1.0, 0.0, 0.0), Vector3::new(0.0, 1.0, 0.0))
            }
        };
        let (best, other) = if ray.direction.dot(n1).abs() >= ray.direction.dot(n2).abs() {
            (n1, n2)
        } else {
            (n2, n1)
        };
        for normal in [best, other] {
            if let Some(hit) = ray_plane_intersection(ray, face_voxel_pos, normal) {
                return Some(match fill_dir {
                    ExtendFillDirection::XPlane => hit.x - face_voxel_pos.x,
                    ExtendFillDirection::YPlane => hit.y - face_voxel_pos.y,
                    ExtendFillDirection::ZPlane => hit.z - face_voxel_pos.z,
                });
            }
        }
        ray_axis_signed_distance(ray, face_voxel_pos, axis)
    }
}
impl SelectMode for ExtrusionSelectMode {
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

        let hit = find_first_voxel_to_intersect_ray(ray, scene);
        if let Some((intercept_pos, voxel_pos)) = hit {
            self.fill_direction = Some(ExtendFillDirection::from_voxel_and_intercept_position(
                &voxel_pos,
                intercept_pos,
            ));
            self.face_selected = true;
            self.face_voxel_pos = Some(voxel_pos);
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
                if let Some(extrusion) = self.extrusion_from_ray(&ray, face_voxel_pos, fill_dir) {
                    for pos in
                        fill_plane_face_nth_extrusion(scene, extrusion, face_voxel_pos, fill_dir)
                    {
                        tool.operate_with_position(pos, scene, brush);
                    }
                }
            }
            self.face_selected = false;
            self.face_voxel_pos = None;
            self.fill_direction = None;
        }
    }

    fn temp_draw_on_mouse_hover(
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
                let extrusion = self
                    .extrusion_from_ray(&ray, face_voxel_pos, fill_dir)
                    .unwrap_or(0.0);
                let positions =
                    fill_plane_face_nth_extrusion(scene, extrusion, face_voxel_pos, fill_dir);
                for pos in positions {
                    tool.temp_operate_with_position(pos, scene, brush);
                }
            }
        } else if let Some((intercept_pos, voxel_pos)) =
            find_first_voxel_to_intersect_ray(ray, scene)
            && let Some(voxel) =
                scene.get_voxel_from_position_prioritizing_first_selected_set(voxel_pos)
            && !voxel.is_grid()
        {
            for pos in fill_plane_face_nth_extrusion(
                scene,
                0.0,
                voxel_pos,
                ExtendFillDirection::from_voxel_and_intercept_position(&voxel_pos, intercept_pos),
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
        "Extrusion Select"
    }

    fn tooltip(&self) -> &'static str {
        "Extrusion Select (Shortcut:E). Extrudes a face along its normal in either direction. Skewed mode includes diagonal neighbours in  face selection"
    }
}
