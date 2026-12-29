use crate::{
    brushes::brush::Brush, select_mode::select_mode::SelectMode,
    tools::key_input_manager::ModifierKeysStatus,
};

pub struct CircleSelectMode {}

impl CircleSelectMode {
    pub fn new() -> Self {
        Self {}
    }
}

impl SelectMode for CircleSelectMode {
    fn mouse_down(
        &mut self,
        _mouse_x: f64,
        _mouse_y: f64,
        _modifier_key_status: ModifierKeysStatus,
        _camera: &crate::camera::Camera,
        _scene: &mut crate::voxel_scene::VoxelScene,
        _config: &wgpu::SurfaceConfiguration,
        _tool: &mut Box<dyn crate::tools::tool::Tool>,
        _brush: &Brush,
    ) {
    }

    fn mouse_up(
        &mut self,
        _mouse_x: f64,
        _mouse_y: f64,
        _modifier_key_status: ModifierKeysStatus,
        _camera: &crate::camera::Camera,
        _scene: &mut crate::voxel_scene::VoxelScene,
        _config: &wgpu::SurfaceConfiguration,
        _tool: &mut Box<dyn crate::tools::tool::Tool>,
        _brush: &Brush,
    ) {
    }

    fn temp_draw_on_mouse_hover(
        &mut self,
        _mouse_x: f64,
        _mouse_y: f64,
        _modifier_key_status: ModifierKeysStatus,
        _camera: &crate::camera::Camera,
        _scene: &mut crate::voxel_scene::VoxelScene,
        _config: &wgpu::SurfaceConfiguration,
        _tool: &mut Box<dyn crate::tools::tool::Tool>,
        _brush: &Brush,
    ) {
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
