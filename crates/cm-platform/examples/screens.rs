//! One line per display and audio output: `cargo run -p cm-platform --example screens`
#[cfg(windows)]
fn main() {
    for d in cm_platform::displays::list_displays().unwrap_or_default() {
        println!(
            "{} | {} | active={} primary={} | {:?} | modes={} | hdr {:?}/{:?} | {}",
            d.friendly_name, d.gdi_name, d.active, d.primary,
            d.current_mode.as_ref().map(|m| format!("{}x{}@{}", m.width, m.height, m.refresh_hz)),
            d.supported_modes.len(), d.hdr_supported, d.hdr_enabled, d.stable_id
        );
    }
    for a in cm_platform::audio::settings_outputs(cm_platform::audio::list_outputs().unwrap(), "") {
        println!("audio: {} active={} default={}", a.friendly_name, a.is_active, a.is_default);
    }
}

#[cfg(target_os = "linux")]
fn main() -> Result<(), String> {
    let layout = cm_linux::display::snapshot()?;
    for screen in layout.outputs() {
        println!("{} | active={} primary={} | modes={}",
            screen.label, screen.active, screen.primary, layout.available_modes(&screen.id).len());
    }
    for sink in cm_linux::audio::outputs()? {
        println!("audio: {} default={}", sink.label, sink.default);
    }
    Ok(())
}
