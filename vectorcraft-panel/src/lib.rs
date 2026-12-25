//! Omarchy Icon Colors: a VectorCraft panel plug-in (plug-in ABI v1).
//!
//! Omarchy draws its app icons from `.svg.tpl` templates whose colors are roles
//! (`{{ icon_main }}`, `{{ icon_shadow }}`, …) that each theme fills in. This panel keeps
//! one global swatch per role in the document, so art drawn with those swatches recolors
//! when a swatch changes. Picking a theme in the panel sets every role swatch, and the
//! artboard's background, to that theme's colors.
//!
//! "Design colors" are Tokyo Night's roles with no two alike, so an SVG exported in them
//! turns back into placeholders exactly (`omarchy-icon-tpl to-tpl`).
//!
//! Add Role Swatches links the selected art: each color of it that is one of the shown
//! palette's roles becomes that role's swatch, and the roles it doesn't use are added too.

use serde_json::{Value, json};
use std::collections::BTreeSet;

const MANIFEST: &str = r#"{
  "id": "io.github.genkerensky.omarchy-icon-colors",
  "name": "Omarchy Icon Colors",
  "version": "1.0.0",
  "kind": "panel",
  "api": 2,
  "permissions": ["ui.panel", "commands", "doc.read"],
  "commandAllowlist": ["swatch.new", "swatch.newGroup", "swatch.edit", "artboard.setProps"],
  "author": "GenKerensky",
  "description": "Preview icons drawn with Omarchy's icon role swatches in each theme's colors."
}"#;

/// The palettes `bin/omarchy-icon-palettes` wrote when the plug-in was built.
const PALETTES: &str = include_str!("../../palettes.json");

const GROUP: &str = "Omarchy icon roles";

#[unsafe(no_mangle)]
pub extern "C" fn vc_abi_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn vc_manifest() -> u64 {
    pack(MANIFEST.as_bytes())
}

#[unsafe(no_mangle)]
pub extern "C" fn vc_alloc(size: u32) -> u32 {
    let mut block = Vec::<u8>::with_capacity(size as usize);
    let ptr = block.as_mut_ptr();
    std::mem::forget(block);
    ptr as u32
}

/// # Safety
/// The host guarantees the input block came from `vc_alloc` and holds `input_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vc_run(input: *const u8, input_len: u32, _params: *const u8, _params_len: u32) -> i64 {
    // SAFETY: see the function's contract.
    let input = unsafe { std::slice::from_raw_parts(input, input_len as usize) };
    let answer = match serde_json::from_slice::<Value>(input) {
        Ok(input) => answer(&input).unwrap_or_else(|e| json!({"error": e})),
        Err(_) => json!({"error": "the panel's input isn't JSON"}),
    };
    output(&answer)
}

struct Palette {
    slug: String,
    name: String,
    background: String,
    /// (role, #rrggbb) in role order.
    roles: Vec<(String, String)>,
}

fn palettes() -> Vec<Palette> {
    let all: Value = serde_json::from_str(PALETTES).expect("palettes.json is JSON");
    let order: Vec<String> = all["roles"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    all["palettes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| Palette {
            slug: p["slug"].as_str().unwrap_or_default().to_string(),
            name: p["name"].as_str().unwrap_or_default().to_string(),
            background: p["background"].as_str().unwrap_or_default().to_string(),
            roles: order.iter().map(|r| (r.clone(), p["roles"][r].as_str().unwrap_or_default().to_string())).collect(),
        })
        .collect()
}

fn answer(input: &Value) -> Result<Value, String> {
    let palettes = palettes();
    let event = &input["event"];
    let values = &input["values"];
    let mut state = if input["state"].is_object() { input["state"].clone() } else { json!({"theme": "design", "artboard": true}) };

    // The panel's fields as they are now; the dropdown shows names, the state keeps slugs.
    if let Some(name) = values["theme"].as_str() {
        if let Some(p) = palettes.iter().find(|p| p.name == name) {
            state["theme"] = json!(p.slug);
        }
    }
    if let Some(on) = values["artboard"].as_bool() {
        state["artboard"] = json!(on);
    }
    let current = palettes.iter().find(|p| Some(p.slug.as_str()) == state["theme"].as_str()).unwrap_or(&palettes[0]);
    let paint_artboard = state["artboard"].as_bool().unwrap_or(true);
    let artboard = input["artboard"].as_u64().or(input["_context"]["artboard"].as_u64()).unwrap_or(0);

    let mut commands = Vec::new();
    match (event["type"].as_str(), event["target"].as_str()) {
        (Some("change"), Some("theme")) => {
            for (role, hex) in &current.roles {
                commands.push(json!({"command": "swatch.edit", "params": {"name": role, "color": hex}}));
            }
            if paint_artboard {
                commands.push(artboard_color(artboard, json!(current.background)));
            }
        }
        (Some("change"), Some("artboard")) => {
            let color = if paint_artboard { json!(current.background) } else { Value::Null };
            commands.push(artboard_color(artboard, color));
        }
        (Some("click"), Some("setup")) => commands = setup(current, input["objects"].as_array().map(Vec::as_slice).unwrap_or(&[]))?,
        _ => {}
    }
    Ok(json!({"panel": panel(&palettes, current, paint_artboard), "state": state, "commands": commands}))
}

