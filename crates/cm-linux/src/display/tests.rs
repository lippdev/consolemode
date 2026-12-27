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
    let game = desktop.for_game("HDMI-A-1", true, "").unwrap();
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
    for arg in [
        "output.DP-1.enable",
        "output.DP-1.mode.13",
        "output.DP-1.rotation.left",
        "output.DP-1.scale.1.25",
        "output.HDMI-A-1.position.1152,0",
        "output.HDMI-A-1.priority.2",
    ] {
        assert!(args.iter().any(|s| s == arg), "{args:?}");
    }
    assert!(!args.iter().any(|s| s.contains(".hdr") || s.contains(".vrr")));
    let mut writes = 0;
    live.transition(&saved, &mut |program, args| {
        assert_eq!(program, "kscreen-doctor");
        if args == ["-j"] {
            return Ok(PLASMA.into());
        }
        writes += 1;
        Ok(String::new())
    })
    .unwrap();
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
    desktop
        .apply_with(
            "HDMI-A-1",
            true,
            "",
            || {
                assert!(!journaled.replace(true));
                Ok(())
            },
            &mut |_, args| {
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
            },
        )
        .unwrap();
    assert_eq!(changes.len(), 2);
    assert!(changes[0].contains(&"output.HDMI-A-1.enable".to_owned()));
    assert!(changes[0].contains(&"output.HDMI-A-1.position.1152,0".to_owned()));
    assert!(changes[0].contains(&"output.HDMI-A-1.mode.5".to_owned()));
    assert!(!changes[0].iter().any(|s| s.ends_with(".disable")));
    assert!(changes[1].contains(&"output.DP-1.disable".to_owned()));

    // Driver silently ignored the enable request. Never send the second command.
    let mut writes = 0;
    assert!(
        desktop
            .apply_with("HDMI-A-1", true, "", || Ok(()), &mut |_, args| {
                if args == ["-j"] {
                    return Ok(off.to_string());
                }
                writes += 1;
                assert!(!args.iter().any(|a| a.ends_with(".disable")));
                Ok(String::new())
            })
            .is_err()
    );
    assert_eq!(writes, 1);
}

#[test]
fn plasma_rejects_stale_or_unsupported_changes_without_sending_commands() {
    let original = read(Backend::KScreen, PLASMA).unwrap();
    let mut changed = plasma();
    changed["outputs"][0]["currentModeId"] = "2".into();
    assert!(
        original
            .apply_with("HDMI-A-1", true, "", || panic!("stale layout"), &mut |_, args| {
                assert_eq!(args, ["-j"]);
                Ok(changed.to_string())
            })
            .is_err()
    );
    let mut virtual_screen = plasma();
    virtual_screen["outputs"][0].as_object_mut().unwrap().remove("enabled");
    let virtual_screen = read(Backend::KScreen, &virtual_screen.to_string()).unwrap();
    assert!(virtual_screen.args(&virtual_screen.for_game("HDMI-A-1", true, "").unwrap()).is_err());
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
    desktop.apply_with("DP-1", false, "", || panic!("unchanged layout"), &mut probe_only).unwrap();
    assert_eq!(reads.get(), 1);
    let failure = desktop.apply_with(
        "HDMI-A-1",
        true,
        "",
        || {
            assert_eq!(reads.get(), 2, "validate before persisting");
            Err("journal unavailable".to_string())
        },
        &mut probe_only,
    );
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
    let game = live.for_game("DP-1", true, "").unwrap();
    assert!(game.transition(&persisted(&desktop), &mut |_, _| panic!("ambiguous mode")).is_err());
}

#[test]
fn plasma_priority_only_keeps_enabled_displays_and_does_not_reset_mode() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    let game = desktop.for_game("HDMI-A-1", false, "").unwrap();
    assert_eq!(desktop.args(&game).unwrap(), ["output.HDMI-A-1.priority.1", "output.DP-1.priority.2"]);
    assert_eq!(game.args(&persisted(&desktop)).unwrap(), ["output.DP-1.priority.1", "output.HDMI-A-1.priority.2"]);
    desktop.transition(&persisted(&desktop), &mut |_, _| panic!("already restored")).unwrap();
}

