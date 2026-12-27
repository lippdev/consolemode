use super::*;

const PLASMA: &str = include_str!("../../tests/displays/plasma.json");
const X11: &str = include_str!("../../tests/displays/x11.txt");

fn plasma() -> serde_json::Value {
    serde_json::from_str(PLASMA).unwrap()
}

fn read(backend: Backend, text: &str) -> Result<Layout, String> {
    backend.read(&mut |_, _| Ok(text.to_owned()))
}

fn persisted(layout: &Layout) -> Layout {
    serde_json::from_str(&serde_json::to_string(layout).unwrap()).unwrap()
}

#[test]
fn never_switches_xwayland_or_unidentified_sessions() {
    assert_eq!(Backend::detect("wayland", "Plasma:KDE", true, true), Ok(Backend::KScreen));
    assert_eq!(Backend::detect("x11", "KDE", false, true), Ok(Backend::Xrandr));
    for (session, desktop, wayland, x11) in [
        ("wayland", "GNOME", true, true),
        ("wayland", "KDE", false, true),
        ("tty", "", false, true),
        ("", "", true, true),
        ("", "", false, false),
    ] {
        assert!(Backend::detect(session, desktop, wayland, x11).is_err());
    }
    assert!(read(Backend::Xrandr, &X11.replace("DP-1", "XWAYLAND0")).is_err());
}

#[test]
fn plasma_preserves_rotated_fractional_layout_and_refresh_after_a_crash() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    assert_eq!(desktop.outputs().len(), 2);
    assert!(desktop.outputs()[0].primary);
    assert!(desktop.outputs()[1].label.contains("119.88 Hz"));
    let game = desktop.for_game("HDMI-A-1", true).unwrap();
    let apply = desktop.args(&game).unwrap();
    assert_eq!(apply, ["output.HDMI-A-1.position.0,0", "output.DP-1.disable", "output.HDMI-A-1.priority.1"]);
    let mut after = plasma();
    after["outputs"][0]["enabled"] = false.into();
    after["outputs"][0]["priority"] = 0.into();
    after["outputs"][0]["scale"] = 1.into();
    after["outputs"][0]["rotation"] = 1.into();
    // On reconnect ID 1 has been reused by the 60 Hz mode.
    after["outputs"][0]["modes"][0]["id"] = "13".into();
    after["outputs"][0]["modes"][1]["id"] = "1".into();
    after["outputs"][1]["priority"] = 1.into();
    after["outputs"][1]["pos"]["x"] = 0.into();
    let live = read(Backend::KScreen, &after.to_string()).unwrap();
    assert!(game.matches(&live));
    let saved = persisted(&desktop);
    let args = live.args(&saved).unwrap();
    for arg in ["output.DP-1.enable", "output.DP-1.mode.13", "output.DP-1.rotation.left",
                "output.DP-1.scale.1.25", "output.HDMI-A-1.position.1152,0", "output.HDMI-A-1.priority.2"] {
        assert!(args.iter().any(|s| s == arg), "{args:?}");
    }
    assert!(!args.iter().any(|s| s.contains(".hdr") || s.contains(".vrr")));
    let mut writes = 0;
    live.transition(&saved, &mut |program, args| {
        assert_eq!(program, "kscreen-doctor");
        if args == ["-j"] { return Ok(PLASMA.into()); }
        writes += 1;
        Ok(String::new())
    }).unwrap();
    assert_eq!(writes, 1);
}

