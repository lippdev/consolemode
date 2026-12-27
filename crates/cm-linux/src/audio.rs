//! Route new playback to the selected sink. Keep the stable name in the profile
//! and journal. Numeric PipeWire node IDs are valid for only one graph snapshot.
//! Do not change card profiles, volumes or the routing of existing streams.

use std::{
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;

use super::command::run;

/// An HDMI sink can take several seconds to appear after its TV wakes up.
const SINK_WAIT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sink {
    pub id: String,
    pub label: String,
    pub default: bool,
}

#[derive(Debug)]
struct Output {
    sink: Sink,
    /// Absent for PulseAudio and pipewire-pulse, which take the name directly.
    node: Option<u32>,
}

fn name_ok(id: &str) -> bool {
    // Reject pactl pseudo-devices (@NONE@, @DEFAULT_SINK@), indexes and flags.
    !id.is_empty()
        && !id.starts_with(['-', '@'])
        && !id.chars().any(char::is_control)
        && !id.bytes().all(|b| b.is_ascii_digit())
}

fn output(id: &str, label: Option<&str>, default: &str, node: Option<u32>) -> Option<Output> {
    if !name_ok(id) {
        return None;
    }
    let label = label.filter(|s| !s.trim().is_empty()).unwrap_or(id);
    Some(Output { sink: Sink { id: id.into(), label: label.into(), default: id == default }, node })
}

fn pulse_sinks(data: &str, default: &str) -> Result<Vec<Output>, String> {
    let rows: Vec<Value> = serde_json::from_str(data).map_err(|e| format!("pactl: {e}"))?;
    Ok(rows
        .iter()
        .filter_map(|row| output(row["name"].as_str()?, row["description"].as_str(), default.trim(), None))
        .collect())
}

fn pulse() -> Result<Vec<Output>, String> {
    let data = run("pactl", &["--format=json".into(), "list".into(), "sinks".into()])?;
    pulse_sinks(&data, &run("pactl", &["get-default-sink".into()])?)
}

fn pipewire_sinks(data: &str) -> Result<Vec<Output>, String> {
    let graph: Vec<Value> = serde_json::from_str(data).map_err(|e| format!("pw-dump: {e}"))?;
    // The configured device can be offline. Capture the actual default instead.
    let default = graph
        .iter()
        .filter(|o| o["type"] == "PipeWire:Interface:Metadata" && o["props"]["metadata.name"] == "default")
        .filter_map(|o| o["metadata"].as_array())
        .flatten()
        .find(|entry| entry["subject"] == 0 && entry["key"] == "default.audio.sink")
        .and_then(|entry| entry["value"]["name"].as_str())
        .ok_or("WirePlumber: no default audio sink")?;
    Ok(graph
        .iter()
        .filter_map(|obj| {
            let props = &obj["info"]["props"];
            if obj["type"] != "PipeWire:Interface:Node" || props["media.class"] != "Audio/Sink" {
                return None;
            }
            let node = u32::try_from(obj["id"].as_u64()?).ok()?;
            let label = props["node.description"].as_str().or_else(|| props["node.nick"].as_str());
            output(props["node.name"].as_str()?, label, default, Some(node))
        })
        .collect())
}

fn scan() -> Result<Vec<Output>, String> {
    pulse().or_else(|pulse_error| {
        run("pw-dump", &[])
            .and_then(|json| pipewire_sinks(&json))
            .map_err(|pipewire_error| format!("audio: {pulse_error}, {pipewire_error}"))
    })
}

pub fn outputs() -> Result<Vec<Sink>, String> {
    Ok(scan()?.into_iter().map(|device| device.sink).collect())
}

fn find<'a>(sinks: &'a [Output], id: &str) -> Result<Option<&'a Output>, String> {
    let mut matches = sinks.iter().filter(|device| device.sink.id == id);
    let first = matches.next();
    if matches.next().is_some() {
        return Err("ambiguous audio sink".into());
    }
    Ok(first)
}

fn default_name(sinks: &[Output]) -> Result<Option<&str>, String> {
    let mut defaults = sinks.iter().filter(|device| device.sink.default);
    let first = defaults.next();
    if defaults.next().is_some() {
        return Err("ambiguous default audio sink".into());
    }
    Ok(first.map(|device| device.sink.id.as_str()))
}

pub(crate) fn current_default() -> Result<Option<String>, String> {
    Ok(default_name(&scan()?)?.map(str::to_owned))
}

/// Lets recovery tell a removed device from a sound server it cannot reach.
pub(crate) fn exists(id: &str) -> Result<bool, String> {
    Ok(scan()?.iter().any(|device| device.sink.id == id))
}

