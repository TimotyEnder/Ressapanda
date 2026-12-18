use cgmath::{Deg, Point3, Quaternion, Vector3};
use cgmath::{prelude::*, vec3};
use egui::Color32;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, Sub};
use std::sync::{Arc, Mutex};

use crate::brushes::brush::Brush;
use crate::camera::Camera;
use crate::change::change::{Change, History, VoxelSnapshot};
use crate::conversion_utils::snap_vector_to_flat_direction;
use crate::filler::fill_positions_from_a_to_b;
use crate::save::{SaveFile, SavedVoxelGroup};
use crate::tools::key_input_manager::ModifierKeysStatus;
use crate::{
    color::VoxelColor,
    voxel_instance::{RawVoxelInstance, VoxelInstance},
};
#[derive(Clone, Copy)]
pub enum FlipAxis {
    X,
    Y,
    Z,
}
pub struct GridVoxelDimensions {
    pub width: f32,  //x coord size
    pub length: f32, //z coord size
}
pub type VoxelGroupId = u64;

pub struct VoxelSceneRenderBuffers {
    pub opaque_voxels: Vec<RawVoxelInstance>,
    pub transparent_voxels: Vec<RawVoxelInstance>,
    pub temporary_voxels: Vec<RawVoxelInstance>,
}