#[test]
fn enabling_a_sleeping_tv_requires_verified_extension_before_disabling_the_desktop() {
    let mut off = plasma();
    off["outputs"][1]["enabled"] = false.into();
    off["outputs"][1]["priority"] = 0.into();
    off["outputs"][1]["currentModeId"] = "".into();
    off["outputs"][1]["preferredModes"] = serde_json::json!(["5"]);
    let desktop = read(Backend::KScreen, &off.to_string()).unwrap();
    let mut exclusive = plasma();
    exclusive["outputs"][0]["enabled"] = false.into();
    exclusive["outputs"][1]["pos"]["x"] = 0.into();
    exclusive["outputs"][1]["priority"] = 1.into();

    let mut changes = Vec::new();
    let journaled = std::cell::Cell::new(false);
    desktop.apply_with("HDMI-A-1", true, || {
        assert!(!journaled.replace(true));
        Ok(())
    }, &mut |_, args| {
        if args == ["-j"] {
            return Ok(match changes.len() {
                0 => off.to_string(),
                1 => PLASMA.to_owned(),
                _ => exclusive.to_string(),
            });
        }
        assert!(journaled.get(), "cannot change displays before persisting");
        changes.push(args.to_vec());
        Ok(String::new())
    }).unwrap();
    assert_eq!(changes.len(), 2);
    assert!(changes[0].contains(&"output.HDMI-A-1.enable".to_owned()));
    assert!(changes[0].contains(&"output.HDMI-A-1.position.1152,0".to_owned()));
    assert!(changes[0].contains(&"output.HDMI-A-1.mode.5".to_owned()));
    assert!(!changes[0].iter().any(|s| s.ends_with(".disable")));
    assert!(changes[1].contains(&"output.DP-1.disable".to_owned()));

    // Driver silently ignored the enable request. Never send the second command.
    let mut writes = 0;
    assert!(desktop.apply_with("HDMI-A-1", true, || Ok(()), &mut |_, args| {
        if args == ["-j"] { return Ok(off.to_string()); }
        writes += 1;
        assert!(!args.iter().any(|a| a.ends_with(".disable")));
        Ok(String::new())
    }).is_err());
    assert_eq!(writes, 1);
}

#[test]
fn plasma_rejects_stale_or_unsupported_changes_without_sending_commands() {
    let original = read(Backend::KScreen, PLASMA).unwrap();
    let mut changed = plasma();
    changed["outputs"][0]["currentModeId"] = "2".into();
    assert!(original.apply_with("HDMI-A-1", true, || panic!("stale layout"), &mut |_, args| {
        assert_eq!(args, ["-j"]);
        Ok(changed.to_string())
    }).is_err());
    let mut virtual_screen = plasma();
    virtual_screen["outputs"][0].as_object_mut().unwrap().remove("enabled");
    let virtual_screen = read(Backend::KScreen, &virtual_screen.to_string()).unwrap();
    assert!(virtual_screen.args(&virtual_screen.for_game("HDMI-A-1", true).unwrap()).is_err());
    let mut missing = plasma();
    missing["outputs"].as_array_mut().unwrap().remove(1);
    let missing = read(Backend::KScreen, &missing.to_string()).unwrap();
    assert!(missing.transition(&original, &mut |_, _| panic!("must not change the desktop")).is_err());
    assert!(original.transition(&missing, &mut |_, _| panic!("must not hide a new display")).is_err());
    for (field, value) in [
        ("name", serde_json::json!("DP-1.disable")),
        ("name", serde_json::json!("--help")),
        ("name", serde_json::json!("activeOutput")),
        ("currentModeId", serde_json::json!("404")),
        ("replicationSource", serde_json::json!(2)),
        ("scale", serde_json::json!(0)),
        ("rotation", serde_json::json!(64)),
        ("priority", serde_json::json!(2)),
    ] {
        let mut bad = plasma();
        bad["outputs"][0][field] = value;
        assert!(read(Backend::KScreen, &bad.to_string()).is_err(), "{field}");
    }
}

#[test]
fn preflight_skips_unchanged_layouts_and_aborts_on_journal_failure() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    let reads = std::cell::Cell::new(0);
    let mut probe_only = |_: &str, args: &[String]| {
        assert_eq!(args, ["-j"], "no display changes allowed");
        reads.set(reads.get() + 1);
        Ok(PLASMA.to_owned())
    };
    desktop.apply_with("DP-1", false, || panic!("unchanged layout"), &mut probe_only).unwrap();
    assert_eq!(reads.get(), 1);
    let failure = desktop.apply_with("HDMI-A-1", true, || {
        assert_eq!(reads.get(), 2, "validate before persisting");
        Err("journal unavailable".to_string())
    }, &mut probe_only);
    assert_eq!(failure.unwrap_err(), "journal unavailable");
}

