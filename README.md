# Ressapanda

![Ressapanda Screenshot](Readme_Screenshot.png)

A 3D voxel editor built in Rust with wgpu and egui. This is a tool I built for my own game-development needs.

Main philosophies:

1. Everything should be able to be done with a mouse only (except anything that needs numbers to be entered).
2. All shortcuts are made to be pressed and easily accessible with one hand so the other does not leave the mouse. I value good ergonomics and speed.
3. The selection modes and tools are separate (Vim-like idea: select, then edit). Full flexibility. Using the color picker on multiple voxels yields the average color (useful for shading, gradients).
4. Voxel Groups are a layer-like system so animation or reusable model chunks are made trivial. 2 voxels can be in the same position if they are in different voxel groups. The voxel that is in the group that is lower in the hierarchy (closer to the bottom of the group list) is the one displayed on top. Voxel Group visibility can be toggled; invisible groups are omitted on export. Voxel Groups can be moved, rotated and recentered separately.

This tool will continue to be developed as it is a tool I will use for the long foreseeable future. GPL3 license and I accept contributions that support the core philosophies listed above.

Quick Roadmap (no one wants to read a long one):

1. More export types (I obviously accept suggestions)
2. More properties for the brush (metal, roughness, maybe emission)
3. More tools/select modes if I find it necessary after field testing Ressapanda in my games
4. More actions to make game dev easier: voxel terrain generation with noise and similar helpers

And much more when we get there!

## Camera Controls

| Input | Action |
| --- | --- |
| Middle mouse drag | Orbit around the scene. |
| Right mouse drag | Pan the view. |
| Mouse wheel | Zoom in and out. |
| Space + pointer movement | Orbit around the scene (useful for trackpads). |
| 1 | View along the X+ axis. |
| 2 | View along the Z+ axis. |
| 3 | View along the X- axis. |
| 4 | View along the Z- axis. |
| 5 | View straight down from above. |

## Selection Modes

The selection mode decides how a click is turned into voxels to operate on.

| Icon | Name | Description | Shortcut |
| --- | --- | --- | --- |
| <img src="Assets/Icons/single_select.png" width="32" /> | Single Select | Applies the tool to one voxel. Hold Shift and drag to apply continuously. | Q |
| <img src="Assets/Icons/area_select.png" width="32" /> | Area Select | Drag to fill an axis-aligned box between the two clicked points. Hold Shift to constrain the box to a square/cube. | W |
| <img src="Assets/Icons/extrusion_select.png" width="32" /> | Extrusion Select | Hover a non-grid voxel to preview its connected face. Drag away from that face to preview the extrusion depth, then release to apply the current tool to the face and extruded layers. Skewed Mode includes diagonal face neighbors. | E |
| <img src="Assets/Icons/laser_select.png" width="32" /> | Laser Select | Applies the tool to every voxel the cursor ray passes through (except Add). | R |
| <img src="Assets/Icons/line_select.png" width="32" /> | Line Select | Applies the tool to every voxel that forms a straight line from one voxel to another. | T |
| <img src="Assets/Icons/magic_wand.png" width="32" /> | Magic Wand | Applies the tool to adjacent voxels that share the clicked voxel's color (except Add). | Y |

## Tools

The tool decides what happens to each voxel the selection mode returns.

| Icon | Name | Description | Shortcut |
| --- | --- | --- | --- |
| <img src="Assets/Icons/add.png" width="32" /> | Add | Places a voxel in the brush color. | A |
| <img src="Assets/Icons/style.png" width="32" /> | Style | Recolors existing voxels with the brush color. | S |
| <img src="Assets/Icons/del.png" width="32" /> | Delete | Removes voxels. | D |
| <img src="Assets/Icons/cut.png" width="32" /> | Cut | Collects the selected voxels into a fragment. The "Current Fragment" window lists the counts per group; Add to Separate Group creates a new group from the fragment, while Cancel Selection discards it. | F |
| <img src="Assets/Icons/color_picker.png" width="32" /> | Color Picker | Reads the color under the cursor. Selecting more than one voxel averages the colors. | H |
| <img src="Assets/Icons/grass.png" width="32" /> | Grass | Paints a grass zone over the selected voxels. The "Current Grass Zone Selection" window lets you set the minimum and maximum grass height and the chance (as a percentage) that each selected position grows grass. Press Finalize to generate the grass, or Cancel Selection to discard the zone. Only positions with no voxel directly above them in a visible group receive grass, and the new voxels use the current brush color. | G |

Undo and Redo operate like a stack. Undoing a change and then making another change deletes any actions previously undone (might change in the future?).

## Actions