#[test]
fn timing_choices_preserve_precision_and_hide_unknown_or_ambiguous_modes() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    assert_eq!(
        desktop.available_modes("HDMI-A-1"),
        vec![
            ("3840x2160@119.88".to_string(), "3840 × 2160 · 119.88 Hz".to_string()),
            ("3840x2160@59.94".to_string(), "3840 × 2160 · 59.94 Hz".to_string()),
        ]
    );
    assert_eq!(desktop.available_modes("DP-1")[0].0, "2560x1440@164.998");
    assert_eq!(desktop.available_modes("DP-1")[1].0, "2560x1440@60");
    assert!(desktop.available_modes("DP-2").is_empty());
    let mut duplicate = plasma();
    let mut extra = duplicate["outputs"][1]["modes"][0].clone();
    extra["id"] = "6".into();
    duplicate["outputs"][1]["modes"].as_array_mut().unwrap().push(extra);
    let screen = read(Backend::KScreen, &duplicate.to_string()).unwrap();
    assert_eq!(screen.available_modes("HDMI-A-1").len(), 1);
    assert!(screen.for_game("HDMI-A-1", true, "3840x2160@59.94").is_err());
    assert!(
        desktop
            .apply_with("HDMI-A-1", true, "3840x2160@59.94", || panic!("ambiguous"), &mut |_, args| {
                assert_eq!(args, ["-j"]);
                Ok(duplicate.to_string())
            })
            .is_err()
    );

    let virtual_screen = read(Backend::Xrandr, &X11.replace("59.94Hz", "0.00Hz")).unwrap();
    assert_eq!(virtual_screen.available_modes("HDMI-1").len(), 1);
    assert!(virtual_screen.for_game("HDMI-1", true, "1920x1080@0").is_err());
    assert!(virtual_screen.for_game("HDMI-1", true, "").is_ok());
}

#[test]
fn restoration_preserves_the_original_native_id_when_timings_are_identical() {
    let mut data = plasma();
    let mut alternate = data["outputs"][1]["modes"][1].clone();
    alternate["id"] = "8".into();
    data["outputs"][1]["modes"].as_array_mut().unwrap().push(alternate);
    let saved = persisted(&read(Backend::KScreen, &data.to_string()).unwrap());
    data["outputs"][1]["currentModeId"] = "8".into();
    let live = read(Backend::KScreen, &data.to_string()).unwrap();
    assert!(!saved.matches(&live));
    assert!(live.args(&saved).unwrap().iter().any(|arg| arg == "output.HDMI-A-1.mode.5"));
}

#[test]
fn only_a_known_exclusive_mode_can_reach_the_display_command() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    for (exclusive, key) in [
        (false, "3840x2160@59.94"),
        (true, "3840x2160@60"),
        (true, "3840x2160@59.940"),
        (true, "4"),
        (true, "3840x2160@59.94.output.DP-1.disable"),
        (true, "--primary"),
    ] {
        assert!(
            desktop
                .apply_with("HDMI-A-1", exclusive, key, || panic!("cannot persist invalid mode"), &mut |_, _| panic!(
                    "no commands for invalid mode"
                ))
                .is_err()
        );
    }
}

#[test]
fn plasma_rechecks_timing_after_confirmation_and_restores_actual_original_rate() {
    let desktop = read(Backend::KScreen, PLASMA).unwrap();
    let key = "3840x2160@59.94";
    let mut before = plasma();
    // The compositor reissued its IDs since the initial capture.
    before["outputs"][1]["modes"][0]["id"] = "17".into();
    let mut applied = before.clone();
    applied["outputs"][0]["enabled"] = false.into();
    applied["outputs"][1]["currentModeId"] = "17".into();
    applied["outputs"][1]["pos"]["x"] = 0.into();
    applied["outputs"][1]["priority"] = 0.into();
    let mut written = false;
    desktop
        .apply_with("HDMI-A-1", true, key, || Ok(()), &mut |_, args| {
            if args == ["-j"] {
                return Ok(if written { applied.to_string() } else { before.to_string() });
            }
            assert!(args.iter().any(|s| s == "output.HDMI-A-1.mode.17"));
            assert!(!args.iter().any(|s| s.contains(key)));
            written = true;
            Ok(String::new())
        })
        .unwrap();
    assert!(written);
    let verify = |data: &serde_json::Value| {
        desktop.verify_with("HDMI-A-1", true, key, &mut |_, args| {
            assert_eq!(args, ["-j"]);
            Ok(data.to_string())
        })
    };
    verify(&applied).unwrap();
    let mut drift = applied.clone();
    drift["outputs"][1]["currentModeId"] = "5".into();
    assert!(verify(&drift).is_err());
    assert!(verify(&before).is_err());
    let game = read(Backend::KScreen, &applied.to_string()).unwrap();
    let back = game.args(&persisted(&desktop)).unwrap();
    assert!(back.iter().any(|a| a == "output.HDMI-A-1.mode.5"));
    assert!(back.iter().any(|a| a == "output.HDMI-A-1.position.1152,0"));
}