#[test]
fn plasma_resolves_numeric_mode_ids_and_refuses_ambiguous_replacements() {
    let mut screen = plasma();
    screen["outputs"][1]["currentModeId"] = 5.into();
    screen["outputs"][1]["modes"][1]["id"] = 5.into();
    let desktop = read(Backend::KScreen, &screen.to_string()).unwrap();
    assert!(desktop.outputs()[1].label.contains("119.88 Hz"));

    // Without the original ID we may substitute a single exact match only.
    screen["outputs"][1]["currentModeId"] = 8.into();
    screen["outputs"][1]["modes"][1]["id"] = 8.into();
    let mut alternative = screen["outputs"][1]["modes"][1].clone();
    alternative["id"] = 9.into();
    screen["outputs"][1]["modes"].as_array_mut().unwrap().push(alternative);
    let live = read(Backend::KScreen, &screen.to_string()).unwrap();
    let game = live.for_game("DP-1", true).unwrap();
    assert!(game.transition(&persisted(&desktop), &mut |_, _| panic!("ambiguous mode")).is_err());
}

#[test]
fn plasma_priority_only_keeps_enabled_displays_and_does_not_reset_mode() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    let game = desktop.for_game("HDMI-A-1", false).unwrap();
    assert_eq!(desktop.args(&game).unwrap(), ["output.HDMI-A-1.priority.1", "output.DP-1.priority.2"]);
    assert_eq!(game.args(&persisted(&desktop)).unwrap(), ["output.DP-1.priority.1", "output.HDMI-A-1.priority.2"]);
    desktop.transition(&persisted(&desktop), &mut |_, _| panic!("already restored")).unwrap();
}

#[test]
fn xrandr_restores_xids_geometry_rotation_and_implicit_primary() {
    let desktop = read(Backend::Xrandr, X11).unwrap();
    assert_eq!(desktop.outputs().len(), 2);
    assert!(desktop.outputs()[1].label.contains("59.94 Hz"));
    let game = desktop.for_game("DP-1", true).unwrap();
    let args = desktop.args(&game).unwrap();
    assert_eq!(args, ["--fb", "1080x1920", "--output", "HDMI-1", "--off"]);
    let back = game.args(&persisted(&desktop)).unwrap();
    assert_eq!(back, ["--fb", "3000x1920", "--output", "HDMI-1", "--mode", "0x52", "--rotate", "normal", "--pos", "1080x0"]);

    let no_primary = read(Backend::Xrandr, &X11.replace(" connected primary ", " connected ")).unwrap();
    let game = no_primary.for_game("HDMI-1", true).unwrap();
    let back = game.args(&persisted(&no_primary)).unwrap();
    assert!(back.windows(2).any(|p| p == ["--rotate", "left"]));
    assert!(back.windows(2).any(|p| p == ["--pos", "1080x0"]));
    assert!(back.contains(&"--noprimary".to_owned()));
    assert!(!back.contains(&"--primary".to_owned()));
}

#[test]
fn xrandr_refuses_panning_transforms_and_reflections_before_launch() {
    for bad in [
        X11.replacen("1.000000", "1.500000", 1),
        X11.replace("510mm", "panning 1080x2000+0+0 510mm"),
        X11.replace("left (normal", "left x (normal"),
        X11.replace(" (0x52) normal", " (0x999) normal"),
        X11.replace("Transform:", "Missing:"),
        X11.replace("1080x1920+0+0", "1920x1080+0+0"),
        X11.replace("1920x1080+1080+0", "1920x1080+0+0"),
    ] {
        assert!(read(Backend::Xrandr, &bad).is_err());
    }
}
