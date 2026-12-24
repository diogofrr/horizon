//! Bedrock Edition geometry format (`.geo.json`), as GeckoLib and Blockbench write it.
//!
//! Parses format versions 1.12.0 and 1.14.0+ into a tree of [`GeoBone`]s with cubes
//! and locators, ready for the renderer to bake into quads. The format is the same
//! one Bedrock Edition and GeckoLib use: a JSON file with a `format_version` and a
//! `minecraft:geometry` array (1.14+) or `geometry.<name>` objects (1.12).
//!
//! Reference: <https://wiki.bedrock.dev/guide/format-versions.html>

use serde::Deserialize;
use std::collections::BTreeMap;

/// A parsed `.geo.json` file: one or more named geometry definitions.
#[derive(Clone, Debug)]
pub struct GeoFile {
    pub models: Vec<GeoModel>,
}

/// One geometry definition (`geometry.<name>` or an entry of `minecraft:geometry`).
#[derive(Clone, Debug)]
pub struct GeoModel {
    pub identifier: String,
    pub texture_width: u32,
    pub texture_height: u32,
    /// Visible distance in blocks (default 32).
    pub visible_bounds_width: f32,
    pub visible_bounds_height: f32,
    pub visible_bounds_offset: [f32; 3],
    pub bones: Vec<GeoBone>,
}

/// A bone in the geometry hierarchy.
#[derive(Clone, Debug)]
pub struct GeoBone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
    pub mirror: bool,
    pub inflate: f32,
    pub cubes: Vec<GeoCube>,
    pub locators: BTreeMap<String, GeoLocator>,
}

/// A cube (box) on a bone.
#[derive(Clone, Debug)]
pub struct GeoCube {
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
    pub inflate: f32,
    pub mirror: bool,
    pub uv: GeoUv,
}

/// UV mapping for a cube: either box UV (one offset) or per-face UV.
#[derive(Clone, Debug)]
pub enum GeoUv {
    /// Box UV: `[u, v]` offset on the texture, faces laid out automatically.
    Box([f32; 2]),
    /// Per-face UV: each face has its own `[u, v, w, h]`.
    PerFace(BTreeMap<String, GeoFaceUv>),
}

/// Per-face UV coordinates.
#[derive(Clone, Debug, Deserialize)]
pub struct GeoFaceUv {
    pub uv: [f32; 2],
    pub uv_size: [f32; 2],
}

/// A locator (attachment point) on a bone.
#[derive(Clone, Debug)]
pub struct GeoLocator {
    pub offset: [f32; 3],
    pub rotation: [f32; 3],
}

/// Parse a `.geo.json` file.
pub fn parse(text: &str) -> Result<GeoFile, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("geo JSON: {e}"))?;
    let obj = root.as_object().ok_or("geo: expected object")?;

    let format_version = obj
        .get("format_version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.12.0");

    if format_version.starts_with("1.12") {
        parse_1_12(obj)
    } else {
        parse_1_14(obj)
    }
}

fn parse_1_14(obj: &serde_json::Map<String, serde_json::Value>) -> Result<GeoFile, String> {
    let arr = obj
        .get("minecraft:geometry")
        .and_then(|v| v.as_array())
        .ok_or("geo 1.14+: missing minecraft:geometry array")?;

    let mut models = Vec::new();
    for entry in arr {
        models.push(parse_model_1_14(entry)?);
    }
    Ok(GeoFile { models })
}

fn parse_1_12(obj: &serde_json::Map<String, serde_json::Value>) -> Result<GeoFile, String> {
    let mut models = Vec::new();
    for (key, value) in obj {
        if key.starts_with("geometry.") {
            let identifier = key.clone();
            models.push(parse_model_1_12(&identifier, value)?);
        }
    }
    if models.is_empty() {
        return Err("geo 1.12: no geometry.* entries found".into());
    }
    Ok(GeoFile { models })
}

