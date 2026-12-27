//! A single xrandr --query --verbose probe provides rotation, transform and
//! exact mode XIDs, including two refresh rates with the same resolution.

use super::{Backend, Head, Layout, Mode, Rotation};

pub(super) fn parse(text: &str) -> Result<Layout, String> {
    let mut lines = text.lines().peekable();
    let screen = lines.next().and_then(|l| l.split_once(", current ")).and_then(|(_, tail)| tail.split(',').next());
    let (width, height) = screen.and_then(|size| size.split_once(" x ")).ok_or("Missing RandR screen size")?;
    let framebuffer = Some((number(width)?, number(height)?));
    let mut heads = Vec::new();
    let mut stale = Vec::new();
    while let Some(header) = lines.next() {
        if header.trim().is_empty() {
            continue;
        }
        let mut block = Vec::new();
        while let Some(line) = lines.next_if(|l| l.is_empty() || l.starts_with(char::is_whitespace)) {
            block.push(line.trim());
        }
        let mut tokens = header.split_ascii_whitespace();
        let name = tokens.next().ok_or("Missing RandR connector")?;
        match tokens.next() {
            Some("connected") => {}
            // An unplugged TV keeps its geometry (or the primary flag) until told
            // otherwise. Only restoration may continue from such a state.
            Some("disconnected") => {
                if header.contains('+') || header.contains(" primary") {
                    stale.push(name.to_owned());
                }
                continue;
            }
            _ => return Err("Unsupported RandR connection".into()),
        }
        let primary = tokens.clone().next() == Some("primary");
        if primary {
            tokens.next();
        }
        let geometry = tokens.next().filter(|s| !s.starts_with('('));
        let active = geometry.is_some();
        let mut extent = None;
        let mut id = None;
        let mut rotation = Rotation::Normal;
        let (mut x, mut y) = (0, 0);
        if let Some(geometry) = geometry {
            let mut parts = geometry.split('+');
            let (w, h) = parts.next().and_then(|s| s.split_once('x')).ok_or("Missing RandR geometry")?;
            extent = Some((number::<i32>(w)?, number::<i32>(h)?));
            x = number(parts.next().ok_or("Missing RandR x")?)?;
            y = number(parts.next().ok_or("Missing RandR y")?)?;
            id = tokens.next().and_then(xid);
            rotation = match tokens.next() {
                Some("normal") => Rotation::Normal,
                Some("left") => Rotation::Left,
                Some("inverted") => Rotation::Inverted,
                Some("right") => Rotation::Right,
                _ => return Err("Unknown RandR rotation".into()),
            };
            if id.is_none()
                || parts.next().is_some()
                || matches!(tokens.next(), Some("x" | "y" | "xy"))
                || header.contains(" panning ")
            {
                return Err("Unsupported RandR reflection or panning".into());
            }
            check_transform(&block)?;
        } else if primary {
            return Err("Inactive RandR primary".into());
        }
        let mut mode = None;
        let mut preferred = None;
        let mut modes = Vec::new();
        for lines in block.windows(3) {
            let (Some(h), Some(v)) = (lines[1].strip_prefix("h: width"), lines[2].strip_prefix("v: height")) else {
                continue;
            };
            let mode_id = lines[0].split_ascii_whitespace().find_map(xid).ok_or("Missing RandR mode ID")?;
            let width = number(h.split_ascii_whitespace().next().ok_or("Missing RandR width")?)?;
            let height = number(v.split_ascii_whitespace().next().ok_or("Missing RandR height")?)?;
            let hz = v
                .split_ascii_whitespace()
                .last()
                .and_then(|s| s.strip_suffix("Hz"))
                .ok_or("Missing RandR refresh rate")?;
            let m = Mode::new(mode_id.into(), width, height, number(hz)?)?;
            if id == Some(mode_id) {
                mode = Some(m.clone());
            }
            if preferred.is_none() && lines[0].contains("+preferred") {
                preferred = Some(m.clone());
            }
            modes.push(m);
        }
        if !active {
            mode = preferred;
        }
        let head = Head {
            name: name.into(),
            active,
            priority: u32::from(primary),
            x,
            y,
            scale: 1.,
            rotation,
            mode,
            modes,
            can_toggle: true,
        };
        // An active output with an unknown mode is left for validation to judge.
        if head.mode.is_some() && extent.is_some_and(|size| size != head.size()) {
            return Err("RandR geometry does not match the active mode".into());
        }
        heads.push(head);
    }
    Ok(Layout { backend: Backend::Xrandr, heads, framebuffer, stale })
}

fn number<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| "Invalid RandR number".to_owned())
}

fn xid(arg: &str) -> Option<&str> {
    let id = arg.strip_prefix('(')?.strip_suffix(')')?;
    let n = u32::from_str_radix(id.strip_prefix("0x")?, 16).ok()?;
    (n != 0).then_some(id)
}

fn check_transform(lines: &[&str]) -> Result<(), String> {
    let rows = lines.windows(3).find(|r| r[0].starts_with("Transform:")).ok_or("Missing RandR transform")?;
    let matrix = rows
        .iter()
        .flat_map(|r| r.split_ascii_whitespace())
        .skip(1)
        .map(number::<f64>)
        .collect::<Result<Vec<_>, _>>()?;
    if matrix != [1., 0., 0., 0., 1., 0., 0., 0., 1.] {
        return Err("Cannot restore a custom RandR transform".into());
    }
    Ok(())
}

pub(super) fn args(live: &Layout, desired: &Layout) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    if desired.framebuffer != live.framebuffer {
        let (w, h) = desired.framebuffer.ok_or("Missing RandR framebuffer")?;
        args.extend(["--fb".to_owned(), format!("{w}x{h}")]);
    }
    for h in desired.active() {
        let now = live.head(&h.name).ok_or("Output disconnected")?;
        if h.matches(now) {
            continue;
        }
        args.extend(["--output".to_owned(), h.name.clone()]);
        let mode = h.resolve(now)?;
        if !now.active || now.mode.as_ref().is_none_or(|m| m.id != mode.id) {
            args.extend(["--mode".to_owned(), mode.id.clone()]);
        }
        if !now.active || now.rotation != h.rotation {
            args.extend(["--rotate".to_owned(), h.rotation.arg().into()]);
        }
        if !now.active || (now.x, now.y) != (h.x, h.y) {
            args.extend(["--pos".to_owned(), format!("{}x{}", h.x, h.y)]);
        }
        if h.priority == 1 {
            args.push("--primary".into());
        }
    }
    for h in live.active() {
        if desired.head(&h.name).is_some_and(|d| !d.active) {
            args.extend(["--output".to_owned(), h.name.clone(), "--off".into()]);
        }
    }
    for name in &live.stale {
        args.extend(["--output".to_owned(), name.clone(), "--off".into()]);
    }
    if desired.active().all(|h| h.priority == 0) {
        args.push("--noprimary".into());
    }
    Ok(args)
}
