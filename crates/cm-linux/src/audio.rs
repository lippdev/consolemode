//! Route new playback to the selected sink. Keep the stable name in the profile
//! and journal. Numeric PipeWire node IDs are valid for only one graph snapshot.
//! Do not change card profiles, volumes or the routing of existing streams.

use std::{
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;

use super::command::run;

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

/// Called off the UI thread, after changing (or restoring) the screen layout.
/// HDMI endpoints can become available a little later than their displays.
pub fn set_default(id: &str) -> Result<(), String> {
    if !name_ok(id) {
        return Err("invalid audio sink".into());
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    let node = loop {
        let sinks = scan()?;
        if let Some(target) = find(&sinks, id)? {
            if target.sink.default {
                return Ok(());
            }
            break target.node;
        }
        if Instant::now() >= deadline {
            return Err("audio sink unavailable".into());
        }
        thread::sleep(Duration::from_millis(200));
    };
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