fn parse_model_1_14(value: &serde_json::Value) -> Result<GeoModel, String> {
    let obj = value.as_object().ok_or("geo model: expected object")?;

    let desc = obj
        .get("description")
        .and_then(|v| v.as_object())
        .ok_or("geo model: missing description")?;

    let identifier = desc
        .get("identifier")
        .and_then(|v| v.as_str())
        .ok_or("geo model: missing identifier")?
        .to_owned();

    let texture_width = desc
        .get("texture_width")
        .and_then(|v| v.as_u64())
        .unwrap_or(64) as u32;
    let texture_height = desc
        .get("texture_height")
        .and_then(|v| v.as_u64())
        .unwrap_or(64) as u32;

    let visible_bounds_width = desc
        .get("visible_bounds_width")
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0) as f32;
    let visible_bounds_height = desc
        .get("visible_bounds_height")
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0) as f32;
    let visible_bounds_offset = parse_f32_3(
        desc.get("visible_bounds_offset")
            .unwrap_or(&serde_json::Value::Null),
    );

    let bones_arr = obj
        .get("bones")
        .and_then(|v| v.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[]);

    let mut bones = Vec::new();
    for bone_val in bones_arr {
        bones.push(parse_bone(bone_val)?);
    }

    Ok(GeoModel {
        identifier,
        texture_width,
        texture_height,
        visible_bounds_width,
        visible_bounds_height,
        visible_bounds_offset,
        bones,
    })
}

fn parse_model_1_12(identifier: &str, value: &serde_json::Value) -> Result<GeoModel, String> {
    let obj = value.as_object().ok_or("geo 1.12 model: expected object")?;

    let texture_width = obj
        .get("texturewidth")
        .and_then(|v| v.as_u64())
        .unwrap_or(64) as u32;
    let texture_height = obj
        .get("textureheight")
        .and_then(|v| v.as_u64())
        .unwrap_or(64) as u32;

    let visible_bounds_width = obj
        .get("visible_bounds_width")
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0) as f32;
    let visible_bounds_height = obj
        .get("visible_bounds_height")
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0) as f32;
    let visible_bounds_offset = parse_f32_3(
        obj.get("visible_bounds_offset")
            .unwrap_or(&serde_json::Value::Null),
    );

    let bones_arr = obj
        .get("bones")
        .and_then(|v| v.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[]);

    let mut bones = Vec::new();
    for bone_val in bones_arr {
        bones.push(parse_bone(bone_val)?);
    }

    Ok(GeoModel {
        identifier: identifier.to_owned(),
        texture_width,
        texture_height,
        visible_bounds_width,
        visible_bounds_height,
        visible_bounds_offset,
        bones,
    })
}

fn parse_bone(value: &serde_json::Value) -> Result<GeoBone, String> {
    let obj = value.as_object().ok_or("geo bone: expected object")?;

    let name = obj
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or("geo bone: missing name")?
        .to_owned();

    let parent = obj
        .get("parent")
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    let pivot = parse_f32_3(obj.get("pivot").unwrap_or(&serde_json::Value::Null));
    let rotation = parse_f32_3(obj.get("rotation").unwrap_or(&serde_json::Value::Null));
    let mirror = obj.get("mirror").and_then(|v| v.as_bool()).unwrap_or(false);
    let inflate = obj.get("inflate").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

    let cubes_arr = obj
        .get("cubes")
        .and_then(|v| v.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[]);

    let mut cubes = Vec::new();
    for cube_val in cubes_arr {
        cubes.push(parse_cube(cube_val, mirror, inflate)?);
    }

    let mut locators = BTreeMap::new();
    if let Some(loc_obj) = obj.get("locators").and_then(|v| v.as_object()) {
        for (loc_name, loc_val) in loc_obj {
            locators.insert(loc_name.clone(), parse_locator(loc_val));
        }
    }

    Ok(GeoBone {
        name,
        parent,
        pivot,
        rotation,
        mirror,
        inflate,
        cubes,
        locators,
    })
}