#[test]
fn xrandr_exclusive_resolution_updates_framebuffer_and_restores_nonpreferred_mode() {
    let data = X11.replace(
        "HDMI-2 disconnected",
        concat!(
            "  1280x720 (0x53) 148.500MHz +HSync +VSync\n",
            "        h: width 1280 start 1390 end 1430 total 1650 skew 0 clock 90.00KHz\n",
            "        v: height 720 start 725 end 730 total 750 clock 120.00Hz\n",
            "HDMI-2 disconnected",
        ),
    );
    let desktop = read(Backend::Xrandr, &data).unwrap();
    let game = desktop.for_game("HDMI-1", true, "1280x720@120").unwrap();
    let apply = desktop.args(&game).unwrap();
    assert!(apply.windows(2).any(|p| p == ["--fb", "1280x720"]));
    assert!(apply.windows(2).any(|p| p == ["--mode", "0x53"]));
    let back = game.args(&persisted(&desktop)).unwrap();
    assert!(back.windows(2).any(|p| p == ["--fb", "3000x1920"]));
    assert!(back.windows(2).any(|p| p == ["--mode", "0x52"]));
    assert!(!back.iter().any(|s| s == "0x51"));
    let sixty = desktop.for_game("HDMI-1", true, "1920x1080@60").unwrap();
    assert!(desktop.args(&sixty).unwrap().windows(2).any(|p| p == ["--mode", "0x51"]));
}