#[derive(Clone)]
pub struct VoxelGroup {
    pub position_to_voxel: BTreeMap<VoxelScenePosition, VoxelInstance>,
    pub name: String,
    pub id: VoxelGroupId,
    pub visible: bool,
    pub editing_name: bool,
    pub center: Vector3<f32>,
}
impl VoxelGroup {
    pub fn orientation_cross() -> Self {
        let voxels = vec![
            VoxelInstance::new(vec3(1.0, 0.0, 0.0), VoxelColor::new(1.0, 0.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(2.0, 0.0, 0.0), VoxelColor::new(1.0, 0.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(3.0, 0.0, 0.0), VoxelColor::new(1.0, 0.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(4.0, 0.0, 0.0), VoxelColor::new(1.0, 0.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 1.0, 0.0), VoxelColor::new(0.0, 1.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 2.0, 0.0), VoxelColor::new(0.0, 1.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 3.0, 0.0), VoxelColor::new(0.0, 1.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 4.0, 0.0), VoxelColor::new(0.0, 1.0, 0.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 0.0, 1.0), VoxelColor::new(0.0, 0.0, 1.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 0.0, 2.0), VoxelColor::new(0.0, 0.0, 1.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 0.0, 3.0), VoxelColor::new(0.0, 0.0, 1.0, 1.0)),
            VoxelInstance::new(vec3(0.0, 0.0, 4.0), VoxelColor::new(0.0, 0.0, 1.0, 1.0)),
        ];
        let mut position_to_voxel = BTreeMap::new();
        for voxel in voxels {
            position_to_voxel.insert(
                VoxelScenePosition::from_voxel_position(voxel.get_position()),
                voxel,
            );
        }
        Self {
            position_to_voxel: position_to_voxel,
            name: String::from("OrientationCross"),
            visible: true,
            editing_name: false,
            center: vec3(0.0, 0.0, 0.0),
            id: 0,
        }
    }
    pub fn to_saved(&self) -> SavedVoxelGroup {
        SavedVoxelGroup {
            visible: self.visible,
            name: self.name.clone(),
            voxels: self
                .position_to_voxel
                .values()
                .map(|voxel| voxel.to_saved())
                .collect(),
            id: self.id,
        }
    }
    pub fn from_saved(save: SavedVoxelGroup) -> Self {
        let mut position_to_voxel = BTreeMap::new();
        for voxel in save.voxels {
            let scene_pos = VoxelScenePosition {
                x: voxel.x,
                y: voxel.y,
                z: voxel.z,
            };
            let voxel = VoxelInstance::from_saved(voxel);
            position_to_voxel.insert(scene_pos, voxel);
        }
        Self {
            position_to_voxel: position_to_voxel,
            name: save.name,
            visible: save.visible,
            editing_name: false,
            center: vec3(0.0, 0.0, 0.0),
            id: save.id,
        }
    }
    pub fn voxel_grid_group(dimensions: &GridVoxelDimensions) -> Self {
        Self {
            position_to_voxel: Self::voxel_grid_with_dimensions(dimensions),
            name: String::from("Grid Voxel Group"),
            visible: true,
            editing_name: false,
            center: vec3(0.0, 0.0, 0.0),
            id: 0,
        }
    }
    pub fn merge_with(&mut self, other: VoxelGroup) {
        self.position_to_voxel.extend(other.position_to_voxel);
    }
    pub fn negative_merge_with(&mut self, other: VoxelGroup) {
        for (position, _) in other.position_to_voxel.iter() {
            self.position_to_voxel.remove(position);
        }
    }
    pub fn as_a_copy_of(other: &VoxelGroup, name: String, id_counter: VoxelGroupId) -> Self {
        Self {
            position_to_voxel: BTreeMap::clone(&other.position_to_voxel),
            name: name,
            visible: other.visible,
            editing_name: true,
            center: other.center,
            id: id_counter,
        }
    }
    pub fn new(name: String, id_counter: VoxelGroupId) -> Self {
        Self {
            position_to_voxel: BTreeMap::new(),
            name: name,
            visible: true,
            editing_name: true,
            center: vec3(0.0, 0.0, 0.0),
            id: id_counter,
        }
    }
    fn voxel_grid_with_dimensions(
        dimensions: &GridVoxelDimensions,
    ) -> BTreeMap<VoxelScenePosition, VoxelInstance> {
        let mut map = BTreeMap::new();
        for position in fill_positions_from_a_to_b(
            Vector3 {
                x: -(dimensions.width / 2.0),
                y: 0.0,
                z: -(dimensions.length / 2.0),
            },
            Vector3 {
                x: dimensions.width / 2.0,
                y: 0.0,
                z: dimensions.length / 2.0,
            },
        ) {
            let voxel_scene_position = VoxelScenePosition::from_voxel_position(position);
            let voxel = VoxelInstance::new_grid_voxel(
                position,
                VoxelColor::new(
                    crate::color::srgb_to_linear(0.4845),
                    crate::color::srgb_to_linear(0.4845),
                    crate::color::srgb_to_linear(0.4845),
                    1.0,
                ),
            );
            map.insert(voxel_scene_position, voxel);
        }
        map
    }
}
pub struct VoxelScene {
    voxel_groups: Vec<VoxelGroup>,
    render_buffers: VoxelSceneRenderBuffers,
    current_voxel_groups_selected: Vec<usize>,
    shift_selected_voxel_group: Option<usize>,
    temporary_voxels: Vec<VoxelInstance>,
    voxels_changed: bool,
    voxels_added_or_removed: bool,
    voxel_group_name_counter: usize,
    voxel_group_id_counter: VoxelGroupId,
    saved: bool,
    pub grid_voxel_dimensions: GridVoxelDimensions,
    history: Arc<Mutex<History>>,
    current_change: Option<Change>,
    current_fragment: Option<BTreeMap<VoxelGroupId, BTreeSet<VoxelScenePosition>>>,
    current_grass_zone: Option<BTreeMap<VoxelGroupId, BTreeSet<VoxelScenePosition>>>,
    current_color_change: Option<Color32>,
    skewed_editing_mode: bool,
}
impl VoxelScene {
    pub fn orientating_cross_scene() -> Self {
        let orientation_cross = VoxelGroup::orientation_cross();

        Self {
            render_buffers: VoxelSceneRenderBuffers {
                temporary_voxels: Vec::new(),
                transparent_voxels: Vec::new(),
                opaque_voxels: Vec::new(),
            },
            voxel_groups: vec![orientation_cross],
            current_voxel_groups_selected: vec![0],
            temporary_voxels: vec![],
            voxels_changed: true,
            voxels_added_or_removed: true,
            voxel_group_name_counter: 0,
            saved: false,
            grid_voxel_dimensions: GridVoxelDimensions {
                width: 32.0,
                length: 32.0,
            },
            shift_selected_voxel_group: None,
            voxel_group_id_counter: 0,
            history: Arc::new(Mutex::new(History::new())),
            current_change: None,
            current_fragment: None,
            current_grass_zone: None,
            current_color_change: None,
            skewed_editing_mode: false,
        }
    }
    pub fn to_saved(&self) -> SaveFile {
        SaveFile {
            panda: String::from("RESSA!"),
            version: format!("{}", env!("CARGO_PKG_VERSION")),
            groups: self
                .voxel_groups
                .iter()
                .enumerate()
                .filter(|(index, _)| *index > 0)
                .map(|(_, group)| group)
                .map(|group| group.to_saved())
                .collect(),
            name_counter: self.voxel_group_name_counter,
            id_counter: self.voxel_group_id_counter,
            grid_voxel_dimensions_length: self.grid_voxel_dimensions.length,
            grid_voxel_dimensions_width: self.grid_voxel_dimensions.width,
        }
    }
    pub fn from_saved(save: SaveFile) -> Self {
        let grid_dim = GridVoxelDimensions {
            length: save.grid_voxel_dimensions_length,
            width: save.grid_voxel_dimensions_width,
        };
        let mut voxel_groups = vec![VoxelGroup::voxel_grid_group(&grid_dim)];
        for group in save.groups {
            voxel_groups.push(VoxelGroup::from_saved(group));
        }
        Self {
            render_buffers: VoxelSceneRenderBuffers {
                temporary_voxels: Vec::new(),
                transparent_voxels: Vec::new(),
                opaque_voxels: Vec::new(),
            },
            voxel_groups: voxel_groups,
            current_voxel_groups_selected: vec![1],
            temporary_voxels: Vec::new(),
            voxels_changed: true,
            voxels_added_or_removed: true,
            voxel_group_name_counter: save.name_counter,
            saved: true,
            grid_voxel_dimensions: grid_dim,
            shift_selected_voxel_group: None,
            voxel_group_id_counter: save.id_counter,
            history: Arc::new(Mutex::new(History::new())),
            current_change: None,
            current_fragment: None,
            current_grass_zone: None,
            current_color_change: None,
            skewed_editing_mode: false,
        }
    }
    pub fn new() -> Self {
        let mut voxel_groups = Vec::new();
        let grid_dim = GridVoxelDimensions {
            length: 32.0,
            width: 32.0,
        };
        voxel_groups.push(VoxelGroup::voxel_grid_group(&grid_dim));
        voxel_groups.push(VoxelGroup::new(format!("Voxel Group:{}", 1), 1));
        voxel_groups[1].editing_name = false;
        Self {
            render_buffers: VoxelSceneRenderBuffers {
                temporary_voxels: Vec::new(),
                transparent_voxels: Vec::new(),
                opaque_voxels: Vec::new(),
            },
            voxel_groups: voxel_groups,
            current_voxel_groups_selected: vec![1],
            voxels_changed: true,
            voxels_added_or_removed: false,
            temporary_voxels: Vec::new(),
            voxel_group_name_counter: 2,
            saved: false,
            grid_voxel_dimensions: grid_dim,
            shift_selected_voxel_group: None,
            voxel_group_id_counter: 2,
            history: Arc::new(Mutex::new(History::new())),
            current_change: None,
            current_fragment: None,
            current_grass_zone: None,
            current_color_change: None,
            skewed_editing_mode: false,
        }
    }
    pub fn undo(&mut self) {
        let history = Arc::clone(&self.history);
        if let Some(change) = history.lock().unwrap().undo() {
            change.undo(self);
        }
    }
    pub fn redo(&mut self) {
        let history = Arc::clone(&self.history);
        if let Some(change) = history.lock().unwrap().redo() {
            change.redo(self);
        }
    }
    pub fn prepare_buffer_contents(&mut self) -> &VoxelSceneRenderBuffers {
        if let Some(ref fragment) = self.current_fragment {
            if fragment.is_empty() {
                self.current_fragment = None;
            }
        }
        if let Some(ref grass_zone) = self.current_grass_zone {
            if grass_zone.is_empty() {
                self.current_grass_zone = None;
            }
        }
        if self.voxels_changed {
            self.voxels_changed = false;
            let mut voxel_scene_render_buffers = VoxelSceneRenderBuffers {
                transparent_voxels: Vec::new(),
                temporary_voxels: Vec::new(),
                opaque_voxels: Vec::new(),
            };
            if self.voxels_added_or_removed {
                self.find_center();
            }
            self.voxels_added_or_removed = false;
            if let Some(change) = self.current_change.take() {
                if !change.is_empty() {
                    self.history.lock().unwrap().add_change(change);
                }
            }
            self.current_change = Some(Change::new());
            for i in (0..self.voxel_groups.len()).rev() {
                if self.voxel_groups[i].visible {
                    voxel_scene_render_buffers.opaque_voxels.extend(
                        self.voxel_groups[i]
                            .position_to_voxel
                            .values_mut()
                            .filter(|voxel| voxel.get_color().a >= 0.99)
                            .map(|voxel| voxel.to_raw()),
                    );
                    voxel_scene_render_buffers.transparent_voxels.extend(
                        self.voxel_groups[i]
                            .position_to_voxel
                            .values_mut()
                            .filter(|voxel| voxel.get_color().a < 0.99)
                            .map(|voxel| voxel.to_raw()),
                    );
                }
            }
            voxel_scene_render_buffers
                .temporary_voxels
                .extend(self.temporary_voxels.iter_mut().map(|voxel| voxel.to_raw()));
            self.render_buffers = voxel_scene_render_buffers;
        }
        self.temporary_voxels.clear();
        for voxel_group in self.voxel_groups.iter_mut() {
            voxel_group
                .position_to_voxel
                .values_mut()
                .for_each(|voxel| voxel.unselect());
        }
        &self.render_buffers
    }
    pub fn sort_transparent_voxels(&mut self, camera_position: Point3<f32>) {
        self.render_buffers.transparent_voxels.sort_by(|a, b| {
            b.distance_squared_to(camera_position)
                .total_cmp(&a.distance_squared_to(camera_position))
        });
    }
    pub fn render_buffers(&self) -> &VoxelSceneRenderBuffers {
        &self.render_buffers
    }
    pub fn get_skewed_mode_status(&self) -> bool {
        self.skewed_editing_mode
    }
    pub fn set_skewed_mode_status(&mut self, status: bool) {
        self.skewed_editing_mode = status;
    }
    pub fn is_voxel_scene_changed(&self) -> bool {
        self.voxels_changed
    }
    pub fn force_voxel_scene_update(&mut self) {
        self.voxels_changed = true;
    }
    pub fn reset_fragment(&mut self) {
        for group in self.voxel_groups.iter_mut() {
            for voxel in group.position_to_voxel.values_mut() {
                voxel.fragment_unselect();
            }
        }
        self.current_fragment = None;
    }
    pub fn reset_grass_zone(&mut self) {
        for group in self.voxel_groups.iter_mut() {
            for voxel in group.position_to_voxel.values_mut() {
                voxel.grass_zone_unselect();
            }
        }
        self.current_grass_zone = None;
    }
    fn voxel_above_voxel_on_visible_layer(&self, voxel_pos: &VoxelScenePosition) -> bool {
        let above_pos = VoxelScenePosition {
            x: voxel_pos.x,
            y: voxel_pos.y + 1,
            z: voxel_pos.z,
        };
        for voxel_group in self.voxel_groups.iter().filter(|group| group.visible) {
            if voxel_group.position_to_voxel.contains_key(&above_pos) {
                return true;
            }
        }
        return false;
    }
    pub fn generate_grass_on_grass_zone(
        &mut self,
        min_height: &str,
        max_height: &str,
        concentration_percentage: &str,
        brush: &Brush,
    ) {
        let Some(min_height) = min_height.parse::<i32>().ok() else {
            return;
        };
        let Some(max_height) = max_height.parse::<i32>().ok() else {
            return;
        };
        let Some(concentration_percentage) = concentration_percentage.parse::<f32>().ok() else {
            return;
        };
        if !(0.0..=100.0).contains(&concentration_percentage) {
            return;
        }
        let mut voxels_to_add: Vec<VoxelScenePosition> = Vec::new();
        if let Some(ref grass_zone) = self.current_grass_zone {
            for (voxel_group_id, its_voxels) in grass_zone {
                for grass_pos in its_voxels.iter() {
                    if !self.voxel_above_voxel_on_visible_layer(grass_pos)
                        && ![
                            VoxelScenePosition {
                                x: grass_pos.x + 1,
                                z: grass_pos.z,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x - 1,
                                z: grass_pos.z,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x,
                                z: grass_pos.z + 1,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x,
                                z: grass_pos.z - 1,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x + 1,
                                z: grass_pos.z + 1,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x - 1,
                                z: grass_pos.z - 1,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x + 1,
                                z: grass_pos.z - 1,
                                y: grass_pos.y + 1,
                            },
                            VoxelScenePosition {
                                x: grass_pos.x - 1,
                                z: grass_pos.z + 1,
                                y: grass_pos.y + 1,
                            },
                        ]
                        .iter()
                        .any(|dir| voxels_to_add.contains(dir))
                    {
                        let roll = rand::random_range(1.0..=100.0);
                        if roll < concentration_percentage {
                            let grass_height = rand::random_range(min_height..=max_height);
                            for offset in 1..=grass_height {
                                voxels_to_add.push(VoxelScenePosition {
                                    x: grass_pos.x,
                                    y: grass_pos.y + offset,
                                    z: grass_pos.z,
                                });
                            }
                        }
                    }
                }
            }
        }
        for voxel_position in voxels_to_add {
            for i in self.current_voxel_groups_selected.iter() {
                self.voxel_groups[*i].position_to_voxel.insert(
                    voxel_position.clone(),
                    VoxelInstance::new(
                        Vector3 {
                            x: voxel_position.x as f32,
                            y: voxel_position.y as f32,
                            z: voxel_position.z as f32,
                        },
                        brush.color,
                    ),
                );
                self.current_change
                    .get_or_insert_with(Change::new)
                    .add_step(crate::change::change::Step::VoxelChange {
                        group_id: self.voxel_groups[*i].id,
                        changes: vec![(
                            None,
                            Some(VoxelSnapshot {
                                x: voxel_position.x,
                                y: voxel_position.y,
                                z: voxel_position.z,
                                color: brush.color,
                            }),
                        )],
                    });
            }
        }
        self.reset_grass_zone();
    }
    pub fn make_voxel_group_from_fragment(&mut self) {
        if let Some(ref fragment) = self.current_fragment {
            let mut all_voxels = Vec::new();
            for (group_id, voxels) in fragment {
                let working_group_opt = self
                    .voxel_groups
                    .iter_mut()
                    .find(|group| group.id == *group_id);
                let mut voxel_snapshots = Vec::new();
                if let Some(working_group) = working_group_opt {
                    for pos in voxels.iter() {
                        if let Some(voxel) = working_group.position_to_voxel.remove(pos) {
                            all_voxels.push(voxel);
                            voxel_snapshots.push(voxel.to_snapshot());
                        }
                    }
                    self.current_change
                        .get_or_insert_with(Change::new)
                        .add_step(crate::change::change::Step::VoxelChange {
                            group_id: *group_id,
                            changes: voxel_snapshots
                                .into_iter()
                                .map(|snap| (Some(snap), None))
                                .collect::<Vec<(Option<VoxelSnapshot>, Option<VoxelSnapshot>)>>(),
                        });
                }
            }
            let unique_name = self.turn_name_unique(
                format!("Fragment Group:{}", self.voxel_group_name_counter),
                None,
            );
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::AddGroup {
                    group_id: self.voxel_group_id_counter,
                    name: String::from(&unique_name),
                    visible: true,
                    center: vec3(0.0, 0.0, 0.0),
                });
            let mut new_group = VoxelGroup::new(unique_name, self.voxel_group_id_counter);
            let mut snapshots = Vec::new();
            for voxel in all_voxels.iter_mut() {
                voxel.fragment_unselect();
                snapshots.push(voxel.to_snapshot());
            }
            for voxel in all_voxels {
                new_group.position_to_voxel.insert(
                    VoxelScenePosition::from_voxel_position(voxel.get_position()),
                    voxel,
                );
            }
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::VoxelChange {
                    group_id: new_group.id,
                    changes: snapshots
                        .into_iter()
                        .map(|snap| (None, Some(snap)))
                        .collect::<Vec<(Option<VoxelSnapshot>, Option<VoxelSnapshot>)>>(),
                });
            self.voxel_groups.push(new_group);
            self.voxel_group_id_counter += 1;
            self.voxel_group_name_counter += 1;
            self.reset_fragment();
        }
    }
    pub fn grass_operate_on_voxel_pos(&mut self, position: Vector3<f32>) {
        for voxel_group in self.voxel_groups.iter_mut() {
            Self::grass_operate_on_voxel_pos_with_group(
                self.current_grass_zone.get_or_insert_default(),
                voxel_group,
                position,
            );
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::GrassZoneSelect {
                    group_id: voxel_group.id,
                    position: VoxelScenePosition::from_voxel_position(position),
                });
            self.voxels_changed = true;
        }
    }
    pub fn cut_operate_on_voxel_pos(&mut self, position: Vector3<f32>) {
        for voxel_group in self.voxel_groups.iter_mut() {
            Self::cut_operate_on_voxel_pos_with_group(
                self.current_fragment.get_or_insert_default(),
                voxel_group,
                position,
            );
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::VoxelFragmentSelect {
                    group_id: voxel_group.id,
                    position: VoxelScenePosition::from_voxel_position(position),
                });
            self.voxels_changed = true;
        }
    }
    pub fn grass_operate_on_voxel_pos_with_group(
        grass_zone: &mut BTreeMap<VoxelGroupId, BTreeSet<VoxelScenePosition>>,
        voxel_group: &mut VoxelGroup,
        position: Vector3<f32>,
    ) {
        if !grass_zone.contains_key(&voxel_group.id) {
            grass_zone.insert(voxel_group.id, BTreeSet::new());
        }
        if let Some(voxels) = grass_zone.get_mut(&voxel_group.id) {
            let voxel_scene_pos = VoxelScenePosition::from_voxel_position(position);
            if let Some(voxel_to_cut) = voxel_group.position_to_voxel.get_mut(&voxel_scene_pos) {
                if voxels.contains(&voxel_scene_pos) {
                    voxels.remove(&voxel_scene_pos);
                    voxel_to_cut.grass_zone_unselect();
                    if voxels.is_empty() {
                        grass_zone.remove(&voxel_group.id);
                    }
                } else {
                    voxels.insert(voxel_scene_pos);
                    voxel_to_cut.grass_zone_select();
                }
            }
        }
    }
    pub fn cut_operate_on_voxel_pos_with_group(
        fragment: &mut BTreeMap<VoxelGroupId, BTreeSet<VoxelScenePosition>>,
        voxel_group: &mut VoxelGroup,
        position: Vector3<f32>,
    ) {
        if !fragment.contains_key(&voxel_group.id) {
            fragment.insert(voxel_group.id, BTreeSet::new());
        }
        if let Some(voxels) = fragment.get_mut(&voxel_group.id) {
            let voxel_scene_pos = VoxelScenePosition::from_voxel_position(position);
            if let Some(voxel_to_cut) = voxel_group.position_to_voxel.get_mut(&voxel_scene_pos) {
                if voxels.contains(&voxel_scene_pos) {
                    voxels.remove(&voxel_scene_pos);
                    voxel_to_cut.fragment_unselect();
                    if voxels.is_empty() {
                        fragment.remove(&voxel_group.id);
                    }
                } else {
                    voxels.insert(voxel_scene_pos);
                    voxel_to_cut.fragment_select();
                }
            }
        }
    }
    pub fn give_current_color_change(&mut self) -> Option<Color32> {
        if let Some(color_change) = self.current_color_change.take() {
            return Some(color_change);
        }
        return None;
    }
    pub fn set_color_change(&mut self, color: Option<Color32>) {
        self.current_color_change = color;
    }
    pub fn get_fragment_voxel_counter_per_group(&self) -> Option<Vec<(String, usize)>> {
        if let Some(ref fragment) = self.current_fragment {
            let mut to_ret = Vec::new();
            for voxel_group in self.voxel_groups.iter().filter(|group| group.id != 0) {
                if let Some(voxels) = fragment.get(&voxel_group.id) {
                    to_ret.push((String::from(&voxel_group.name), voxels.len()));
                }
            }
            if to_ret.len() < 1 {
                return None;
            }
            return Some(to_ret);
        }
        return None;
    }
    pub fn get_grass_zone_voxel_counter_per_group(&self) -> Option<Vec<(String, usize)>> {
        if let Some(ref grass_zone) = self.current_grass_zone {
            let mut to_ret = Vec::new();
            for voxel_group in self.voxel_groups.iter().filter(|group| group.id != 0) {
                if let Some(voxels) = grass_zone.get(&voxel_group.id) {
                    to_ret.push((String::from(&voxel_group.name), voxels.len()));
                }
            }
            if to_ret.len() < 1 {
                return None;
            }
            return Some(to_ret);
        }
        return None;
    }
    pub fn get_voxel_grid_dimensions(&self) -> (f32, f32) {
        (
            self.grid_voxel_dimensions.width,
            self.grid_voxel_dimensions.length,
        )
    }
    pub fn resize_voxel_grid_dimensions(&mut self, width: &str, length: &str) {
        let width_num_opt = width.parse::<f32>().ok();
        let length_num_opt = length.parse::<f32>().ok();
        if let Some(length_num) = length_num_opt
            && let Some(width_num) = width_num_opt
        {
            let new_dim = GridVoxelDimensions {
                length: length_num,
                width: width_num,
            };
            if (length_num, width_num)
                != (
                    self.grid_voxel_dimensions.length,
                    self.grid_voxel_dimensions.width,
                )
            {
                self.current_change
                    .get_or_insert_with(Change::new)
                    .add_step(crate::change::change::Step::VoxelGridResize {
                        diff: (
                            (
                                self.grid_voxel_dimensions.width,
                                self.grid_voxel_dimensions.length,
                            ),
                            (width_num, length_num),
                        ),
                    });
                self.grid_voxel_dimensions = new_dim;
                self.voxel_groups[0] = VoxelGroup::voxel_grid_group(&self.grid_voxel_dimensions);
            }
        }
    }
    pub fn get_saved(&self) -> bool {
        self.saved
    }
    pub fn set_saved(&mut self) {
        self.saved = true;
    }
    pub fn get_voxel_instance_count(&self) -> usize {
        self.voxel_groups
            .iter()
            .filter(|voxel_group| voxel_group.visible)
            .map(|vox_group| vox_group.position_to_voxel.len())
            .sum::<usize>()
            + self.temporary_voxels.len()
    }
    pub fn select_voxel_at_position_regardless_of_current_voxel_group_selection(
        &mut self,
        position: Vector3<f32>,
    ) {
        let voxel_scene_position = VoxelScenePosition::from_voxel_position(position);
        for voxel_group in self.voxel_groups.iter_mut().filter(|group| group.id != 0) {
            if let Some(voxel) = voxel_group.position_to_voxel.get_mut(&voxel_scene_position) {
                voxel.select();
            }
        }
        self.voxels_changed = true;
    }
    pub fn select_voxel_at_position(&mut self, position: Vector3<f32>) {
        let voxel_scene_position = VoxelScenePosition::from_voxel_position(position);
        for i in self.current_voxel_groups_selected.iter() {
            if let Some(voxel) = self.voxel_groups[*i]
                .position_to_voxel
                .get_mut(&voxel_scene_position)
            {
                voxel.select();
            }
        }

        self.voxels_changed = true;
    }
    pub fn get_voxel_from_position_prioritizing_first_selected_set(
        &mut self,
        position: Vector3<f32>,
    ) -> Option<&mut VoxelInstance> {
        let voxel_scene_position = VoxelScenePosition::from_voxel_position(position);
        if self.voxel_groups[self.current_voxel_groups_selected[0]]
            .position_to_voxel
            .contains_key(&voxel_scene_position)
        {
            return self.voxel_groups[self.current_voxel_groups_selected[0]]
                .position_to_voxel
                .get_mut(&voxel_scene_position);
        }
        for voxel_group in self.voxel_groups.iter_mut() {
            if let Some(voxel) = voxel_group.position_to_voxel.get_mut(&voxel_scene_position) {
                return Some(voxel);
            }
        }
        None
    }
    pub fn add_temporary_voxels(&mut self, positions: Vec<Vector3<f32>>, color: &VoxelColor) {
        for pos in positions {
            let voxel_to_add =
                VoxelInstance::new(pos, VoxelColor::new(color.r, color.g, color.b, color.a));
            self.voxels_changed = true;
            self.temporary_voxels.push(voxel_to_add);
        }
    }
    pub fn add_voxel(&mut self, position: Vector3<f32>, color: &VoxelColor) {
        let voxel_scene_position = VoxelScenePosition::from_voxel_position(position);

        for i in self.current_voxel_groups_selected.iter() {
            if !self.voxel_groups[*i]
                .position_to_voxel
                .contains_key(&voxel_scene_position)
            {
                let voxel_to_add = VoxelInstance::new(position, *color);
                self.voxels_changed = true;
                self.saved = false;
                self.voxel_groups[*i]
                    .position_to_voxel
                    .insert(voxel_scene_position, voxel_to_add);
                self.current_change
                    .get_or_insert_with(Change::new)
                    .add_step(crate::change::change::Step::VoxelChange {
                        group_id: self.voxel_groups[*i].id,
                        changes: vec![(None, Some(voxel_to_add.to_snapshot()))],
                    });
            }
        }
        self.voxels_added_or_removed = true;
    }
    pub fn remove_voxel(&mut self, position: Vector3<f32>) -> bool {
        let voxel_scene_position = VoxelScenePosition::from_voxel_position(position);
        let mut at_least_one_deletion = false;
        for i in self.current_voxel_groups_selected.iter() {
            if let Some(voxel) = self.voxel_groups[*i]
                .position_to_voxel
                .get(&voxel_scene_position)
            {
                if !voxel.is_grid() {
                    if voxel.is_fragment_selected() {
                        Self::cut_operate_on_voxel_pos_with_group(
                            self.current_fragment.get_or_insert_default(),
                            &mut self.voxel_groups[*i],
                            position,
                        );
                    }
                    self.voxels_changed = true;
                    self.saved = false;
                    let removed_voxel_opt = self.voxel_groups[*i]
                        .position_to_voxel
                        .remove(&voxel_scene_position);
                    at_least_one_deletion = true;
                    if let Some(removed_voxel) = removed_voxel_opt {
                        self.current_change
                            .get_or_insert_with(Change::new)
                            .add_step(crate::change::change::Step::VoxelChange {
                                group_id: self.voxel_groups[*i].id,
                                changes: vec![(Some(removed_voxel.to_snapshot()), None)],
                            });
                    }
                }
            }
        }
        self.voxels_added_or_removed = true;
        return at_least_one_deletion;
    }
    pub fn get_all_voxels(&self) -> Vec<&VoxelInstance> {
        let mut all_voxels = Vec::new();
        for i in 0..self.voxel_groups.len() {
            if self.voxel_groups[i].visible {
                all_voxels.extend(self.voxel_groups[i].position_to_voxel.values());
            }
        }
        all_voxels
    }
    pub fn voxel_groups_ref_mut(&mut self) -> &mut Vec<VoxelGroup> {
        &mut self.voxel_groups
    }
    pub fn current_fragment_ref_mut(
        &mut self,
    ) -> &mut Option<BTreeMap<VoxelGroupId, BTreeSet<VoxelScenePosition>>> {
        &mut self.current_fragment
    }
    pub fn current_grass_zone_ref_mut(
        &mut self,
    ) -> &mut Option<BTreeMap<VoxelGroupId, BTreeSet<VoxelScenePosition>>> {
        &mut self.current_grass_zone
    }
    pub fn current_voxel_group_selected_ref_mut(&mut self) -> &mut Vec<usize> {
        &mut self.current_voxel_groups_selected
    }
    fn find_center(&mut self) {
        for i in self.current_voxel_groups_selected.iter() {
            let calc_center = self.find_center_for_voxel_group(*i);
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::GroupInfoChange {
                    group_id: self.voxel_groups[*i].id,
                    name: None,
                    visible: None,
                    center: Some((self.voxel_groups[*i].center.clone(), calc_center)),
                });
            self.voxel_groups[*i].center = calc_center;
        }
    }
    fn find_center_for_voxel_group(&self, index: usize) -> Vector3<f32> {
        let mut sum = vec3(0.0, 0.0, 0.0);
        let mut n = 0.0;
        for voxel in self.voxel_groups[index].position_to_voxel.values() {
            if !voxel.is_grid() {
                sum += voxel.get_position();
                n += 1.0;
            }
        }
        if n == 0.0 {
            return vec3(0.0, 0.0, 0.0);
        }
        vec3(
            (sum.x / n).round(),
            (sum.y / n).round(),
            (sum.z / n).round(),
        )
    }
    fn global_center_of_selected_groups(&mut self) -> Vector3<f32> {
        let mut global_center = self
            .current_voxel_groups_selected
            .iter()
            .map(|group| self.voxel_groups[*group].center.clone())
            .sum::<Vector3<f32>>()
            / self.current_voxel_groups_selected.len() as f32;
        global_center = global_center.map(|value| value.round());
        global_center
    }
    pub fn reposition_to_calculated_center(&mut self) {
        let global_center = self.global_center_of_selected_groups();
        self.move_by_vector(vec3(-global_center.x, -global_center.y, -global_center.z));
    }
    pub fn rotate_around_center(&mut self, axis: Vector3<f32>, deg: cgmath::Deg<f32>) {
        let global_center = self.global_center_of_selected_groups();
        for i in self.current_voxel_groups_selected.clone() {
            self.rotate_voxel_group_around_center(axis, deg, i, global_center);
            let group_id = self.voxel_groups[i].id;
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::VoxelRotate {
                    group_id,
                    axis,
                    deg,
                    center: global_center,
                });
        }
        self.voxels_changed = true;
        self.saved = false;
    }
    pub fn rotate_voxel_group_around_center(
        &mut self,
        axis: Vector3<f32>,
        deg: cgmath::Deg<f32>,
        index: usize,
        center: Vector3<f32>,
    ) {
        let rotation = Quaternion::from_axis_angle(axis.normalize(), deg);
        let old_keys: Vec<VoxelScenePosition> = self.voxel_groups[index]
            .position_to_voxel
            .iter()
            .filter_map(|(k, v)| (!v.is_grid()).then_some(*k))
            .collect();
        for voxel in self.voxel_groups[index].position_to_voxel.values_mut() {
            if !voxel.is_grid() {
                let computed_float_pos = center + rotation * (voxel.get_position() - center);
                voxel.set_position(vec3(
                    computed_float_pos.x.round(),
                    computed_float_pos.y.round(),
                    computed_float_pos.z.round(),
                ));
            }
        }
        let voxels: Vec<VoxelInstance> = old_keys
            .iter()
            .map(|k| {
                self.voxel_groups[index]
                    .position_to_voxel
                    .remove(k)
                    .unwrap()
            })
            .collect();

        for (_, voxel) in old_keys.into_iter().zip(voxels) {
            self.voxel_groups[index].position_to_voxel.insert(
                VoxelScenePosition::from_voxel_position(voxel.get_position()),
                voxel,
            );
        }
        self.voxels_changed = true;
        self.saved = false;
    }
    pub fn mirror_flip_around_axis(&mut self, axis_line_flip: FlipAxis) {
        let global_center = self.global_center_of_selected_groups();
        for i in self.current_voxel_groups_selected.clone() {
            self.mirror_flip_voxel_group_around_axis(i, axis_line_flip, global_center);
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::VoxelMirrorFlip {
                    group_id: self.voxel_groups[i].id,
                    flip_axis: axis_line_flip,
                    center: global_center,
                });
        }
    }
    pub fn mirror_flip_voxel_group_around_axis(
        &mut self,
        voxel_group: usize,
        axis_line_flip: FlipAxis,
        center: Vector3<f32>,
    ) {
        let mut voxels_to_move: Vec<VoxelInstance> =
            std::mem::take(&mut self.voxel_groups[voxel_group].position_to_voxel)
                .into_values()
                .collect();
        for _ in 0..voxels_to_move.len() {
            let mut voxel_extracted = voxels_to_move.remove(0);
            let old_pos = voxel_extracted.get_position();
            voxel_extracted.set_position(match axis_line_flip {
                FlipAxis::X => vec3(-old_pos.x + center.x, old_pos.y, old_pos.z),
                FlipAxis::Y => vec3(old_pos.x, -old_pos.y + center.y, old_pos.z),
                FlipAxis::Z => vec3(old_pos.x, old_pos.y, -old_pos.z + center.z),
            });
            self.voxel_groups[voxel_group].position_to_voxel.insert(
                VoxelScenePosition::from_voxel_position(voxel_extracted.get_position()),
                voxel_extracted,
            );
        }
    }
    pub fn move_by_vector(&mut self, move_vector: Vector3<f32>) {
        for i in self.current_voxel_groups_selected.clone() {
            self.move_voxel_group_by_vector(move_vector, i);
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::VoxelMove {
                    group_id: self.voxel_groups[i].id,
                    move_vector,
                });
        }
        self.find_center();
        self.voxels_changed = true;
        self.saved = false;
    }
    pub fn move_voxel_group_by_vector(&mut self, move_vector: Vector3<f32>, index: usize) {
        let move_scene_vector = VoxelScenePosition::from_voxel_position(move_vector);
        let mut old_keys: Vec<VoxelScenePosition> = Vec::new();
        old_keys.extend(
            self.voxel_groups[index]
                .position_to_voxel
                .iter()
                .filter_map(|(k, v)| (!v.is_grid()).then_some(*k)),
        );
        let mut changes: Vec<(VoxelScenePosition, Vector3<f32>)> = Vec::new();
        for voxel in self.voxel_groups[index].position_to_voxel.values_mut() {
            if !voxel.is_grid() {
                voxel.move_position_by_vector(move_vector);
            }
            changes.push((
                VoxelScenePosition::from_voxel_position(voxel.get_position()),
                move_vector,
            ));
        }
        let voxels: Vec<VoxelInstance> = old_keys
            .iter()
            .map(|k| {
                self.voxel_groups[index]
                    .position_to_voxel
                    .remove(k)
                    .unwrap()
            })
            .collect();

        for (old, voxel) in old_keys.into_iter().zip(voxels) {
            self.voxel_groups[index].position_to_voxel.insert(
                VoxelScenePosition {
                    x: old.x + move_scene_vector.x,
                    y: old.y + move_scene_vector.y,
                    z: old.z + move_scene_vector.z,
                },
                voxel,
            );
        }
    }
    pub fn voxel_group_ui_presence_toggle(
        &mut self,
        selection: usize,
        mod_key_status: ModifierKeysStatus,
    ) {
        for voxel in self.voxel_groups[selection].position_to_voxel.values_mut() {
            voxel.voxel_group_highlight();
        }
        if mod_key_status.control_modifier {
            self.control_select_toggle_voxel_group_presence(selection);
        } else if mod_key_status.shift_modifier {
            self.shift_select_toggle_voxel_group_presence(selection);
        } else {
            self.set_current_voxel_group(vec![selection]);
        }
    }
    pub fn set_current_voxel_group(&mut self, working_selection: Vec<usize>) {
        self.current_voxel_groups_selected = working_selection;
    }
    fn control_select_toggle_voxel_group_presence(&mut self, additional_selection: usize) {
        if !self
            .current_voxel_groups_selected
            .contains(&additional_selection)
        {
            self.current_voxel_groups_selected
                .push(additional_selection);
        } else if self.current_voxel_groups_selected.len() > 1 {
            self.current_voxel_groups_selected
                .retain(|element| *element != additional_selection);
        }
    }
    fn shift_select_toggle_voxel_group_presence(&mut self, additional_selection: usize) {
        if !self
            .current_voxel_groups_selected
            .contains(&additional_selection)
        {
            if let Some(shift_group) = self.shift_selected_voxel_group {
                self.current_voxel_groups_selected.extend(
                    shift_group.min(additional_selection)..=additional_selection.max(shift_group),
                );
                self.shift_selected_voxel_group = None;
            } else if self.current_voxel_groups_selected.len() <= 1 {
                self.current_voxel_groups_selected.extend(
                    self.current_voxel_groups_selected[0].min(additional_selection)
                        ..=additional_selection.max(self.current_voxel_groups_selected[0]),
                );
            } else {
                self.current_voxel_groups_selected
                    .push(additional_selection);
                self.shift_selected_voxel_group = Some(additional_selection);
            }
        } else if self.current_voxel_groups_selected.len() > 1 {
            self.current_voxel_groups_selected
                .retain(|element| *element != additional_selection);
        }
    }
    pub fn get_current_voxel_groups(&self) -> &Vec<usize> {
        &self.current_voxel_groups_selected
    }
    pub fn get_voxel_group_edit_flags_and_indexes(&self) -> Vec<(usize, bool)> {
        self.voxel_groups
            .iter()
            .enumerate()
            .filter(|(index, _)| *index > 0)
            .map(|(index, set)| (index, set.editing_name))
            .collect::<Vec<(usize, bool)>>()
    }
    pub fn get_voxel_group_name_ref(&self, voxel_group: usize) -> Option<&String> {
        if voxel_group > 0 && voxel_group < self.voxel_groups.len() {
            return Some(&self.voxel_groups[voxel_group].name);
        }
        None
    }
    pub fn is_voxel_group_visible(&self, group: usize) -> bool {
        if group > 0 && !self.voxel_groups.is_empty() && self.voxel_groups.len() > group {
            return self.voxel_groups[group].visible;
        }
        return false;
    }
    pub fn set_voxel_group_visibility(&mut self, group: usize, visible: bool) {
        if !self.current_voxel_groups_selected.contains(&group) {
            if group > 0 && !self.voxel_groups.is_empty() && self.voxel_groups.len() > group {
                self.voxel_groups[group].visible = visible;
            }
        } else {
            for group in self.current_voxel_groups_selected.iter() {
                if *group > 0 && !self.voxel_groups.is_empty() && self.voxel_groups.len() > *group {
                    self.voxel_groups[*group].visible = visible;
                }
            }
        }
        self.voxels_changed = true;
        self.saved = false;
    }
    pub fn add_voxel_group(&mut self) {
        let unique_name = self.turn_name_unique(
            format!("Voxel Group:{}", self.voxel_group_name_counter),
            None,
        );
        self.current_change
            .get_or_insert_with(Change::new)
            .add_step(crate::change::change::Step::AddGroup {
                group_id: self.voxel_group_id_counter,
                name: String::from(&unique_name),
                visible: true,
                center: vec3(0.0, 0.0, 0.0),
            });
        self.voxel_groups
            .push(VoxelGroup::new(unique_name, self.voxel_group_id_counter));
        self.voxel_group_id_counter += 1;
        self.voxel_group_name_counter += 1;
    }
    pub fn remove_voxel_groups(&mut self) {
        let selected_ids = self
            .voxel_groups
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.current_voxel_groups_selected.contains(index))
            .map(|(_, voxel)| voxel.id)
            .collect::<Vec<VoxelGroupId>>();

        let removed_groups: Vec<(usize, VoxelGroup)> = self
            .voxel_groups
            .iter()
            .enumerate()
            .filter(|(index, _)| self.current_voxel_groups_selected.contains(index))
            .map(|(index, voxel)| {
                let kept_before = self.voxel_groups[..index]
                    .iter()
                    .filter(|kept| selected_ids.contains(&kept.id))
                    .count();
                (kept_before, voxel.clone())
            })
            .collect();
        self.voxel_groups
            .extract_if(.., |element| !selected_ids.contains(&element.id))
            .count();
        for (index, group) in removed_groups {
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::RemoveGroup {
                    group_id: group.id,
                    index,
                    name: group.name,
                    visible: group.visible,
                    center: group.center,
                    voxels: group
                        .position_to_voxel
                        .values()
                        .map(|val| val.to_snapshot())
                        .collect::<Vec<VoxelSnapshot>>(),
                });
        }
        self.current_voxel_groups_selected = vec![1];
        if self.voxel_groups.len() <= 1 {
            self.add_voxel_group();
        }
    }
    pub fn shift_voxel_groups_down(&mut self) {
        let largest_index = *(self
            .current_voxel_groups_selected
            .iter()
            .max()
            .unwrap_or(&0));
        let insertion_name = self.voxel_groups
            [(largest_index + 1).min(self.voxel_groups.len() - 1)]
        .name
        .clone();
        let selected_ids: Vec<VoxelGroupId> = self
            .voxel_groups
            .iter()
            .enumerate()
            .filter(|(index, _)| self.current_voxel_groups_selected.contains(index))
            .map(|(_, group)| group.id)
            .collect();
        let to_shift: Vec<VoxelGroup> = self
            .voxel_groups
            .extract_if(0..self.voxel_groups.len(), |element| {
                selected_ids.contains(&element.id)
            })
            .collect();
        let insert_index = self
            .voxel_groups
            .iter()
            .position(|group| group.name == insertion_name)
            .map_or(self.voxel_groups.len(), |index| index + 1);
        self.voxel_groups
            .splice(insert_index..insert_index, to_shift);
        self.current_voxel_groups_selected = self
            .voxel_groups
            .iter()
            .enumerate()
            .filter(|(_, group)| selected_ids.contains(&group.id))
            .map(|(index, _)| index.clone())
            .collect::<Vec<usize>>();
        self.current_change
            .get_or_insert_with(Change::new)
            .add_step(crate::change::change::Step::VoxelGroupDownShift {
                indices: self.current_voxel_groups_selected.clone(),
            });
    }
    pub fn shift_voxel_groups_up(&mut self) {
        let smallest_index = *(self
            .current_voxel_groups_selected
            .iter()
            .min()
            .unwrap_or(&0));
        let insertion_name = self.voxel_groups[(smallest_index - 1).max(1)].name.clone();
        let selected_ids: Vec<VoxelGroupId> = self
            .voxel_groups
            .iter()
            .enumerate()
            .filter(|(index, _)| self.current_voxel_groups_selected.contains(index))
            .map(|(_, group)| group.id)
            .collect();
        let to_shift: Vec<VoxelGroup> = self
            .voxel_groups
            .extract_if(0..self.voxel_groups.len(), |element| {
                selected_ids.contains(&element.id)
            })
            .collect();
        let insert_index = self
            .voxel_groups
            .iter()
            .position(|group| group.name == insertion_name)
            .map_or(1, |index| index);
        self.voxel_groups
            .splice(insert_index..insert_index, to_shift);
        self.current_voxel_groups_selected = self
            .voxel_groups
            .iter()
            .enumerate()
            .filter(|(_, group)| selected_ids.contains(&group.id))
            .map(|(index, _)| index.clone())
            .collect::<Vec<usize>>();
        self.current_change
            .get_or_insert_with(Change::new)
            .add_step(crate::change::change::Step::VoxelGroupUpShift {
                indices: self.current_voxel_groups_selected.clone(),
            });
    }
    pub fn negative_merge_voxel_group(&mut self) {
        if self.voxel_groups.len() > 1 {
            if self.current_voxel_groups_selected.len() == 1 {
                let shift_index = self.current_voxel_groups_selected[0] + 1;
                if shift_index > 0 && shift_index < self.voxel_groups.len() {
                    let to_merge = self.voxel_groups.remove(shift_index);
                    self.current_change
                        .get_or_insert_with(Change::new)
                        .add_step(crate::change::change::Step::RemoveGroup {
                            group_id: to_merge.id,
                            index: shift_index,
                            name: String::from(&to_merge.name),
                            visible: to_merge.visible,
                            center: to_merge.center,
                            voxels: to_merge
                                .position_to_voxel
                                .values()
                                .map(|voxel| voxel.to_snapshot())
                                .collect::<Vec<VoxelSnapshot>>(),
                        });
                    self.current_change
                        .get_or_insert_with(Change::new)
                        .add_step(crate::change::change::Step::VoxelChange {
                            group_id: self.voxel_groups[self.current_voxel_groups_selected[0]].id,
                            changes: to_merge
                                .position_to_voxel
                                .values()
                                .filter_map(|voxel| {
                                    self.voxel_groups[self.current_voxel_groups_selected[0]]
                                        .position_to_voxel
                                        .get(&VoxelScenePosition::from_voxel_position(
                                            voxel.get_position(),
                                        ))
                                        .map(|removed_voxel| {
                                            (Some(removed_voxel.to_snapshot()), None)
                                        })
                                })
                                .collect::<Vec<(Option<VoxelSnapshot>, Option<VoxelSnapshot>)>>(),
                        });
                    self.voxel_groups[self.current_voxel_groups_selected[0]]
                        .negative_merge_with(to_merge);
                }
                if let Some(shift_pos) = self
                    .current_voxel_groups_selected
                    .iter()
                    .position(|element| *element == shift_index)
                {
                    self.current_voxel_groups_selected.remove(shift_pos);
                }
            }
            self.voxels_changed = true;
            self.saved = false;
        }
    }
    pub fn merge_voxel_group(&mut self) {
        if self.voxel_groups.len() > 1 {
            if self.current_voxel_groups_selected.len() == 1 {
                let shift_index = self.current_voxel_groups_selected[0] + 1;
                if shift_index > 0 && shift_index < self.voxel_groups.len() {
                    let to_merge = self.voxel_groups.remove(shift_index);
                    self.current_change
                        .get_or_insert_with(Change::new)
                        .add_step(crate::change::change::Step::RemoveGroup {
                            group_id: to_merge.id,
                            index: shift_index,
                            name: String::from(&to_merge.name),
                            visible: to_merge.visible,
                            center: to_merge.center,
                            voxels: to_merge
                                .position_to_voxel
                                .values()
                                .map(|voxel| voxel.to_snapshot())
                                .collect::<Vec<VoxelSnapshot>>(),
                        });
                    self.current_change
                        .get_or_insert_with(Change::new)
                        .add_step(crate::change::change::Step::VoxelChange {
                            group_id: self.voxel_groups[self.current_voxel_groups_selected[0]].id,
                            changes: to_merge
                                .position_to_voxel
                                .values()
                                .map(|voxel| (None, Some(voxel.to_snapshot())))
                                .collect::<Vec<(Option<VoxelSnapshot>, Option<VoxelSnapshot>)>>(),
                        });
                    self.voxel_groups[self.current_voxel_groups_selected[0]].merge_with(to_merge);
                }
                if let Some(shift_pos) = self
                    .current_voxel_groups_selected
                    .iter()
                    .position(|element| *element == shift_index)
                {
                    self.current_voxel_groups_selected.remove(shift_pos);
                }
            }
            self.voxels_changed = true;
            self.saved = false;
        }
    }
    pub fn duplicate_voxel_groups(&mut self) {
        let mut duplicates = Vec::new();
        for i in self.current_voxel_groups_selected.clone() {
            let unique_name = self.turn_name_unique(String::from(&self.voxel_groups[i].name), None);
            let duplicate = VoxelGroup::as_a_copy_of(
                &self.voxel_groups[i],
                unique_name,
                self.voxel_group_id_counter,
            );
            self.voxel_group_id_counter += 1;
            duplicates.push(duplicate);
        }
        let mut insertion_index = *self
            .current_voxel_groups_selected
            .iter()
            .max()
            .unwrap_or(&0)
            + 1;
        for group in duplicates.drain(0..duplicates.len()) {
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::AddGroup {
                    group_id: group.id,
                    name: String::from(&group.name),
                    visible: group.visible,
                    center: group.center.clone(),
                });
            self.current_change
                .get_or_insert_with(Change::new)
                .add_step(crate::change::change::Step::VoxelChange {
                    group_id: group.id,
                    changes: group
                        .position_to_voxel
                        .values()
                        .map(|voxel| (None, Some(voxel.to_snapshot())))
                        .collect::<Vec<(Option<VoxelSnapshot>, Option<VoxelSnapshot>)>>(),
                });
            self.voxel_groups.insert(insertion_index, group);
            insertion_index += 1;
        }
    }
    pub fn get_current_voxel_group_names(&self) -> Vec<&str> {
        self.current_voxel_groups_selected
            .iter()
            .map(|index| self.voxel_groups[*index].name.as_str())
            .collect::<Vec<&str>>()
    }
    pub fn get_voxel_group_name_ref_mut(&mut self, voxel_group: usize) -> Option<&mut String> {
        if voxel_group > 0 && voxel_group < self.voxel_groups.len() {
            return Some(&mut self.voxel_groups[voxel_group].name);
        }
        None
    }
    pub fn make_voxel_group_name_editable(&mut self, voxel_group: usize) {
        if voxel_group > 0 && voxel_group < self.voxel_groups.len() {
            self.reset_input_state();
            self.voxel_groups[voxel_group].editing_name = true;
        }
    }
    pub fn stop_voxel_group_edit(&mut self, voxel_group: usize) {
        if voxel_group > 0 && voxel_group < self.voxel_groups.len() {
            self.voxel_groups[voxel_group].editing_name = false;
            self.voxel_groups[voxel_group].name = self.turn_name_unique(
                String::from(&self.voxel_groups[voxel_group].name),
                Some(voxel_group),
            );
        }
    }
    fn turn_name_unique(&mut self, name: String, voxel_group: Option<usize>) -> String {
        let mut other_names = self
            .voxel_groups
            .iter()
            .enumerate()
            .collect::<Vec<(usize, &VoxelGroup)>>();
        if let Some(voxel_group) = voxel_group {
            other_names = other_names
                .into_iter()
                .filter(|(index, _)| *index != voxel_group)
                .collect::<Vec<(usize, &VoxelGroup)>>();
        }
        let mut name_counter = 1;
        let og_name = name;
        let mut name = format!("{}", og_name);
        while other_names.iter().any(|(_, group)| group.name == name) {
            name = format!("{} ({})", &og_name, name_counter);
            name_counter += 1;
        }
        name
    }
    pub fn reset_input_state(&mut self) {
        for group in self.voxel_groups.iter_mut() {
            group.editing_name = false;
        }
    }
    pub fn get_unique_full_visible_vertex_list(&mut self) -> Vec<VoxelSnapshot> {
        let mut to_ret = Vec::new();
        let mut positions_included = BTreeSet::new();
        for group in self
            .voxel_groups
            .iter()
            .rev()
            .filter(|group| group.id != 0 && group.visible)
        {
            for voxel in group.position_to_voxel.values() {
                let scene_pos = VoxelScenePosition::from_voxel_position(voxel.get_position());
                if !positions_included.contains(&scene_pos) {
                    to_ret.push(voxel.to_snapshot());
                    positions_included.insert(scene_pos);
                }
            }
        }
        to_ret
    }
    pub fn color_of_top_current_selection_voxel_at_pos(
        &self,
        position: VoxelScenePosition,
    ) -> Option<VoxelColor> {
        let mut sorted_index_vector = self.current_voxel_groups_selected.clone();
        sorted_index_vector.sort();
        for i in sorted_index_vector.iter() {
            if let Some(voxel) = self.voxel_groups[*i].position_to_voxel.get(&position) {
                return Some(voxel.get_color());
            }
        }
        None
    }
    pub fn has_voxel_at(&self, position: VoxelScenePosition) -> bool {
        self.voxel_groups
            .iter()
            .any(|g| g.id != 0 && g.visible && g.position_to_voxel.contains_key(&position))
    }
}
#[derive(Eq, PartialEq, PartialOrd, Ord, Hash, Clone, Copy)]
pub struct VoxelScenePosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl Add for VoxelScenePosition {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        VoxelScenePosition {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}
impl Sub for VoxelScenePosition {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        VoxelScenePosition {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}
impl VoxelScenePosition {
    pub fn from_voxel_position(position: Vector3<f32>) -> Self {
        Self {
            x: position.x.round() as i32,
            y: position.y.round() as i32,
            z: position.z.round() as i32,
        }
    }
}
#[derive(PartialEq, Eq)]
pub enum VoxelSceneDirection {
    UpLeftSteer,
    DownRightSteer,
    Left,
    Right,
    Forwards,
    Backwards,
    None,
}
impl VoxelSceneDirection {
    pub fn move_vector(&self, camera: &Camera) -> Vector3<f32> {
        match self {
            VoxelSceneDirection::UpLeftSteer => Vector3::new(0.0, 1.0, 0.0),
            VoxelSceneDirection::DownRightSteer => Vector3::new(0.0, -1.0, 0.0),
            VoxelSceneDirection::Left => snap_vector_to_flat_direction(camera.right()) * -1.0,
            VoxelSceneDirection::Right => snap_vector_to_flat_direction(camera.right()),
            VoxelSceneDirection::Forwards => snap_vector_to_flat_direction(camera.forward()),
            VoxelSceneDirection::Backwards => {
                snap_vector_to_flat_direction(camera.forward()) * -1.0
            }
            _ => vec3(0.0, 0.0, 0.0),
        }
    }
    pub fn rotate_parameters(&self, camera: &Camera) -> (Vector3<f32>, cgmath::Deg<f32>) {
        match self {
            VoxelSceneDirection::DownRightSteer => (
                snap_vector_to_flat_direction(camera.forward()),
                cgmath::Deg(90.0),
            ),
            VoxelSceneDirection::UpLeftSteer => (
                snap_vector_to_flat_direction(camera.forward()),
                cgmath::Deg(-90.0),
            ),
            VoxelSceneDirection::Right => (Vector3::new(0.0, 1.0, 0.0), cgmath::Deg(90.0)),
            VoxelSceneDirection::Left => (Vector3::new(0.0, 1.0, 0.0), cgmath::Deg(-90.0)),
            VoxelSceneDirection::Backwards => (
                snap_vector_to_flat_direction(camera.right()),
                cgmath::Deg(90.0),
            ),
            VoxelSceneDirection::Forwards => (
                snap_vector_to_flat_direction(camera.right()),
                cgmath::Deg(-90.0),
            ),
            _ => (Vector3::new(0.0, 1.0, 0.0), Deg(0.0)),
        }
    }
}