fn parse_cube(
    value: &serde_json::Value,
    bone_mirror: bool,
    bone_inflate: f32,
) -> Result<GeoCube, String> {
    let obj = value.as_object().ok_or("geo cube: expected object")?;

    let origin = parse_f32_3(obj.get("origin").unwrap_or(&serde_json::Value::Null));
    let size = parse_f32_3(obj.get("size").unwrap_or(&serde_json::Value::Null));
    let pivot = parse_f32_3(obj.get("pivot").unwrap_or(&serde_json::Value::Null));
    let rotation = parse_f32_3(obj.get("rotation").unwrap_or(&serde_json::Value::Null));
    let inflate = obj
        .get("inflate")
        .and_then(|v| v.as_f64())
        .unwrap_or(bone_inflate as f64) as f32;
    let mirror = obj
        .get("mirror")
        .and_then(|v| v.as_bool())
        .unwrap_or(bone_mirror);

    let uv = if let Some(uv_val) = obj.get("uv") {
        if uv_val.is_array() {
            GeoUv::Box(parse_f32_2(uv_val))
        } else if let Some(uv_obj) = uv_val.as_object() {
            let mut faces = BTreeMap::new();
            for (face_name, face_val) in uv_obj {
                if let Some(face_obj) = face_val.as_object() {
                    let uv = parse_f32_2(face_obj.get("uv").unwrap_or(&serde_json::Value::Null));
                    let uv_size =
                        parse_f32_2(face_obj.get("uv_size").unwrap_or(&serde_json::Value::Null));
                    faces.insert(face_name.clone(), GeoFaceUv { uv, uv_size });
                }
            }
            GeoUv::PerFace(faces)
        } else {
            GeoUv::Box([0.0, 0.0])
        }
    } else {
        GeoUv::Box([0.0, 0.0])
    };

    Ok(GeoCube {
        origin,
        size,
        pivot,
        rotation,
        inflate,
        mirror,
        uv,
    })
}

fn parse_locator(value: &serde_json::Value) -> GeoLocator {
    if value.is_array() {
        return GeoLocator {
            offset: parse_f32_3(value),
            rotation: [0.0; 3],
        };
    }
    if let Some(obj) = value.as_object() {
        let offset = parse_f32_3(obj.get("offset").unwrap_or(&serde_json::Value::Null));
        let rotation = parse_f32_3(obj.get("rotation").unwrap_or(&serde_json::Value::Null));
        return GeoLocator { offset, rotation };
    }
    GeoLocator {
        offset: [0.0; 3],
        rotation: [0.0; 3],
    }
}

fn parse_f32_3(value: &serde_json::Value) -> [f32; 3] {
    if let Some(arr) = value.as_array() {
        let x = arr.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let y = arr.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let z = arr.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        [x, y, z]
    } else {
        [0.0; 3]
    }
}

fn parse_f32_2(value: &serde_json::Value) -> [f32; 2] {
    if let Some(arr) = value.as_array() {
        let u = arr.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let v = arr.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        [u, v]
    } else {
        [0.0; 2]
    }
}

/// Return the root bone names (those with no parent).
pub fn root_bones(model: &GeoModel) -> Vec<&str> {
    model
        .bones
        .iter()
        .filter(|b| b.parent.is_none())
        .map(|b| b.name.as_str())
        .collect()
}

/// Find a bone by name anywhere in the flat list.
pub fn find_bone<'a>(model: &'a GeoModel, name: &str) -> Option<&'a GeoBone> {
    model.bones.iter().find(|b| b.name == name)
}

/// Return the direct children of a bone by name.
pub fn children_of<'a>(model: &'a GeoModel, parent_name: &str) -> Vec<&'a GeoBone> {
    model
        .bones
        .iter()
        .filter(|b| b.parent.as_deref() == Some(parent_name))
        .collect()
}