| Icon | Name | Description | Shortcut |
| --- | --- | --- | --- |
| <img src="Assets/Icons/resize_voxel_grid.png" width="32" /> | Resize Voxel Grid | Changes the width and length of the voxel grid. | Z |
| <img src="Assets/Icons/skewed_mode_on.png" width="32" /> <img src="Assets/Icons/skewed_mode_off.png" width="32" /> | Skewed Mode | Allows voxels to be placed on other voxels' vertices and edge midpoints. Hold Control to enable it temporarily, or use the toolbar button to toggle it. | Hold Ctrl |
| <img src="Assets/Icons/undo.png" width="32" /> | Undo | Reverts the last change. | Ctrl + Z |
| <img src="Assets/Icons/redo.png" width="32" /> | Redo | Reapplies the last undone change. | Ctrl + Y or Ctrl + Shift + Z |
| | Brush Color | Opens the brush color popup with RGB and alpha sliders, a hex input, and a queue of up to ten recently used colors. | C |

## Model Actions

| Name | Description | Shortcut |
| --- | --- | --- |
|Move | Moves selected voxel groups Up/Down/Left/Right/Forwards/Backwards relative to the camera position | ALT+Q/E/A/D/W/S |
|Rotate | Rotates selected voxel groups Up/Down/Left/Right/Forwards/Backwards relative to the camera position. When multiple voxel groups are selected, they are rotated around a common center. | SHIFT+Q/E/A/D/W/S |
|Mirror/Flip | Mirrors/Flips selected voxel groups across X/Y/Z axes relative to the camera position. When multiple voxel groups are selected, they are flipped around a common center. | SHIFT+X/Y/Z |
|Recenter | Recenters selected voxel groups. When multiple voxel groups are selected, they are acted upon with a common center. | ALT+C |

## Voxel Groups

A Voxel Group is a layer-like semantic term in Ressapanda. They can be ordered, moved, duplicated, and voxels can move from one group to another. If there are two voxels in the same position in two different groups, the voxel in the group that is lower in the hierarchy (closer to the bottom of the group list) is displayed on top. Groups that are not visible are not exported.

Click a group in the list to select it. Ctrl+click adds or removes a group from the selection, and Shift+click selects a continuous range starting from the last group you clicked. Model actions and duplication apply to every selected group; merges require exactly one selected group. Double-click a group's name to rename it. Selecting a group briefly highlights its voxels to make them easier to spot.

### Voxel Group Actions

| Icon | Name | Description | Shortcut |
| --- | --- | --- | --- |
| <img src="Assets/Icons/add_voxel_group.png" width="32" /> | Add Voxel Group | Adds a new voxel group to the scene. | Shift + 1 |
| <img src="Assets/Icons/delete_voxel_group.png" width="32" /> | Delete Voxel Group | Removes the selected voxel group after a confirmation. | Shift + 2 |
| <img src="Assets/Icons/merge_voxel_group.png" width="32" /> | Merge Voxel Group | Merges the group below the selected group into it. Voxels from the lower group are added to the selected group, overwriting any voxel at the same position, and the lower group is deleted. | Shift + 3 |
| <img src="Assets/Icons/negative_merge_voxel_group.png" width="32" /> | Negative Merge | Removes from the selected group every voxel whose position is occupied in the group below it, then deletes the lower group. Unlike Merge, no voxels are copied: only overlapping positions in the selected group are removed, and non-overlapping voxels in the lower group are discarded with it. Requires exactly one selected group with a group below it. | Shift + 4 |
| <img src="Assets/Icons/duplicate_voxel_group.png" width="32" /> | Duplicate Voxel Group | Copies the selected voxel group. | Shift + 5 |
| <img src="Assets/Icons/move_voxel_group_up.png" width="32" /> | Move Voxel Group Up | Moves the selected voxel group up one place in the hierarchy. | Shift + 6 |
| <img src="Assets/Icons/move_voxel_group_down.png" width="32" /> | Move Voxel Group Down | Moves the selected voxel group down one place in the hierarchy. | Shift + 7 |
| <img src="Assets/Icons/voxel_group_visible.png" width="32" /> <img src="Assets/Icons/voxel_group_invisible.png" width="32" /> | Show / Hide Voxel Group | Toggles the visibility of a voxel group without deleting it. | None |

## Export Formats

Exports are found under File, Export.

| Format | Extension | Contents |
| --- | --- | --- |
| Wavefront OBJ | .obj | Geometry only. Vertices, face normals and triangles, with hidden interior faces culled. |
| Wavefront OBJ with materials | .obj and .mtl | Geometry plus a material library. Writes an .mtl file next to the .obj with one material per voxel color. |
| STL | .stl | Binary STL format for 3D printing. Exports triangulated geometry of the visible voxels. |

## AI/LLM Use

I think it's important to be transparent here. I am a CS student and my aim with this project was not only to produce a quality product but to also learn as much as possible about graphics programming and winit application structure. AI code generation is simply not comparable with that goal.

I have used AI tools extensively in read-only mode to explain key concepts to me, provide applicable examples, and to help me follow the wgpu beginner courses I found online. The only times AI touched my codebase is as an advanced search/replace/small refactor tool (e.g. add tooltip descriptions to the tools in the form: "X", format the README I made, and fix the spelling/formatting).

All architectural and algorithmic decisions were made by me, and I fully wrote out the entirety of the code for this project. Any visual assets you see in Ressapanda are hand-made in LibreSprite by me and will continue to be handmade forever.

Build scripts and docker files are somewhat LLM-generated, this is where I draw the line.