/// Record the actual default immediately before the first write. A requested
/// sink that is already selected does not give us ownership of the audio route.
/// `cancelled` ends the wait for a sink which has not appeared yet.
pub(crate) fn set_default_with_preflight(
    id: &str,
    before_change: impl FnOnce(Option<&str>) -> Result<(), String>,
    cancelled: impl FnMut() -> bool,
) -> Result<(), String> {
    route(id, before_change, scan, switch, cancelled).map(|_| ())
}

pub fn set_default(id: &str) -> Result<(), String> {
    set_default_with_preflight(id, |_| Ok(()), || false)
}

pub(crate) fn restore_default(id: &str, after_display: bool) -> Result<(), String> {
    if !after_display {
        return set_default(id);
    }
    settle_after_display(|| route(id, |_| Ok(()), scan, switch, || false), || thread::sleep(Duration::from_millis(350)))
}

// PipeWire may reroute playback *after* the compositor reports the desktop
// restored. Require three further stable observations before clearing the journal.
fn settle_after_display(
    mut restore: impl FnMut() -> Result<bool, String>,
    mut wait: impl FnMut(),
) -> Result<(), String> {
    restore()?;
    let mut stable = 0;
    for _ in 0..6 {
        wait();
        if restore()? {
            stable = 0;
        } else {
            stable += 1;
            if stable == 3 {
                return Ok(());
            }
        }
    }
    Err("audio routing did not settle after display restoration".into())
}