/// Convert a [`GeoModel`] into quads suitable for rendering, using box UV layout.
/// Each cube produces six faces (or fewer if per-face UV omits them).
/// Returns `(vertices, indices)` where each vertex is `[x, y, z, u, v, nx, ny, nz]`.
pub fn bake_geo_model(model: &GeoModel) -> Vec<BakedGeoBone> {
    model
        .bones
        .iter()
        .map(|bone| bake_bone(bone, model.texture_width, model.texture_height))
        .collect()
}

/// A baked bone ready for rendering.
#[derive(Clone, Debug)]
pub struct BakedGeoBone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
    pub quads: Vec<BakedQuad>,
    pub locators: BTreeMap<String, GeoLocator>,
}

/// A baked quad: four vertices with position, UV and normal.
#[derive(Clone, Debug)]
pub struct BakedQuad {
    pub vertices: [[f32; 5]; 4],
    pub normal: [f32; 3],
}

fn bake_bone(bone: &GeoBone, tex_w: u32, tex_h: u32) -> BakedGeoBone {
    let mut quads = Vec::new();
    for cube in &bone.cubes {
        bake_cube(cube, tex_w, tex_h, &mut quads);
    }
    BakedGeoBone {
        name: bone.name.clone(),
        parent: bone.parent.clone(),
        pivot: bone.pivot,
        rotation: bone.rotation,
        quads,
        locators: bone.locators.clone(),
    }
}

pub fn bake_cube(cube: &GeoCube, tex_w: u32, tex_h: u32, out: &mut Vec<BakedQuad>) {
    let [ox, oy, oz] = cube.origin;
    let [sx, sy, sz] = cube.size;
    let inflate = cube.inflate;

    let x0 = ox - inflate;
    let y0 = oy - inflate;
    let z0 = oz - inflate;
    let x1 = ox + sx + inflate;
    let y1 = oy + sy + inflate;
    let z1 = oz + sz + inflate;

    let tw = tex_w as f32;
    let th = tex_h as f32;

    match &cube.uv {
        GeoUv::Box(uv_offset) => {
            let [u, v] = *uv_offset;
            let w = sx;
            let h = sy;
            let d = sz;
            bake_box_uv(
                x0,
                y0,
                z0,
                x1,
                y1,
                z1,
                u,
                v,
                w,
                h,
                d,
                tw,
                th,
                cube.mirror,
                out,
            );
        }
        GeoUv::PerFace(faces) => {
            bake_per_face_uv(x0, y0, z0, x1, y1, z1, faces, tw, th, out);
        }
    }
}

