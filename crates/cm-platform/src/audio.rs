use windows::{
    Win32::{
        Devices::FunctionDiscovery::{PKEY_Device_DeviceDesc, PKEY_DeviceInterface_FriendlyName},
        Foundation::{PROPERTYKEY, RPC_E_CHANGED_MODE},
        Media::Audio::*,
        System::Com::{StructuredStorage::*, *},
        UI::Shell::PropertiesSystem::IPropertyStore,
    },
    core::{PWSTR, Result},
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AudioOutput {
    pub endpoint_id: String,
    pub friendly_name: String,
    /// The name-based ID used by 1.7 configs; endpoint_id remains unambiguous.
    pub friendly_id: String,
    pub is_default: bool,
    pub is_active: bool,
    pub is_disabled: bool,
}
fn display_name(endpoint: &str, adapter: &str) -> String {
    if endpoint.trim().is_empty() {
        adapter.into()
    } else if !adapter.trim().is_empty() && adapter != endpoint {
        format!("{endpoint} ({adapter})")
    } else {
        endpoint.into()
    }
}
fn friendly_id(endpoint: &str, adapter: &str) -> String {
    format!(r"{adapter}\Device\{endpoint}\Render")
}
struct Apartment(bool);
impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                CoUninitialize();
            }
        }
    }
}
unsafe fn owned_string(value: PWSTR) -> String {
    unsafe {
        let s = value.to_string().unwrap_or_default();
        CoTaskMemFree(Some(value.0.cast()));
        s
    }
}
unsafe fn property(store: &IPropertyStore, key: &PROPERTYKEY) -> String {
    unsafe {
        let Ok(mut value) = store.GetValue(key) else {
            return String::new();
        };
        let text = PropVariantToStringAlloc(&value)
            .map(|p| owned_string(p))
            .unwrap_or_default();
        let _ = PropVariantClear(&mut value);
        text
    }
}
/// Enumerate all render endpoints. The default is the console role, as in 1.7.
pub fn list_outputs() -> Result<Vec<AudioOutput>> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_MULTITHREADED);
        if init != RPC_E_CHANGED_MODE {
            init.ok()?;
        }
        let _apartment = Apartment(init.is_ok());
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let default = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()
            .and_then(|d| d.GetId().ok())
            .map(|p| owned_string(p));
        let devices = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE(DEVICE_STATEMASK_ALL))?;
        let mut outputs = vec![];
        for i in 0..devices.GetCount()? {
            let device = devices.Item(i)?;
            let id = owned_string(device.GetId()?);
            let store = device.OpenPropertyStore(STGM_READ)?;
            let endpoint = property(&store, &PKEY_Device_DeviceDesc);
            let adapter = property(&store, &PKEY_DeviceInterface_FriendlyName);
            let state = device.GetState()?;
            outputs.push(AudioOutput {
                is_default: default
                    .as_ref()
                    .is_some_and(|d| d.eq_ignore_ascii_case(&id)),
                is_active: state == DEVICE_STATE_ACTIVE,
                is_disabled: state == DEVICE_STATE_DISABLED,
                endpoint_id: id,
                friendly_name: display_name(&endpoint, &adapter),
                friendly_id: friendly_id(&endpoint, &adapter),
            });
        }
        outputs.sort_by(|a, b| {
            b.is_active
                .cmp(&a.is_active)
                .then_with(|| a.friendly_name.cmp(&b.friendly_name))
        });
        Ok(outputs)
    }
}
/// 1.7 profiles may use the adapter/name pair instead of an endpoint GUID.
pub fn selected<'a>(outputs: &'a [AudioOutput], id: &str) -> Option<&'a AudioOutput> {
    if id.is_empty() { return None; }
    outputs.iter().find(|d| d.endpoint_id.eq_ignore_ascii_case(id)).or_else(|| {
        outputs.iter().filter(|d| d.friendly_id.eq_ignore_ascii_case(id))
            .max_by_key(|d| (d.is_active, d.is_default, d.is_disabled))
    })
}

/// GPUs can keep several old endpoint IDs for one disconnected HDMI display.
/// Keep distinct live ports, and at most one offline choice per adapter/name.
pub fn settings_outputs(mut devices: Vec<AudioOutput>, saved: &str) -> Vec<AudioOutput> {
    devices.sort_by_key(|d| (!d.is_active, !d.endpoint_id.eq_ignore_ascii_case(saved), !d.is_disabled));
    let mut seen = std::collections::HashSet::new();
    devices.retain(|d| {
        let first = seen.insert(d.friendly_id.to_ascii_lowercase());
        d.is_active || first || d.endpoint_id.eq_ignore_ascii_case(saved)
    });
    devices.sort_by(|a, b| b.is_active.cmp(&a.is_active)
        .then_with(|| a.friendly_name.cmp(&b.friendly_name))
        .then_with(|| a.endpoint_id.cmp(&b.endpoint_id)));
    devices
}

pub fn active_outputs() -> Vec<AudioOutput> {
    only_active(list_outputs().unwrap_or_default())
}

fn only_active(mut devices: Vec<AudioOutput>) -> Vec<AudioOutput> {
    devices.retain(|d| d.is_active);
    devices
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_hdmi_ids_collapse_but_live_ports_remain_distinct() {
        let tv = |id: &str, active| AudioOutput {
            endpoint_id: id.into(), friendly_id: "NVIDIA/TV".into(), is_active: active, ..Default::default()
        };
        let mut list = vec![tv("old", false), tv("older", false), tv("oldest", false)];
        assert_eq!(settings_outputs(list.clone(), "").len(), 1);
        assert_eq!(settings_outputs(list.clone(), "older")[0].endpoint_id, "older");
        list.extend([tv("new", true), tv("new2", true)]);
        let quick = only_active(list.clone());
        assert_eq!(quick.len(), 2);
        assert!(quick.iter().all(|d| d.is_active));
        let live = settings_outputs(list, "");
        assert_eq!(live.len(), 2);
        assert!(live.iter().all(|d| d.is_active));
        assert!(selected(&live, "nvidia/tv").unwrap().is_active);
    }

    #[test]
    fn legacy_audio_names() {
        assert_eq!(
            display_name("Speakers", "Realtek(R) Audio"),
            "Speakers (Realtek(R) Audio)"
        );
        assert_eq!(display_name("", "Adapter"), "Adapter");
        assert_eq!(display_name("Speakers", ""), "Speakers");
        assert_eq!(display_name("Same", "Same"), "Same");
        assert_eq!(
            friendly_id("Speakers", "Realtek(R) Audio"),
            r"Realtek(R) Audio\Device\Speakers\Render"
        );
    }
}