/// Probe until the sink appears, patience runs out or the user gives up.
fn await_sink(
    id: &str,
    patience: Duration,
    probe: &mut impl FnMut() -> Result<Vec<Output>, String>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Vec<Output>, String> {
    let deadline = Instant::now() + patience;
    loop {
        let sinks = probe()?;
        if find(&sinks, id)?.is_some() {
            return Ok(sinks);
        }
        if Instant::now() >= deadline {
            return Err("audio sink unavailable".into());
        }
        if cancelled() {
            return Err("audio sink wait cancelled".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// Returns true only after an actual, verified switch. HDMI endpoints may
/// become available a little later than their displays.
fn route(
    id: &str,
    before_change: impl FnOnce(Option<&str>) -> Result<(), String>,
    mut probe: impl FnMut() -> Result<Vec<Output>, String>,
    change: impl FnOnce(&str, Option<u32>) -> Result<(), String>,
    mut cancelled: impl FnMut() -> bool,
) -> Result<bool, String> {
    if !name_ok(id) {
        return Err("invalid audio sink".into());
    }
    let sinks = await_sink(id, SINK_WAIT, &mut probe, &mut cancelled)?;
    let target = find(&sinks, id)?.ok_or("audio sink unavailable")?;
    if target.sink.default {
        return Ok(false);
    }
    before_change(default_name(&sinks)?)?;
    // A journal write may take time. Resolve transient WirePlumber IDs again
    // so that a re-used ID cannot select an unrelated sink.
    let node = if target.node.is_some() {
        let fresh = probe()?;
        find(&fresh, id)?.ok_or("audio sink disappeared")?.node
    } else {
        None
    };
    change(id, node)?;
    Ok(true)
}

fn switch(id: &str, node: Option<u32>) -> Result<(), String> {
    if let Some(node) = node {
        run("wpctl", &["set-default".into(), node.to_string()])?;
    } else {
        run("pactl", &["set-default-sink".into(), id.to_owned()])?;
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let selected = if node.is_some() {
            let graph = pipewire_sinks(&run("pw-dump", &[])?)?;
            find(&graph, id)?.is_some_and(|sink| sink.sink.default)
        } else {
            run("pactl", &["get-default-sink".into()])?.trim() == id
        };
        if selected {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("audio sink switch unconfirmed".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_uses_names_not_indexes_and_keeps_idle_outputs() {
        let items = pulse_sinks(
            r#"[
            {"index":37,"name":"alsa_output.hdmi-stereo","description":"TV sala","state":"SUSPENDED"},
            {"index":11,"name":"alsa_output.analog-stereo","description":"","state":"RUNNING"}
        ]"#,
            "alsa_output.analog-stereo\n",
        )
        .unwrap();
        assert_eq!(items.len(), 2);
        assert!(!items[0].sink.default);
        assert_eq!(items[0].sink.label, "TV sala");
        assert!(items[1].sink.default);
        assert_eq!(items[1].sink.label, "alsa_output.analog-stereo");
        assert!(items.iter().all(|o| o.node.is_none()));
    }

    #[test]
    fn pipewire_resolves_current_ids_and_ignores_capture_and_offline_preferences() {
        let dump = r#"[
            {"type":"PipeWire:Interface:Metadata","props":{"metadata.name":"default"},"metadata":[
                {"subject":0,"key":"default.configured.audio.sink","value":{"name":"headphones"}},
                {"subject":0,"key":"default.audio.sink","value":{"name":"hdmi"}}]},
            {"id":42,"type":"PipeWire:Interface:Node","info":{"props":{"media.class":"Audio/Sink","node.name":"hdmi","node.description":"TV"}}},
            {"id":43,"type":"PipeWire:Interface:Node","info":{"props":{"media.class":"Audio/Source","node.name":"mic"}}}
        ]"#;
        for id in [42, 87] {
            let items = pipewire_sinks(&dump.replace("42", &id.to_string())).unwrap();
            assert_eq!(items.len(), 1);
            let device = find(&items, "hdmi").unwrap().unwrap();
            assert_eq!(device.node, Some(id));
            assert_eq!(device.sink, Sink { id: "hdmi".into(), label: "TV".into(), default: true });
        }
    }

    #[test]
    fn already_default_does_not_arm_recovery_or_issue_a_command() {
        let changed = route(
            "desktop",
            |_| panic!("unchanged sink must not be journaled"),
            || pulse_sinks(r#"[{"name":"desktop"}]"#, "desktop"),
            |_, _| panic!("unexpected audio command"),
            || panic!("a present sink needs no wait"),
        )
        .unwrap();
        assert!(!changed);
    }

    #[test]
    fn audio_preflight_persists_the_current_route_before_any_switch() {
        let probe = || pulse_sinks(r#"[{"name":"usb"},{"name":"tv"}]"#, "usb");
        let result = route(
            "tv",
            |previous| {
                assert_eq!(previous, Some("usb"));
                Err("journal unavailable".into())
            },
            probe,
            |_, _| panic!("must not change an unprotected desktop"),
            || false,
        );
        assert_eq!(result.unwrap_err(), "journal unavailable");
        let mut recorded = None;
        let changed = route(
            "tv",
            |previous| {
                recorded = previous.map(str::to_owned);
                Ok(())
            },
            probe,
            |target, node| {
                assert_eq!((target, node), ("tv", None));
                Ok(())
            },
            || false,
        )
        .unwrap();
        assert!(changed);
        assert_eq!(recorded.as_deref(), Some("usb"));
    }

    #[test]
    fn transient_node_id_is_resolved_again_after_persistence() {
        let mut nodes = [42, 87].into_iter();
        route(
            "tv",
            |old| {
                assert_eq!(old, Some("desktop"));
                Ok(())
            },
            || {
                Ok(vec![
                    output("desktop", None, "desktop", Some(12)).unwrap(),
                    output("tv", None, "desktop", nodes.next()).unwrap(),
                ])
            },
            |_, node| {
                assert_eq!(node, Some(87));
                Ok(())
            },
            || false,
        )
        .unwrap();
    }

    #[test]
    fn a_late_sink_is_awaited_until_it_appears_or_the_user_stops() {
        let sinks = |names: &str| pulse_sinks(names, "desk");
        let mut reads = 0;
        let mut late = || {
            reads += 1;
            sinks(if reads < 2 { r#"[{"name":"desk"}]"# } else { r#"[{"name":"desk"},{"name":"tv"}]"# })
        };
        let found = await_sink("tv", Duration::from_secs(60), &mut late, &mut || false).unwrap();
        assert_eq!((found.len(), reads), (2, 2));

        let mut absent = || sinks(r#"[{"name":"desk"}]"#);
        let mut checks = 0;
        let mut stop = || {
            checks += 1;
            checks == 2
        };
        let cancelled = await_sink("tv", Duration::from_secs(60), &mut absent, &mut stop).unwrap_err();
        assert_eq!((cancelled.as_str(), checks), ("audio sink wait cancelled", 2));
        let expired = await_sink("tv", Duration::ZERO, &mut absent, &mut || false).unwrap_err();
        assert_eq!(expired, "audio sink unavailable");

        let result =
            route("tv", |_| panic!("nothing to protect"), absent, |_, _| panic!("unexpected audio command"), || true);
        assert_eq!(result.unwrap_err(), "audio sink wait cancelled");
    }

    #[test]
    fn delayed_hdmi_switch_resets_the_stability_window() {
        // The first read looked correct. A later poll had to switch it back.
        let mut changes = [false, false, true, false, false, false].into_iter();
        settle_after_display(|| Ok(changes.next().unwrap()), || {}).unwrap();
        assert_eq!(changes.next(), None);
        assert!(settle_after_display(|| Ok(true), || {}).is_err());
        assert!(settle_after_display(|| Err("device disconnected".into()), || {}).is_err());
    }

    #[test]
    fn absent_or_ambiguous_devices_never_select_a_different_output() {
        for invalid in ["", "17", "@NONE@", "-s", "line\nbreak"] {
            assert!(!name_ok(invalid));
        }
        assert!(pulse_sinks("{}", "a").is_err());
        assert!(pipewire_sinks("[]").is_err());
        let items = pulse_sinks(r#"[{"name":"hdmi"},{"name":"hdmi"}]"#, "speaker").unwrap();
        assert!(find(&items, "hdmi").is_err());
        assert!(find(&items, "speaker").unwrap().is_none());
    }
}