fn bake_box_uv(
    x0: f32,
    y0: f32,
    z0: f32,
    x1: f32,
    y1: f32,
    z1: f32,
    u: f32,
    v: f32,
    w: f32,
    h: f32,
    d: f32,
    tw: f32,
    th: f32,
    mirror: bool,
    out: &mut Vec<BakedQuad>,
) {
    // Bedrock box UV layout (same as Java Edition's box UV):
    //   top:    (u+d,     v),       size (w, d)
    //   bottom: (u+d+w,   v),       size (w, d)
    //   front:  (u+d,     v+d),     size (w, h)
    //   back:   (u+2*d+w, v+d),     size (w, h)
    //   right:  (u,       v+d),     size (d, h)
    //   left:   (u+d+w,   v+d),     size (d, h)

    let (fl, fr) = if mirror { (x1, x0) } else { (x0, x1) };

    // north (-z)
    let fu = u + d;
    let fv = v + d;
    quad(
        out,
        [fl, y1, z0],
        [fr, y1, z0],
        [fr, y0, z0],
        [fl, y0, z0],
        fu,
        fv,
        w,
        h,
        tw,
        th,
        [0.0, 0.0, -1.0],
    );
    // south (+z)
    let bu = u + 2.0 * d + w;
    let bv = v + d;
    quad(
        out,
        [fr, y1, z1],
        [fl, y1, z1],
        [fl, y0, z1],
        [fr, y0, z1],
        bu,
        bv,
        w,
        h,
        tw,
        th,
        [0.0, 0.0, 1.0],
    );
    // east (+x, right when looking at front)
    let ru = u;
    let rv = v + d;
    quad(
        out,
        [fr, y1, z0],
        [fr, y1, z1],
        [fr, y0, z1],
        [fr, y0, z0],
        ru,
        rv,
        d,
        h,
        tw,
        th,
        [1.0, 0.0, 0.0],
    );
    // west (-x, left)
    let lu = u + d + w;
    let lv = v + d;
    quad(
        out,
        [fl, y1, z1],
        [fl, y1, z0],
        [fl, y0, z0],
        [fl, y0, z1],
        lu,
        lv,
        d,
        h,
        tw,
        th,
        [-1.0, 0.0, 0.0],
    );
    // up (+y, top)
    let tu = u + d;
    let tv = v;
    quad(
        out,
        [fl, y1, z1],
        [fr, y1, z1],
        [fr, y1, z0],
        [fl, y1, z0],
        tu,
        tv,
        w,
        d,
        tw,
        th,
        [0.0, 1.0, 0.0],
    );
    // down (-y, bottom)
    let du = u + d + w;
    let dv = v;
    quad(
        out,
        [fl, y0, z0],
        [fr, y0, z0],
        [fr, y0, z1],
        [fl, y0, z1],
        du,
        dv,
        w,
        d,
        tw,
        th,
        [0.0, -1.0, 0.0],
    );
}