#[test]
fn xrandr_restores_xids_geometry_rotation_and_implicit_primary() {
    let desktop = read(Backend::Xrandr, X11).unwrap();
    assert_eq!(desktop.outputs().len(), 2);
    assert!(desktop.outputs()[1].label.contains("59.94 Hz"));
    let game = desktop.for_game("DP-1", true, "").unwrap();
    let args = desktop.args(&game).unwrap();
    assert_eq!(args, ["--fb", "1080x1920", "--output", "HDMI-1", "--off"]);
    let back = game.args(&persisted(&desktop)).unwrap();
    assert_eq!(
        back,
        ["--fb", "3000x1920", "--output", "HDMI-1", "--mode", "0x52", "--rotate", "normal", "--pos", "1080x0"]
    );

    let no_primary = read(Backend::Xrandr, &X11.replace(" connected primary ", " connected ")).unwrap();
    let game = no_primary.for_game("HDMI-1", true, "").unwrap();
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

/// Runs a restore against a scripted server: `live` until the first write, then `after`.
fn restore(saved: &Layout, live: &str, after: &str) -> (Result<(), String>, Vec<Vec<String>>) {
    let mut writes = Vec::new();
    let result = persisted(saved).restore_with(&mut |_, args| {
        if args == ["-j"] || args == ["--query", "--verbose"] {
            return Ok(if writes.is_empty() { live } else { after }.to_owned());
        }
        writes.push(args.to_vec());
        Ok(String::new())
    });
    (result, writes)
}

// The monitor as xrandr reports it while switched off.
fn desk_off(layout: &str) -> String {
    layout.replace("DP-1 connected primary 1080x1920+0+0 (0x50) left (", "DP-1 connected (")
}

#[test]
fn xrandr_turns_off_an_unplugged_tv_and_restores_with_every_output_dark() {
    let live = desk_off(X11)
        .replace("HDMI-1 connected 1920x1080+1080+0", "HDMI-1 disconnected primary 1920x1080+0+0")
        .replace("current 3000 x 1920", "current 1920 x 1080");
    let unplugged = X11.replace("HDMI-1 connected 1920x1080+1080+0 (0x52) normal (", "HDMI-1 disconnected (");
    // Never save or switch away from such a desktop.
    assert!(read(Backend::Xrandr, &live).is_err());

    // The TV was off before the session: nothing remains to wait for.
    let desk = X11
        .replace("HDMI-1 connected 1920x1080+1080+0 (0x52) normal (", "HDMI-1 connected (")
        .replace("current 3000 x 1920", "current 1080 x 1920");
    let saved = read(Backend::Xrandr, &desk).unwrap();
    let back = unplugged.replace("current 3000 x 1920", "current 1080 x 1920");
    let (result, writes) = restore(&saved, &live, &back);
    result.unwrap();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].windows(3).any(|a| a == ["--output", "HDMI-1", "--off"]), "{writes:?}");
    assert!(writes[0].windows(3).any(|a| a == ["--output", "DP-1", "--mode"]), "{writes:?}");

    // The TV was part of the desktop: restore the monitor now and keep waiting.
    let saved = read(Backend::Xrandr, X11).unwrap();
    let (result, writes) = restore(&saved, &live, &unplugged);
    assert_eq!(result.unwrap_err(), "Reconnect HDMI-1");
    assert_eq!(writes.len(), 1);
    assert!(writes[0].windows(3).any(|a| a == ["--output", "HDMI-1", "--off"]), "{writes:?}");

    // A lingering primary flag without geometry is cleared as well.
    let flagged = unplugged
        .replace(" connected primary ", " connected ")
        .replace("HDMI-1 disconnected (", "HDMI-1 disconnected primary (");
    let (_, writes) = restore(&saved, &flagged, &unplugged);
    assert!(writes[0].windows(3).any(|a| a == ["--output", "HDMI-1", "--off"]), "{writes:?}");
    assert!(writes[0].contains(&"--primary".to_owned()));
}

#[test]
fn xrandr_restores_a_desktop_when_no_output_is_lit() {
    let dark = desk_off(X11).replace("HDMI-1 connected 1920x1080+1080+0 (0x52) normal (", "HDMI-1 connected (");
    let (result, writes) = restore(&read(Backend::Xrandr, X11).unwrap(), &dark, X11);
    result.unwrap();
    assert_eq!(writes.len(), 1);
    for output in ["DP-1", "HDMI-1"] {
        assert!(writes[0].windows(2).any(|a| a == ["--output", output]), "{writes:?}");
    }
}

#[test]
fn a_missing_monitor_does_not_keep_the_others_dark() {
    let saved = read(Backend::KScreen, PLASMA).unwrap();
    let mut alone = plasma();
    alone["outputs"].as_array_mut().unwrap().remove(1);
    let mut dark = alone.clone();
    dark["outputs"][0]["enabled"] = false.into();
    dark["outputs"][0]["priority"] = 0.into();
    let (result, writes) = restore(&saved, &dark.to_string(), &alone.to_string());
    assert_eq!(result.unwrap_err(), "Reconnect HDMI-A-1");
    assert_eq!(writes.len(), 1);
    assert!(writes[0].contains(&"output.DP-1.enable".to_owned()));
    assert!(!writes[0].iter().any(|a| a.contains("HDMI")));
    // A retry has nothing left to change until the TV returns.
    let (result, writes) = restore(&saved, &alone.to_string(), "");
    assert_eq!(result.unwrap_err(), "Reconnect HDMI-A-1");
    assert!(writes.is_empty());

    // The remaining output counts as restored at the origin and as the primary.
    let mut tv = plasma();
    tv["outputs"].as_array_mut().unwrap().remove(0);
    tv["outputs"][0]["pos"]["x"] = 0.into();
    tv["outputs"][0]["priority"] = 1.into();
    let (result, writes) = restore(&saved, &tv.to_string(), "");
    assert_eq!(result.unwrap_err(), "Reconnect DP-1");
    assert!(writes.is_empty());

    // Never turn off the only lit screen when no saved monitor can replace it.
    let mut desk = plasma();
    desk["outputs"][1]["enabled"] = false.into();
    desk["outputs"][1]["priority"] = 0.into();
    let desk = read(Backend::KScreen, &desk.to_string()).unwrap();
    let (result, writes) = restore(&desk, &tv.to_string(), "");
    assert_eq!(result.unwrap_err(), "Reconnect DP-1");
    assert!(writes.is_empty());
}