fn artboard_color(index: u64, color: Value) -> Value {
    json!({"command": "artboard.setProps", "params": {"index": index, "color": color}})
}

/// Commands that give the document a global swatch per role, linking the selected art's
/// colors that are the palette's roles to them.
fn setup(palette: &Palette, objects: &[Value]) -> Result<Vec<Value>, String> {
    let mut used = BTreeSet::new();
    for object in objects {
        for paint in paints(object) {
            if paint["swatch"].as_str().is_some_and(|s| s.starts_with("icon_")) {
                return Err("This document already has role swatches. Pick a theme to recolor them.".to_string());
            }
            if paint["swatch"].is_string() {
                continue;
            }
            if let Some(hex) = hex_of(&paint["color"]) {
                used.insert(hex);
            }
        }
    }

    let mut commands = Vec::new();
    let mut linked = BTreeSet::new();
    if !used.is_empty() {
        // Every unlinked color of the selection becomes a global swatch named by its values,
        // and the art links to it; the ones that are roles are renamed after their role.
        commands.push(json!({"command": "swatch.newGroup", "params": {"name": GROUP, "fromArtwork": true, "toGlobal": true}}));
        for (role, hex) in &palette.roles {
            if used.contains(hex) && !linked.iter().any(|(_, h): &(String, String)| h == hex) {
                commands.push(json!({"command": "swatch.edit", "params": {"name": value_name(hex), "newName": role}}));
                linked.insert((role.clone(), hex.clone()));
            }
        }
    }
    let missing: Vec<&(String, String)> = palette.roles.iter().filter(|(r, _)| !linked.iter().any(|(l, _)| l == r)).collect();
    for (role, hex) in &missing {
        let mut params = json!({"name": role, "color": hex, "global": true});
        if !used.is_empty() {
            params["group"] = json!(GROUP);
        }
        commands.push(json!({"command": "swatch.new", "params": params}));
    }
    if used.is_empty() {
        let names: Vec<&String> = missing.iter().map(|(r, _)| r).collect();
        commands.push(json!({"command": "swatch.newGroup", "params": {"name": GROUP, "swatches": names}}));
    }
    Ok(commands)
}

/// The solid paints and gradient stops of an object's fills and strokes.
fn paints(object: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let fills = object["fills"].as_array().into_iter().flatten();
    let strokes = object["strokes"].as_array().into_iter().flatten().map(|s| &s["paint"]);
    for paint in fills.chain(strokes) {
        match paint["type"].as_str() {
            Some("solid") => out.push(paint.clone()),
            Some("gradient") => out.extend(paint["gradient"]["stops"].as_array().into_iter().flatten().cloned()),
            _ => {}
        }
    }
    out
}

/// `#rrggbb` of an RGB color as VectorCraft holds it, components 0–1.
fn hex_of(color: &Value) -> Option<String> {
    if color["model"].as_str() != Some("rgb") {
        return None;
    }
    let c = |k: &str| color[k].as_f64().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    Some(format!("#{:02x}{:02x}{:02x}", c("r")?, c("g")?, c("b")?))
}

/// The name VectorCraft gives a new RGB swatch: `R=122 G=162 B=247`.
fn value_name(hex: &str) -> String {
    let c = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
    format!("R={} G={} B={}", c(1), c(3), c(5))
}

fn panel(palettes: &[Palette], current: &Palette, paint_artboard: bool) -> Value {
    let names: Vec<&String> = palettes.iter().map(|p| &p.name).collect();
    let roles: Vec<Value> = current.roles.iter().map(|(r, h)| json!({"type": "text", "text": format!("{r}  {h}")})).collect();
    let hint = if current.slug == "design" {
        "Export SVG in these colors, then run omarchy-icon-tpl to-tpl.".to_string()
    } else {
        format!("Previewing {}. Switch back to Design colors before you export.", current.name)
    };
    json!({"items": [
        {"type": "choice", "id": "theme", "label": "Theme", "options": names, "value": current.name},
        {"type": "bool", "id": "artboard", "label": "Paint the artboard in the theme's background", "value": paint_artboard},
        {"type": "text", "text": hint},
        {"type": "separator"},
        {"type": "button", "id": "setup", "label": "Add Role Swatches"},
        {"type": "text", "text": "Once per document. Select imported art first to link its colors."},
        {"type": "group", "label": "Role colors", "open": false, "items": roles},
    ]})
}

fn output(v: &Value) -> i64 {
    let Ok(bytes) = serde_json::to_vec(v) else { return -1 };
    pack(bytes.leak()) as i64
}

fn pack(bytes: &[u8]) -> u64 {
    ((bytes.len() as u64) << 32) | bytes.as_ptr() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_names_match_vectorcraft() {
        assert_eq!(value_name("#7aa2f7"), "R=122 G=162 B=247");
        assert_eq!(hex_of(&json!({"model": "rgb", "r": 0.054901961237192154, "g": 0.054901961237192154, "b": 0.0784313753247261})).as_deref(), Some("#0e0e14"));
    }

    #[test]
    fn design_colors_are_all_different() {
        let p = &palettes()[0];
        let hexes: BTreeSet<&String> = p.roles.iter().map(|(_, h)| h).collect();
        assert_eq!(p.slug, "design");
        assert_eq!(hexes.len(), p.roles.len());
    }
}