fn bake_per_face_uv(
    x0: f32,
    y0: f32,
    z0: f32,
    x1: f32,
    y1: f32,
    z1: f32,
    faces: &BTreeMap<String, GeoFaceUv>,
    tw: f32,
    th: f32,
    out: &mut Vec<BakedQuad>,
) {
    let face_data: [(&str, [[f32; 3]; 4], [f32; 3]); 6] = [
        (
            "north",
            [[x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [x1, y0, z0]],
            [0.0, 0.0, -1.0],
        ),
        (
            "south",
            [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1]],
            [0.0, 0.0, 1.0],
        ),
        (
            "east",
            [[x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [x1, y0, z1]],
            [1.0, 0.0, 0.0],
        ),
        (
            "west",
            [[x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [x0, y0, z0]],
            [-1.0, 0.0, 0.0],
        ),
        (
            "up",
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
            [0.0, 1.0, 0.0],
        ),
        (
            "down",
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [0.0, -1.0, 0.0],
        ),
    ];

    for (name, verts, normal) in &face_data {
        if let Some(face_uv) = faces.get(*name) {
            let [u, v] = face_uv.uv;
            let [uw, vh] = face_uv.uv_size;
            let u0 = u / tw;
            let v0 = v / th;
            let u1 = (u + uw) / tw;
            let v1 = (v + vh) / th;
            out.push(BakedQuad {
                vertices: [
                    [verts[0][0], verts[0][1], verts[0][2], u0, v0],
                    [verts[1][0], verts[1][1], verts[1][2], u1, v0],
                    [verts[2][0], verts[2][1], verts[2][2], u1, v1],
                    [verts[3][0], verts[3][1], verts[3][2], u0, v1],
                ],
                normal: *normal,
            });
        }
    }
}

fn quad(
    out: &mut Vec<BakedQuad>,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    p3: [f32; 3],
    u: f32,
    v: f32,
    uw: f32,
    vh: f32,
    tw: f32,
    th: f32,
    normal: [f32; 3],
) {
    let u0 = u / tw;
    let v0 = v / th;
    let u1 = (u + uw) / tw;
    let v1 = (v + vh) / th;
    out.push(BakedQuad {
        vertices: [
            [p0[0], p0[1], p0[2], u0, v0],
            [p1[0], p1[1], p1[2], u1, v0],
            [p2[0], p2[1], p2[2], u1, v1],
            [p3[0], p3[1], p3[2], u0, v1],
        ],
        normal,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_1_14_minimal() {
        let json = r#"{
            "format_version": "1.14.0",
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.test",
                    "texture_width": 64,
                    "texture_height": 64
                },
                "bones": [{
                    "name": "root",
                    "pivot": [0, 0, 0],
                    "cubes": [{
                        "origin": [-4, 0, -4],
                        "size": [8, 8, 8],
                        "uv": [0, 0]
                    }]
                }]
            }]
        }"#;
        let file = parse(json).unwrap();
        assert_eq!(file.models.len(), 1);
        assert_eq!(file.models[0].identifier, "geometry.test");
        assert_eq!(file.models[0].bones.len(), 1);
        assert_eq!(file.models[0].bones[0].cubes.len(), 1);
    }

    #[test]
    fn parse_1_12_minimal() {
        let json = r#"{
            "format_version": "1.12.0",
            "geometry.mob": {
                "texturewidth": 32,
                "textureheight": 32,
                "bones": [{
                    "name": "body",
                    "pivot": [0, 12, 0],
                    "cubes": [{
                        "origin": [-3, 6, -3],
                        "size": [6, 12, 6],
                        "uv": [0, 0]
                    }]
                }]
            }
        }"#;
        let file = parse(json).unwrap();
        assert_eq!(file.models.len(), 1);
        assert_eq!(file.models[0].identifier, "geometry.mob");
        assert_eq!(file.models[0].texture_width, 32);
    }

    #[test]
    fn bake_produces_quads() {
        let json = r#"{
            "format_version": "1.14.0",
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.cube",
                    "texture_width": 64,
                    "texture_height": 64
                },
                "bones": [{
                    "name": "body",
                    "pivot": [0, 0, 0],
                    "cubes": [{
                        "origin": [0, 0, 0],
                        "size": [2, 2, 2],
                        "uv": [0, 0]
                    }]
                }]
            }]
        }"#;
        let file = parse(json).unwrap();
        let baked = bake_geo_model(&file.models[0]);
        assert_eq!(baked.len(), 1);
        assert_eq!(baked[0].quads.len(), 6);
    }

    #[test]
    fn per_face_uv() {
        let json = r#"{
            "format_version": "1.14.0",
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.perface",
                    "texture_width": 16,
                    "texture_height": 16
                },
                "bones": [{
                    "name": "head",
                    "pivot": [0, 0, 0],
                    "cubes": [{
                        "origin": [0, 0, 0],
                        "size": [4, 4, 4],
                        "uv": {
                            "north": {"uv": [0, 0], "uv_size": [4, 4]},
                            "south": {"uv": [4, 0], "uv_size": [4, 4]}
                        }
                    }]
                }]
            }]
        }"#;
        let file = parse(json).unwrap();
        let baked = bake_geo_model(&file.models[0]);
        assert_eq!(baked[0].quads.len(), 2);
    }

    #[test]
    fn locators_parsed() {
        let json = r#"{
            "format_version": "1.14.0",
            "minecraft:geometry": [{
                "description": {
                    "identifier": "geometry.loc",
                    "texture_width": 16,
                    "texture_height": 16
                },
                "bones": [{
                    "name": "hand",
                    "pivot": [0, 0, 0],
                    "locators": {
                        "held_item": [0, 5, 0],
                        "particle": {"offset": [1, 2, 3], "rotation": [0, 90, 0]}
                    }
                }]
            }]
        }"#;
        let file = parse(json).unwrap();
        let bone = &file.models[0].bones[0];
        assert_eq!(bone.locators.len(), 2);
        assert_eq!(bone.locators["held_item"].offset, [0.0, 5.0, 0.0]);
        assert_eq!(bone.locators["particle"].rotation, [0.0, 90.0, 0.0]);
    }
}
