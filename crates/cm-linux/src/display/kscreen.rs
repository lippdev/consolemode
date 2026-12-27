//! Plasma 6 kscreen-doctor JSON (libkscreen/src/configserializer.cpp).

use serde::Deserialize;

use super::{Backend, Head, Layout, Mode, Rotation};

#[derive(Deserialize)]
struct Config {
    outputs: Vec<serde_json::Value>,
}

// Some KScreen versions serialize the same mode identifiers as numbers.
#[derive(Deserialize)]
#[serde(untagged)]
enum ModeId {
    Name(String),
    Number(u64),
}

impl ModeId {
    fn name(self) -> String {
        match self {
            Self::Name(id) => id,
            Self::Number(id) => id.to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connector {
    name: String,
    enabled: Option<bool>,
    priority: u32,
    pos: Position,
    scale: f64,
    rotation: u32,
    current_mode_id: Option<ModeId>,
    #[serde(default)]
    preferred_modes: Vec<ModeId>,
    modes: Vec<MonitorMode>,
    #[serde(default)]
    replication_source: i32,
}

#[derive(Deserialize)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MonitorMode {
    id: ModeId,
    size: Size,
    refresh_rate: f64,
}

#[derive(Deserialize)]
struct Size {
    width: u32,
    height: u32,
}

pub(super) fn parse(text: &str) -> Result<Layout, String> {
    let config: Config = serde_json::from_str(text).map_err(|e| format!("KScreen JSON: {e}"))?;
    let mut heads = Vec::new();
    for output in config.outputs {
        match output["connected"].as_bool() {
            Some(false) => continue,
            Some(true) => {}
            None => return Err("Missing KScreen connection state".into()),
        }
        let c: Connector = serde_json::from_value(output).map_err(|e| format!("KScreen output: {e}"))?;
        if c.replication_source > 0 {
            return Err("KScreen mirrors are not supported".into());
        }
        // Newer Plasma omits enabled if the output cannot be disabled.
        let active = c.enabled.unwrap_or(true);
        let rotation = match c.rotation {
            1 => Rotation::Normal,
            2 => Rotation::Left,
            4 => Rotation::Inverted,
            8 => Rotation::Right,
            _ => return Err("Unsupported KScreen rotation or reflection".into()),
        };
        let modes = c
            .modes
            .into_iter()
            .map(|m| Mode::new(m.id.name(), m.size.width, m.size.height, m.refresh_rate))
            .collect::<Result<Vec<_>, _>>()?;
        let lookup = |id: ModeId| {
            let name = id.name();
            modes.iter().find(|mode| mode.id == name)
        };
        let mode = c
            .current_mode_id
            .and_then(lookup)
            .or_else(|| {
                if active {
                    return None;
                }
                c.preferred_modes.into_iter().find_map(lookup)
            })
            .cloned();
        heads.push(Head {
            name: c.name,
            active,
            priority: if active { c.priority } else { 0 },
            x: c.pos.x,
            y: c.pos.y,
            scale: c.scale,
            rotation,
            mode,
            modes,
            can_toggle: c.enabled.is_some(),
        });
    }
    // KWin 6.8 creates fresh layouts with priorities 0..N-1. libkscreen
    // renumbers them 1..N on edits. Preserve the ordering, including on the
    // first write, and leave duplicate / non-contiguous ranks for validate().
    if heads.iter().any(|h| h.active && h.priority == 0) {
        for head in heads.iter_mut().filter(|h| h.active) {
            head.priority = head.priority.checked_add(1).ok_or("Invalid KScreen priority")?;
        }
    }
    Ok(Layout { backend: Backend::KScreen, heads, framebuffer: None, stale: Vec::new() })
}

pub(super) fn args(live: &Layout, desired: &Layout) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut active: Vec<_> = desired.active().collect();
    active.sort_by_key(|h| h.priority);

    for h in &active {
        let now = live.head(&h.name).ok_or("Output disconnected")?;
        let prefix = format!("output.{}", h.name);
        if !now.active {
            args.push(format!("{prefix}.enable"));
        }
        let mode = h.resolve(now)?;
        if !now.active || now.mode.as_ref().is_none_or(|m| m.id != mode.id) {
            args.push(format!("{prefix}.mode.{}", mode.id));
        }
        if !now.active || now.rotation != h.rotation {
            args.push(format!("{prefix}.rotation.{}", h.rotation.arg()));
        }
        if !now.active || now.scale != h.scale {
            args.push(format!("{prefix}.scale.{}", h.scale));
        }
        if !now.active || (now.x, now.y) != (h.x, h.y) {
            args.push(format!("{prefix}.position.{},{}", h.x, h.y));
        }
    }
    for h in live.active() {
        if desired.head(&h.name).is_some_and(|d| !d.active) {
            args.push(format!("output.{}.disable", h.name));
        }
    }

    // setOutputPriority renumbers its peers after each operation. First normalize
    // any newly enabled priority-zero outputs, then restore the complete ordering.
    if let Some(first) = active.iter().find(|h| live.head(&h.name).is_some_and(|o| !o.active)) {
        args.push(format!("output.{}.priority.{}", first.name, first.priority));
    }
    for h in active {
        args.push(format!("output.{}.priority.{}", h.name, h.priority));
    }
    Ok(args)
}