#[test]
fn a_tv_in_standby_without_its_saved_mode_waits_alone() {
    let saved = read(Backend::KScreen, PLASMA).unwrap();
    let mut standby = plasma();
    standby["outputs"][0]["enabled"] = false.into();
    standby["outputs"][0]["priority"] = 0.into();
    standby["outputs"][1]["currentModeId"] = "4".into();
    standby["outputs"][1]["modes"].as_array_mut().unwrap().remove(1);
    standby["outputs"][1]["priority"] = 1.into();
    let mut back = standby.clone();
    back["outputs"][0]["enabled"] = true.into();
    back["outputs"][0]["priority"] = 1.into();
    back["outputs"][1]["priority"] = 2.into();
    let (result, writes) = restore(&saved, &standby.to_string(), &back.to_string());
    assert_eq!(result.unwrap_err(), "Reconnect HDMI-A-1");
    assert_eq!(writes.len(), 1);
    assert!(writes[0].contains(&"output.DP-1.enable".to_owned()));
    assert!(!writes[0].iter().any(|a| a.contains("HDMI")));
}

#[test]
fn a_newly_plugged_monitor_neither_blocks_restoration_nor_gets_touched() {
    let saved = read(Backend::KScreen, PLASMA).unwrap();
    let mut newcomer = plasma()["outputs"][1].clone();
    newcomer["name"] = "DP-3".into();
    newcomer["pos"]["x"] = 1920.into();
    newcomer["priority"] = 2.into();
    let mut game = plasma();
    game["outputs"][0]["enabled"] = false.into();
    game["outputs"][0]["priority"] = 0.into();
    game["outputs"][1]["pos"]["x"] = 0.into();
    game["outputs"][1]["priority"] = 1.into();
    game["outputs"].as_array_mut().unwrap().push(newcomer.clone());
    let mut back = plasma();
    newcomer["priority"] = 3.into();
    back["outputs"].as_array_mut().unwrap().push(newcomer);
    let (result, writes) = restore(&saved, &game.to_string(), &back.to_string());
    result.unwrap();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].contains(&"output.DP-1.enable".to_owned()));
    assert!(!writes[0].iter().any(|a| a.contains("DP-3")), "{writes:?}");
}

#[test]
fn xrandr_keeps_room_for_a_newly_plugged_monitor() {
    let newcomer = concat!(
        "DP-2 connected 1920x1080+1920+0 (0x52) normal (normal left inverted right x axis y axis) 600mm x 340mm\n",
        "    Transform: 1.000000 0.000000 0.000000\n",
        "               0.000000 1.000000 0.000000\n",
        "               0.000000 0.000000 1.000000\n",
        "  1920x1080 (0x52) 148.352MHz +HSync +VSync *current\n",
        "        h: width  1920 start 2008 end 2052 total 2200 skew 0 clock 67.43KHz\n",
        "        v: height 1080 start 1084 end 1089 total 1125        clock 59.94Hz\n",
        "HDMI-2 disconnected",
    );
    let plugged = X11.replace("HDMI-2 disconnected", newcomer);
    let game = desk_off(&plugged)
        .replace("HDMI-1 connected 1920x1080+1080+0", "HDMI-1 connected primary 1920x1080+0+0")
        .replace("current 3000 x 1920", "current 3840 x 1080");
    let back = plugged.replace("current 3000 x 1920", "current 3840 x 1920");
    let (result, writes) = restore(&read(Backend::Xrandr, X11).unwrap(), &game, &back);
    result.unwrap();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].windows(2).any(|a| a == ["--fb", "3840x1920"]), "{writes:?}");
    assert!(!writes[0].contains(&"DP-2".to_owned()));
}
