# Scene3D: 3D Scene Viewport

## Overview

Scene3D is a real-time **3D rendering viewport** embedded in the UI tree, driven by [wgpu](https://docs.rs/wgpu). It supports
GGX/Torrance-Sparrow PBR lighting (metallic / roughness workflow), **multiple lights** (directional + point, up to 4 per viewport),
**three texture channels** (albedo + normal + metallic-roughness, sharing UV tiling/offset and tangent-space TBN sampling),
emissive, an unlit mode, glTF models, auto-rotation animation, CPU ray **picking + entity-level `@click`**, and
an **orbit interactive camera** (drag to revolve inside the viewport, wheel to zoom). Like other components it implements the `Widget` trait,
declared in `.ui` files with the `Scene3D` tag and sized by layout containers; inside a `ScrollView`, the composited image
is correctly clipped by the container's viewport as content scrolls.

The key difference from 2D components is the render path:

- The **2D UI layer** is still rasterized offscreen by tiny-skia on CPU into the window pixmap;
- The **Scene3D viewport** is rendered separately to a GPU offscreen FBO (color + depth) during `present`,
  then a composite quad overlays that rectangular region back onto the swapchain, up to the screen together with the 2D layer.

Hence Scene3D truly renders 3D only on **desktop with the `3d` feature enabled**.

## Prerequisite: The `3d` Feature Must Be Enabled

The Scene3D component and its 3D rendering are entirely gated by `huiyu-gui-core`'s `3d` feature
(which auto-enables `gpu`, i.e. `3d = ["gpu", "dep:glam", "dep:gltf"]`).

```bash
# With 3d: shows a real rotating PBR scene
cargo run -p huiyu-gui-example --features 3d

# Without 3d (default, including gpu-only): the Scene3D tag is skipped as an unknown control; no component, no area shown
cargo run -p huiyu-gui-example
```

::: warning Platform Limits
`3d` works only for desktop targets (Windows / macOS / Linux) — iOS / Android / Web have no corresponding wgpu swapchain
presentation surface. When device creation fails (no GPU / driver trouble / remote desktop), `WgpuSurface` falls back entirely to softbuffer
presentation, which likewise has no 3D context.
:::

## Declaring in UI

Single entity (top-level attributes drive the sole entity directly; fully compatible with the old syntax):

```qml
VLayout {
    Scene3D {
        id: s3d_cube
        mesh: "cube"
        width: 320px
        height: 240px
        color: #409EFF
        metallic: 0.9
        roughness: 0.25
        auto-rotate: true
        rotation-speed: 0.02
        camera-distance: 4.0
    }
}
```

Multiple entities + multiple lights (`<Entity3D>` / `<Light>` child tags):

```qml
Scene3D {
    width: 480px
    height: 260px
    camera-distance: 7.0
    background: #10182a
    Entity3D { mesh: "cube"   position: "-2.6,0,0" color: #409EFF metallic: 0.8 roughness: 0.25 }
    Entity3D { mesh: "torus"  position: "0,0,0"    color: #E6A23C rotation-offset: 60 }
    Entity3D { mesh: "sphere" position: "2.6,0,0"  color: #F56C6C emissive: "#2a0505" }
    Light { type: "directional" direction: "-0.4,-1.0,-0.5" intensity: 1.0 }
    Light { type: "point" position: "0,2.5,2.5" color: "#FF8833" intensity: 2.0 range: 9.0 }
}
```

> When `<Entity3D>` child tags exist, the implicit default entity is automatically removed unless customized by top-level attributes; top-level entity-level attributes
> (`mesh`/`color`/`texture` etc.) apply to the sole implicit entity when there are no child tags, and broadcast to all entities when there are (uniform re-skinning).

## Scene3D Top-Level Attributes

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| mesh | Mesh type | string | see "Mesh Types" table | `cube` |
| model | glTF model path (sets mesh to `gltf` automatically) | string | `assets/xx.glb` | — |
| texture | albedo texture path | string | `assets/image/x.png` | — |
| normal-texture | Normal texture path (tangent space, RGB→[-1,1]; a neutral texture binds when unset, geometric normals unchanged) | string | `assets/image/n.png` | — |
| mr-texture | metallic-roughness texture path (glTF packing: g=roughness, b=metallic; metallic/roughness scalars used when unset) | string | `assets/image/mr.png` | — |
| color | Base color (albedo, multiplied with the texture) | string | colors (`#RRGGBB`/`#RRGGBBAA`) | `#408CFF` |
| metallic | Metallic factor | number | 0.0 ~ 1.0 | 0.3 |
| roughness | Roughness | number | 0.0 (mirror) ~ 1.0 (fully diffuse) | 0.7 |
| emissive | Emissive color (unaffected by lighting) | string | colors | none |
| unlit | Unlit mode (outputs base color × texture directly) | bool | `true` / `false` | `false` |
| uv-tiling | Texture UV tiling (sampler uses Repeat addressing) | string | `"x,y"` | `"1,1"` |
| uv-offset | Texture UV offset | string | `"x,y"` | `"0,0"` |
| camera-fov | Camera field of view | number (degrees) | — | 45.0 |
| camera-distance | Camera distance (written into camera-position's z) | number | — | 4.0 |
| camera-position | Camera position | string | `"x,y,z"` | `"0,1,4"` |
| camera-target | Camera look-at point (also the orbit center when orbit is on) | string | `"x,y,z"` | `"0,0,0"` |
| camera-near / camera-far | Near / far clip planes | number | — | 0.1 / 100.0 |
| orbit | Orbit interactive camera: drag to rotate, wheel to zoom in the viewport (see below) | bool | `true` / `false` | `false` |
| auto-rotate | Auto-rotation (scene master switch) | bool | `true` / `false` | `true` |
| rotation-speed | Auto-rotation speed (radians/frame) | number | — | 0.02 |
| rotation-axis | Spin axis (no normalization needed) | string | `"x,y,z"` | `"0,1,0"` |
| background | Viewport background (drives both the 2D placeholder color and the offscreen clear color; composited transparently over the 2D layer when the AA channel <255) | string | `#RRGGBB` / `#RRGGBBAA` | `#1A1A26` |
| light-direction | (single-light shorthand) Directional light direction | string | `"x,y,z"` | `"-0.5,-1.0,-0.3"` |
| light-intensity | (single-light shorthand) Directional light intensity | number | — | 1.0 |
| ambient-intensity | Ambient light intensity (equal RGB) | number | — | 0.3 |
| env-top / env-horizon / env-ground | Gradient sky three-stop colors: zenith / horizon / ground (converted sRGB→linear into IBL) | string | colors | `#6EA8DC` / `#C8CBD8` / `#4A423A` |
| env-intensity | Gradient sky IBL intensity (0=fully off, zero regression for existing pages; >0 lights metals / ambient reflections) | number | — | 0.0 |
| shadow | Directional light shadow mapping (1024² shadow map + 3×3 PCF; only the first directional light casts; false=skips the shadow pass with zero cost) | bool | `true` / `false` | `false` |
| msaa | Optional multisample anti-aliasing: `1`=off, `4`=4x MSAA (offscreen 4x color/depth + resolve to a single-sample texture before compositing; auto-degrades to 1x when device/format lacks 4x; `true`/`false` are aliases) | number / bool | `1` / `4` | `1` |
| z-order | 3D layering: `above` composites over 2D; `below` composites 3D under 2D and punches a transparent hole in the 2D layer within its own rect so 3D shows through (overlapping 2D controls still cover it normally) | string | `above` / `below` | `above` |
| visible | Whether visible | bool | `true` / `false` | `true` |

> Standard `width` / `height` / `id` are consumed by the layout system; values containing commas must be quoted.
> Colors parse as sRGB then convert to linear for PBR math; the output shader applies γ(1/2.2) restoration, matching the 2D layer's look.

## `<Entity3D>` Child Tag Attributes

| Attribute | Description | Default |
|------|------|--------|
| name / id | Entity name (becomes the `@click` event value on pick hit; falls back to the entity index string when empty) | empty |
| mesh / model | Mesh type / glTF model path | `cube` |
| texture | albedo texture path | — |
| normal-texture | Normal texture path (tangent space) | — |
| mr-texture | metallic-roughness texture path (g=roughness, b=metallic) | — |
| color / metallic / roughness / emissive / unlit | Material (same as top level) | same as top level |
| uv-tiling / uv-offset | Texture UV transform | `"1,1"` / `"0,0"` |
| position | Entity position (world coordinates) | `"0,0,0"` |
| scale | Uniform scale | 1.0 |
| rotation-offset | Initial Euler angle (degrees, around the scene's rotation-axis) | 0 |
| auto-rotate | Whether this entity participates in auto-rotation (top-level is the master switch) | `true` |

Entity transforms assemble as `T(position) × R(rotation-axis, rotation-offset°+spin angle) × S(scale)`.

## `<Light>` Child Tag Attributes

| Attribute | Description | Default |
|------|------|--------|
| type | `directional` (direction is the propagation direction) / `point` (position is the light location) | `directional` |
| direction | Directional light direction `"x,y,z"` | `"-0.5,-1.0,-0.3"` |
| position | Point light position `"x,y,z"` | — |
| color | Light color | `#FFFFFF` |
| intensity | Intensity | 1.0 |
| range | Point light falloff radius (smooth window falloff; 0 = no falloff) | 0 |

At most **4 lights** per viewport (`MAX_LIGHTS`); extras are truncated at render time.

## Mesh Types

| mesh | Geometry | Notes |
|------|------|------|
| `cube` | Cube | 24 vertices (independent normals per face) + 36 indices |
| `sphere` | UV sphere | 32×32 lat-long segments |
| `plane` | XZ plane | 4×4 size, normal +Y |
| `cylinder` | Cylinder | 32-segment sides + top/bottom caps |
| `cone` | Cone | 32-segment sides + bottom cap |
| `torus` | Torus | 32×16 segments, tube radius 0.5 |
| `capsule` | Capsule | Cylinder + two hemispherical ends, normals continuous everywhere |
| `gltf` | glTF model | Path given by the `model` attribute (below) |

Procedural meshes are generated by `render3d::primitives`, lazily registered into the `GpuContext` mesh cache on first render by type;
multiple instances of the same type share one GPU buffer.

## glTF Model Loading (`model` Attribute)

`model: "assets/model/xx.glb"` (`.gltf` requires embedded buffers) is parsed CPU-side via the `gltf` crate:
all primitives of **the first mesh** merge into a single mesh (positions/normals/UV0/indices), globally cached by path (load failures get a negative cache, no repeated retries); GPU buffers upload lazily by `GpuContext` on first render.

Current scope limits (staged on the Roadmap):

- No node hierarchy transforms or multi-mesh scenes (common exporters merge into a single mesh);
- No embedded glTF textures/materials (PBR params and textures come from Scene3D attributes);
- Skeletal animation (skinning data) parsed then discarded (Roadmap "E3: will not do").

## Lighting Model

The fragment shader implements a **simplified Cook-Torrance BRDF**:

- **Normal distribution** D: GGX / Torrance-Sparrow;
- **Geometric occlusion** G: Smith (Schlick-GGX approximation);
- **Fresnel** F: Schlick approximation, `f0 = mix(0.04, base, metallic)`, diffuse `diffuse = base × (1−metallic)`
  (both derived independently from the base color, per the glTF spec);
- **Multi-light loop**: directional lights share one direction; point lights attenuate by surface→light distance via a smooth window `clamp(1−d/r, 0, 1)²`;
- **Ambient** `ambient × diffuse × 0.1` and **emissive** are added before tone mapping;
- **Gradient sky IBL** (enabled when `env-intensity > 0`): an analytic three-color sky sampled by direction
  (zenith→horizon→ground interpolated by `sqrt|dir.y|`, no cubemap / extra pass);
  the diffuse term `sky(N) × diffuse × (1−F)`, the specular term `sky(roughened reflection dir) × F` (reflection direction blended toward the normal by
  `roughness²`, Karis's empirical approximation — high roughness widens and softens reflections);
  with `env-intensity = 0` (default) the shader skips this branch entirely, bit-identical to not having the feature;
- **Directional shadows** (enabled when `shadow: true`): each frame first runs a depth-only shadow pass rendering all entities into a
  1024² Depth32Float shadow map (light-space orthographic ±8 frustum; the up axis auto-switches to Z when the light direction is near-vertical to avoid degeneracy);
  the fragment shader does 3×3 PCF against the first directional light (`textureLoad` integer-texel explicit sampling, avoiding the GL backend's comparison-sampler
  and naga's depth+sampleLevel restrictions); normal offset 0.03 + depth bias 0.0025 fight self-shadowing/striping;
  outside the light's coverage, point lights, and other directional lights cast no shadows; with `shadow: false` (default) no shadow map is allocated and the shader
  skips the sampling branch entirely, bit-identical to not having the feature;
- **Unlit mode** (`unlit: true`): skips all lighting, outputs `base_color × texture` directly (γ correction only);
- Output after Reinhard tone mapping + γ(1/2.2) color restoration.

Roughness is clamped to a minimum of 0.043 to avoid divide-by-zero specular blowups.

> **Material selection tip**: with `metallic: 1.0` the diffuse and ambient terms vanish entirely (both multiply `(1−metallic)`),
> so without `env-intensity`, a high-metalness low-roughness surface shows only a needle-like GGX highlight, visually near-black —
> this is physically correct PBR behavior, not a rendering defect. Pure-metal lighting now comes from the **gradient sky IBL**:
> set `env-intensity: 1.0` (optionally with custom `env-top/env-horizon/env-ground`) and the specular environment term lights the metal surface
> (headless readback test `metallic_entity_lit_by_env_ibl` pins this); pages that do not want ambient reflection keep the default `env-intensity: 0`, and can brighten via `emissive`.

## Rust API Dynamic Manipulation

Scene3D's entities/lights/camera/background are all `pub` fields (`entities: Vec<EntityDesc>`, `lights: Vec<LightDesc>` etc.),
assignable directly after construction, appended via `add_entity` / `add_light`, or set as strings via `set_attr` / `apply_attr`
(the same entry as DSL parsing):

```rust
use huiyu_gui_core::component::widget::scene3d::{Scene3D, EntityDesc, LightDesc};

let mut s3d = Scene3D::new(0.0, 0.0, 320.0, 240.0);

// Scene-level and implicit-entity attributes (strings, equivalent to DSL forms)
s3d.apply_attr("color", "#E6A23C");
s3d.apply_attr("rotation-axis", "1,0.5,0");
s3d.apply_attr("background", "#10182a");

// Append an entity and a point light
let mut e = EntityDesc::default();
e.set_attr("mesh", "torus");
e.set_attr("position", "2.0,0,0");
s3d.add_entity(e);

let mut l = LightDesc::default();
l.set_attr("type", "point");
l.set_attr("position", "0,2.5,2.5");
l.set_attr("color", "#FF8833");
s3d.add_light(l);
```

Auto-rotation is driven by the animation tick: with `auto-rotate: true`, each frame `tick()` increments each entity's angle and marks the component dirty,
triggering `present` to re-render the 3D viewport. When off, the scene is static; attribute changes need the component re-marked dirty to repaint.

## Imperative API and Data Binding

### DSL Attribute Binding (Top Level)

Same `{{field}}` mechanism as 2D components: Scene3D **top-level attributes** can bind View fields directly; after event callbacks,
`apply_attr_bindings → set_widget_attr → apply_attr` pushes automatically. When the push targets entity-level attributes (`color`/`metallic`/
`roughness`/`emissive`/`texture`/`unlit`/`uv-tiling` etc.), `apply_attr`'s `_ =>` branch **broadcasts to all entities** —
suitable for "uniform re-skinning"; when it targets scene-level attributes (`camera-*`/`auto-rotate`/`background`/`env-*`/`shadow`/`orbit`),
only Scene3D's own fields update, entities untouched.

```qml
Scene3D {
    id: main_scene
    color: {{accent}}           // broadcast to all entities' base color
    metallic: {{metallic}}
    rotation-speed: {{spin}}
    env-intensity: {{env}}
    Entity3D { name: "cube"  mesh: "cube"   position: "-2.6,0,0" }
    Entity3D { name: "torus" mesh: "torus"  position: "2.6,0,0" }
}
```

> After `self.accent = "#FF6600".into();` in a callback, the framework's auto-push turns both entities orange simultaneously.

**Known limitation**: attributes inside `<Entity3D>` child tags (`position` / `name` etc.) **do not yet support `{{field}}` bindings** (the factory's `attr_to_text`
does not recognize Interpolation; a per-child-entity widget_id penetration mechanism is needed, a later batch); for now declare child tags statically,
and use the "imperative API" below for dynamic attributes.

### Imperative Entity Add/Remove

The factory writes the DSL `id: "…"` into `Scene3D.id`; business code locates the instance by string id and modifies via closure; on hit the framework auto-`mark_dirty`s,
and the next frame's present re-collects the viewport composite (same convention as Tree/List/MenuBar). Method chain:

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::component::widget::scene3d::EntityDesc;

// Add an entity
global_api::with_scene3d_by_id("main_scene", |s| {
    let mut e = EntityDesc::default();
    e.name = "new".into();
    e.mesh_type = "sphere".into();
    e.position = [2.0, 0.0, 0.0];
    s.add_entity(e);
});

// Targeted attribute change by name (no new entity created)
global_api::with_scene3d_by_id("main_scene", |s| {
    s.set_entity_attr_by_name("new", "color", "#F56C6C");
});

// Remove
global_api::with_scene3d_by_id("main_scene", |s| {
    s.remove_by_name("new");       // removes one by name match
    // s.remove_entity(0);         // remove by index
    // s.clear_entities();         // clear all (next frame the 3D area shows only the background clear)
});
```

**Available methods** (all `pub`):

| Method | Behavior |
|------|------|
| `entity_count()` | Current entity count |
| `find_by_name(name)` | Index of the first match (empty string always None) |
| `add_entity(EntityDesc)` | Appends; the implicit default entity is auto-dropped if never customized |
| `remove_entity(index)` | Removes by index; None when out of bounds |
| `remove_by_name(name)` | Removes by name; false when no match |
| `clear_entities()` | Clears all (idempotent) |
| `set_entity_attr_by_name(name, key, value)` | Targeted attribute write to a single entity by name (same set_attr entry as DSL) |
| `set_entity_attr_by_index(index, key, value)` | Targeted attribute write by index |

The locating entry is a three-layer same-name forward: `global_api::with_scene3d_by_id` (public facade) → `WidgetFactory::with_scene3d_by_id`
(core internal, traverses all view registries, returns on first hit) → `WidgetRegistry::with_scene3d_by_id` (searches a single view registry only);
all exist only under the `3d` feature, and auto-mark-dirty on hit.

## Entity Transform Animation

It directly reuses the non-visual `PropertyAnimation` component — the `AnimatableProperty` enum gains 5 new 3D variants,
and the routing side bypasses Widget geometry APIs (`set_position/set_size/anim_rects`) to write entity fields directly,
avoiding interference with "absolute coordinate semantics".

### DSL Form

```qml
Scene3D { id: "main_scene"
    Entity3D { name: "ball"  mesh: "sphere" position: "0,-3,0" }
    Entity3D { name: "box"   mesh: "cube"   position: "2,0,0" }
}

// Bounce: the ball entity cycles along world Y from -3 to 3
PropertyAnimation {
    target: "main_scene"      // Scene3D's DSL id
    entity: "ball"             // target entity name (falls back to implicit index 0 when unset)
    property: "position-y"    // options: position-x/position-y/position-z/scale/rotate
    from: -3.0
    to: 3.0
    duration: 1500
    easing: "ease-in-out"
    loop: true
    auto-start: true
}

// Rotate + scale: the box entity spins 45°/s + breathing scale
PropertyAnimation {
    target: "main_scene"; entity: "box"; property: "rotate"
    from: 0; to: 360; duration: 8000; loop: true; auto-start: true
}
PropertyAnimation {
    target: "main_scene"; entity: "box"; property: "scale"
    from: 0.8; to: 1.2; duration: 2000; easing: "ease-in-out"
    loop: true; reverse: true; auto-start: true
}
```

**Property name mapping** (`AnimatableProperty::from_str`):

| DSL attribute name | Enum variant | Written field | Unit |
|-----------|-----------|-----------|------|
| `position-x` / `position_x` / `px` | `PositionX` | `EntityDesc::position[0]` | world coordinates |
| `position-y` / `position_y` / `py` | `PositionY` | `EntityDesc::position[1]` | world coordinates |
| `position-z` / `position_z` / `pz` | `PositionZ` | `EntityDesc::position[2]` | world coordinates |
| `scale` | `Scale` | `EntityDesc::scale` | uniform scale factor |
| `rotate` / `rotation` / `rotation-offset` / `rotation_offset` | `Rotate` | `EntityDesc::rotation_offset` | Euler angle (degrees) |

### Behavioral Notes

- **Write targets**: `target` locates the Scene3D, `entity` locates the entity (unset or empty falls back to index 0, naturally compatible with
  legacy pages without child tags and their implicit single entity); when the name does not exist, `apply_entity3d_transform` returns false,
  never implicitly creating an entity nor affecting others.
- **Coexisting with auto-rotate**: the `rotate` animation writes `rotation_offset` (fixed Euler initial value), while the `auto-rotate` tick
  accumulates `angle` (spin angle); the two fields do not interfere, and the render side composes both on the same axis.
- **No `anim_rects`**: Scene3D's own on-screen geometry never changes (only entity fields refresh), so no "render loop set_position reset by later render" dirty-rect mechanism is needed; Scene3D's `render()` re-collects from `entities` each frame
  → `present` composites the new pose by `viewport_id` MERGE (same chain as D3/B3/F4).
- **Dual paths: top level + inside ScrollView**: at top level, `tick_loading_widgets` inserts `dirty_widgets.insert(scene_id)` on hit;
  inside ScrollView, a `tick_animations` bypass hit sets `needs_full_redraw=true` (driving the subtree's Scene3D to re-render),
  isolated from the existing `anim_rects` 2D path.

### Rust-Side Entry

`PropertyAnimation` gains the field `pub entity: Option<String>`; `AnimatableProperty` gains 5 variants and
the `is_entity3d()` predicate. `Scene3D` provides a centralized write entry:

```rust
pub fn apply_entity3d_transform(
    &mut self,
    entity: Option<&str>,
    prop: AnimatableProperty,
    value: f32,
) -> bool
```

Non-entity transform properties (X/Y/W/H/Opacity passed in) return false; an unmatched `entity` name also returns false (no implicit creation);
on hit it writes the corresponding field and returns true. Business code can pair it with `with_scene3d_by_id` to push a frame manually (no different from the animation tick),
or directly write `entities[i].position/scale/rotation_offset` in a callback and mark dirty.

## z-Order Layer Control

By default Scene3D's 3D image composites **above** the 2D UI (`z-order: "above"`). Set to `"below"` and
the viewport's 3D composites before the 2D layer, its **own rectangle** erased to transparent in the 2D layer (a hole punched), so the 3D shows through from the hole,
while other 2D controls overlapping it still **cover the 3D** in normal paint order — achieving a "2D floating above a 3D background" layered look.

```qml
Scene3D {
    id: scene_bg
    width: 640px
    height: 360px
    z-order: "below"          // 3D as the background layer, 2D controls on top
    mesh: "sphere"
    background: "#0b1020"
}
```

**Implementation notes** (all gated by `3d`; `above` default is bit-identical to old behavior, zero regression):

- The 2D presentation path's blit pipeline changes from "forced opaque + no blend" to **premultiplied alpha blending**
  (`ONE / ONE_MINUS_SRC_ALPHA`; the base texture is already tiny-skia premultiplied pixels). Opaque pixels
  (alpha=255) blend bit-identically to the old path; only transparent hole areas yield to the 3D below, so pure-2D/no-3D pages see zero regression;
- With `z-order: "below"`, Scene3D's `render()` no longer paints an opaque background placeholder rect, instead calling
  `Render::punch_transparent` to erase its own rect to fully transparent in the base (premultiplied RGBA all 0);
- Inside `present()`'s **single** swapchain pass, branching by `Viewport3DEntry::z_below`:
  `Clear → composite(below 3D) → 2D blit → composite(above 3D)`; the branch list carries the viewport's original cache index,
  keeping keys aligned with `render_offscreen`'s offscreen slots;
- `Render::punch_transparent` is a no-op by default: in renderers without transparent-hole support (including the softbuffer fallback),
  `below` degrades to being covered by 2D, nothing else affected.

::: warning Usage Boundaries
`below` requires that the 2D layer within that rect has **no other opaque drawing besides Scene3D's own placeholder**. If a parent container paints
an opaque base beneath it, that base covers the 3D (the hole is punched when Scene3D draws, later than the parent). The typical usage is a `below` Scene3D as the page background layer, with transparent controls layered above that paint no opaque base. The look awaits on-device confirmation; behavior is pinned by Scene3D-layer
`z_below` parsing and viewport collection unit tests.
:::

## Orbit Interactive Camera (`orbit: true`)

With `orbit` on, the camera is fully driven by spherical coordinates (yaw/pitch/distance, centered on `camera-target`); interaction conventions:

- **Drag to rotate**: press anywhere in the viewport and drag, "grab the scene and follow" — dragging right moves the view left, dragging down tilts the view up;
  pitch clamps to ±85° to prevent gimbal-lock flips; yaw accumulates unbounded (internally wrapped to prevent precision drift);
- **Wheel zoom**: scroll up zooms in, scroll down zooms out, exponential mapping (zoom rate proportional to current distance),
  distance clamped `0.5 – 50`; when orbit is on and the viewport is hit, the wheel is **exclusive** and does not scroll the outer page;
- **No initial pose jump**: the moment `orbit` enables, spherical coordinates are back-computed from the current `camera-position/camera-target`;
  after enabling, changing `camera-position` / `camera-distance` / `camera-target` re-syncs by back-computation;
  pages that "first position the camera via camera-*, then enable orbit" behave unchanged;
- Both top-level and `ScrollView`-nested Scene3D support it; drag/wheel events are routed correctly by the hosting container (content-space coordinates,
  composed with scroll offset).

Rust-side programmatic control: `set_orbit_enabled(on)`, direct assignment to `orbit_yaw/orbit_pitch/orbit_distance`
(all `pub` fields), or `apply_attr("orbit", "true")`.

## Normal and metallic-roughness Textures

The three textures (albedo / normal / mr) share one UV (`uv-tiling`/`uv-offset`) and one sampler
(linear filtering + Repeat addressing, avoiding new bindings); the `model_pool` key extends to the six-tuple
`(viewport index, entity index, mesh, albedo, normal, mr)`; any texture path change rebuilds the bind group automatically.

- **`normal-texture`**: tangent-space normal texture (common OpenGL convention: +Y up; DirectX textures need the G channel flipped manually).
  CPU-side, `render3d::tangents::generate_tangents` generates vertex tangents/chi by angle weighting (MikkTSpace-equivalent),
  uploaded with the mesh as a separate second vertex buffer (`VertexTangent`: location 3 / `vec4<f32>` / stride 16,
  xyz=world-normalized tangent T, w=chirality ±1; the `Vertex` layout stays 32B unchanged, and the shadow pipeline consumes no tangents).
  In the fragment shader the TBN is resolved first: `T = normalize(tangent.xyz)`, `B = cross(N,T) * tangent.w`,
  `nts = textureSample(normal_tex, uv).xyz * 2.0 - 1.0`, final `normal = normalize(T*nts.x + B*nts.y + N*nts.z)`.
  When unset, `default_normal_texture` binds a neutral `(0.5,0.5,1,1)` 1×1 → result ≈ geometric normals, **zero regression**;
  degenerate triangles (isolated vertices / zero-area UVs) output zero tangents, and the `length(tangent) < 0.0001` sentinel auto-falls back to geometric normals.
- **`mr-texture`**: glTF's metallicRoughnessTexture — packed by R/G/B; this project samples only
  **g=roughness, b=metallic** (the R channel's occlusion is not implemented). Enablement is decided by a non-empty path
  (`ModelUniform.mr_enabled` reuses the old `_pad` slot; uniform size stays 128);
  when disabled, the `metallic`/`roughness` scalar attributes apply, **zero regression**. By default a 1×1 `(0,0,0,255)` placeholder binds.

```qml
Entity3D {
    mesh: "plane"
    texture: "assets/image/wall.png"           // albedo
    normal-texture: "assets/image/wall_n.png"  // tangent-space normal (+Y up)
    mr-texture: "assets/image/wall_mr.png"     // g=roughness, b=metallic
    uv-tiling: "4,4"
}
```

Two headless readback end-to-end tests (`render3d::readback_tests::*`) pin behavior via `register_dynamic_asset`-injected in-memory PNGs:
`normal_map_inverted_darkens_front_face` (neutral forward baseline both bright at 130 vs inverted normal (128,128,0) darkening to 0,
front-face n·l zeroed), `mr_texture_metallic_darkens_front_face` (baseline 130 vs MR (0,255,255) maxing metallic to zero diffuse, darkening to 71); signal differences all ≥ 20 gray levels; bump detail and metallic look await on-device confirmation.

## Entity Picking and `@click` (Effective When `orbit: false`)

CPU-side ray picking is provided: when the viewport is clicked, a world-space ray is generated from the screen point
(unproject via the `view_proj` inverse matrix), Möller–Trumbore intersection runs against each entity's triangle geometry, and the **nearest hit**
entity wins (double-sided hits, natural occlusion handling). Geometry shares the same source of truth as GPU uploads (`primitives::primitive_cpu_mesh` for procedural primitives / `gltf_loader::cpu_mesh` for models),
guaranteeing the picked surface matches the rasterized surface triangle by triangle.

**Event semantics** (same convention as `MouseArea`: record on press, dispatch on release — QML `onClicked` semantics):

- Picking is wired only when **`orbit` is off** — with `orbit: true`, presses are consumed by orbit dragging and do not trigger `@click` (avoiding disturbance to rotation interaction);
- A "press–release" pair both landing inside the viewport rect triggers picking; on entity hit, `@click` dispatches to that Scene3D,
  event value = the hit entity's `name` (unnamed falls back to the entity index string); clicking blank space with no entity hit dispatches nothing;
- Picking for Scene3D nested in `ScrollView` (content-space coordinate routing) awaits a later batch; currently only top-level viewports work.

```qml
Scene3D {
    id: scene
    width: 480px
    height: 260px
    auto-rotate: false
    @click: "on_entity_clicked"   // callback arg = hit entity name
    Entity3D { name: "red"   mesh: "cube"   position: "-2.6,0,0" color: #F56C6C }
    Entity3D { name: "blue"  mesh: "sphere" position: "2.6,0,0"  color: #409EFF }
}
```

Rust-side pure functions/methods (all headless-testable): `render3d::pick::pick_entity(camera, rect, sx, sy, &entities)`
returns the nearest hit entity index; component-level `Scene3D::pick_at(sx, sy) -> Option<usize>`,
`pick_entity_name(sx, sy) -> Option<String>` (unnamed falls back to index), `note_pick_press(x, y)`.

## Viewport Clipping Inside ScrollView

When Scene3D sits in a `ScrollView`, the composited image is scissor-clipped by "viewport rect ∩ container visible clip window ∩ screen":

- **Partially scrolled out**: 3D sticks only within the visible window, never covering headers or areas outside the container; offscreen still renders the full viewport, no perspective distortion;
- **Scroll following**: each frame re-collects the post-scroll screen position; the 3D image translates in sync with content;
- **Fully scrolled out**: compositing automatically clears the slot, no stale-pose residue; scrolling back keeps the pose (camera spherical coordinates do not change with scrolling);
- Correct under strip incremental redraw (double-buffered scrolling) too: the container temporarily switches to full-content-clip redraw for Scene3D,
  preventing the composite scissor from getting a narrow strip and squashing the 3D into a sliver;
- **Nested containers**: when Scene3D is in the inner of a `ScrollView`-in-`ScrollView`, the outer host recursively drives the inner animation each frame and re-collects inner viewports (inner children are not in the top-level registry collection); when the inner scrolls entirely out of the outer viewport, all its Scene3Ds are registered hidden one by one to clear slots, leaving no stale-pose images.

## Render Pipeline Internals (Advanced)

Timing of one `present` frame (see `window::wgpu_surface`):

1. During the 2D tree render phase, each Scene3D's `render()` paints a background placeholder rect (or punches a transparent hole when `z-order: "below"`)
   and pushes viewport data (camera / light array / entity array / background / screen rect / host clip window `clip` /
   `z_below`) together with the **owning window id** (from `render.window_id()`) into the global `VIEWPORT_COLLECTOR`
   (entries keyed `(u64, Viewport3DEntry)`, bucketed per window for multi-window);
2. At the top of `present()`, `drain_3d_viewports_for(window_id)` (`window_id` is this surface's `render.window_id()`, located **before** the damage early-return) — **only this window's** viewport entries are removed; other windows' pending viewports stay in the collector for their own `present()` (multi-window isolation); the whole-tree render flag is likewise maintained per window (`mark_full_tree_render`/`take_full_tree_render` carry `window_id`); a full-page switch in one window does not affect another window's incremental decision; viewport cache maintenance:
   whole-tree frames **replace wholesale** with the collection result (also cleaning old viewports no longer on the page after switching); incremental frames **merge** by viewport `id`
   (Scene3D instance sequence): same id overwritten with the new pose, new ids appended, hidden clear items removed after merging,
   and viewports not re-collected this frame keep last frame's pose and continue compositing (avoiding partial-recollect frames dropping other regions' 3D and flickering);
   when the collector is empty and no whole-tree render ran this frame, the cache is reused (prevents hover flicker);
3. `GpuContext::render_offscreen`: renders PBR per viewport to its own offscreen target (cached and reused by `(viewport index,w,h,sample count)`),
   background cleared per the `background` attribute; when `shadow: true` and the first light is directional, a depth-only
   shadow pass runs before the PBR pass, writing into a viewport-slot-cached shadow map (note: the same depth texture cannot be both written and sampled in one pass;
   the shadow pass binds a separate bind group with a 1×1 placeholder);
   with `msaa: 4` and device/format 4x support (`GpuContext::pipeline_msaa4` non-empty), color/depth use 4x multisampling,
   and the PBR pass resolves into a single-sample resolve texture via `resolve_target` for composite sampling; capability gaps auto-degrade to 1x (env var `HYGUI_DISABLE_MSAA=1` force-disables globally — the escape hatch when the GL backend's resolve is unstable);
4. Within a **single** swapchain render pass (branched by z-order): `LoadOp::Clear` →
   composite the `z_below` group of quads → 2D blit (premultiplied alpha blending; opaque areas cover, transparent holes preserve the 3D below)
   → composite the `above` (default) group. `composite_into_pass` overlays each viewport's offscreen result as a rectangular quad
   (straight alpha blending), setting scissor per viewport by `rect ∩ clip ∩ screen` (hidden/zero-size/empty-intersection viewports skipped);
   logical→physical converts by `window.get_scale_factor()`: offscreen size `(w×scale, h×scale)` truncated to ints, scissor
   origin floored, right/bottom bounds ceiled and clamped to target bounds — fractional scales like 1.25/1.5 and high DPI align without overflow;
   the branch list carries the viewport's original index, aligned with step 3's offscreen slot keys;
5. `submit` + `present`.

Performance: uniform buffers and bind groups for scenes/models/quads are pooled by stable keys
(`scene_pool` / `model_pool` / `quad_pool`); each frame only `write_buffer` updates data;
texture/mesh/size/sample-count changes swap keys and rebuild automatically; meshes, textures, offscreen targets, and shadow maps cache across frames.
The `scene_pool` key includes the shadow binding state `(viewport index, shadow_on)`: toggling changes the bound depth texture
(real shadow map vs 1×1 default image), so key-swap rebuild prevents stale binding freezes; the `quad_pool` key includes sample count
`(viewport index,w,h,sample count)`: dynamic msaa switching changes bound views (`color_view` vs `resolve_view`),
and reusing the old group would sample an unresolved texture.

Source lives in `huiyu-gui-render-wgpu/src/render3d/` (`types` / `uniforms` / `primitives` / `tangents` / `pipeline` /
`texture` / `gltf_loader` / `pick` / `collector` / `mod`=GpuContext), the component in
`huiyu-gui-core/src/component/widget/scene3d.rs`, and the composite wiring in `huiyu-gui-render-wgpu/src/gpu_present.rs`.

## Related Components

- [Surface](surface.md)
- [Canvas](canvas.md)
- [Image](image.md)
- [Camera](camera.md)
