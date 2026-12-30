use cgmath::{Point3, Vector3};

use crate::{
    brushes::brush::Brush,
    filler::fill_circle_from_center_and_point,
    raycast::{find_first_voxel_to_intersect_ray, raycast_compute_from_mouse_position},
    select_mode::select_mode::SelectMode,
    tools::key_input_manager::ModifierKeysStatus,
};

pub struct CircleSelectMode {
    center_opt: Option<(Point3<f32>, Vector3<f32>)>,
}

impl CircleSelectMode {
    pub fn new() -> Self {
        Self { center_opt: None }
    }
}

impl SelectMode for CircleSelectMode {
    fn mouse_down(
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
        self.center_opt = find_first_voxel_to_intersect_ray(ray, scene);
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
        if let Some((center_intersect_pos, center_voxel_pos)) = self.center_opt {
            if let Some((point_intersect_pos, point_voxel_pos)) =
                find_first_voxel_to_intersect_ray(ray, scene)
            {
                let mut center_operating_point = center_voxel_pos;
                let mut operating_point = point_voxel_pos;
                let skewed = scene.get_skewed_mode_status();
                if tool.name().contains("Add") {
                    if tool.name().contains("Add") {
                        if let Some(prev_voxel) = scene
                            .get_voxel_from_position_prioritizing_first_selected_set(
                                center_voxel_pos,
                            )
                        {
                            center_operating_point = prev_voxel
                                .point_on_voxel_grid_closest_to_point(center_intersect_pos, skewed);
                        }
                        if let Some(voxel) = scene
                            .get_voxel_from_position_prioritizing_first_selected_set(
                                point_voxel_pos,
                            )
                        {
                            operating_point = voxel
                                .point_on_voxel_grid_closest_to_point(point_intersect_pos, skewed);
                            tool.operate_with_position(
                                Vector3::new(
                                    operating_point.x,
                                    operating_point.y,
                                    operating_point.z,
                                ),
                                scene,
                                brush,
                            );
                        }
                    }
                }
                for list_voxel in fill_circle_from_center_and_point(
                    center_operating_point,
                    operating_point,
                    modifier_key_status,
                ) {
                    tool.operate_with_position(list_voxel, scene, brush);
                }
            }
            self.center_opt = None;
        } else {
            scene.force_voxel_scene_update();
        }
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
        if let Some((intersect_position, voxel_position)) =
            find_first_voxel_to_intersect_ray(ray, scene)
        {
            if let Some((center_intersect_position, center_voxel_position)) = self.center_opt {
                let mut center_operating_point = center_voxel_position;
                let mut operating_point = voxel_position;
                let skewed = scene.get_skewed_mode_status();
                if tool.name().contains("Add") {
                    if let Some(prev_voxel) = scene
                        .get_voxel_from_position_prioritizing_first_selected_set(
                            center_voxel_position,
                        )
                    {
                        center_operating_point = prev_voxel.point_on_voxel_grid_closest_to_point(
                            center_intersect_position,
                            skewed,
                        );
                    }
                    if let Some(voxel) = scene
                        .get_voxel_from_position_prioritizing_first_selected_set(voxel_position)
                    {
                        operating_point =
                            voxel.point_on_voxel_grid_closest_to_point(intersect_position, skewed);
                        tool.temp_operate_with_position(
                            Vector3::new(operating_point.x, operating_point.y, operating_point.z),
                            scene,
                            brush,
                        );
                    }
                }
                for list_voxel in fill_circle_from_center_and_point(
                    center_operating_point,
                    voxel_position,
                    modifier_key_status,
                ) {
                    tool.temp_operate_with_position(list_voxel, scene, brush);
                }
            } else {
                let skewed = scene.get_skewed_mode_status();
                match tool.name() {
                    "Add" => {
                        if let Some(voxel) = scene
                            .get_voxel_from_position_prioritizing_first_selected_set(voxel_position)
                        {
                            let point = voxel
                                .point_on_voxel_grid_closest_to_point(intersect_position, skewed);
                            tool.temp_operate_with_position(
                                Vector3::new(point.x, point.y, point.z),
                                scene,
                                &Brush {
                                    color: crate::color::VoxelColor {
                                        r: brush.color.r,
                                        g: brush.color.g,
                                        b: brush.color.b,
                                        a: 0.5,
                                    },
                                },
                            );
                        }
                    }
                    _ => tool.temp_operate_with_position(voxel_position, scene, brush),
                }
            }
        } else {
            scene.force_voxel_scene_update();
        }
    }

    fn cursor_name(&self) -> &'static str {
        "xc"
    }

    fn name(&self) -> &'static str {
        "Circle"
    }

    fn tooltip(&self) -> &'static str {
        "Circle Select Mode (Shortcut:U). Drag to select a circular area"
    }
}
