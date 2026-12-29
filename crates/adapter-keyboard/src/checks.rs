//! What `mujinactl doctor` looks at for a key-chord device.

use mujina_application::Msg;
use mujina_application::device::DeviceSelection;
use mujina_application::doctor::{Check, Finding, Severity};

use crate::profile;

/// Whether the device's companion software runs: without it, the button sends no keys.
struct DeviceButton {
    companion: &'static str,
    running: fn() -> Vec<String>,
}

impl Check for DeviceButton {
    fn id(&self) -> &'static str {
        "device button"
    }

    fn title(&self) -> Msg {
        Msg::new("Device button")
    }

    fn examine(&self) -> Finding {
        let Self { companion, running } = self;
        if running()
            .iter()
            .any(|name| name.eq_ignore_ascii_case(companion))
        {
            self.found(
                Severity::Ok,
                format!("{companion}, which sends its keys, is running"),
            )
        } else {
            self.found(
                Severity::Warning,
                format!(
                    "{companion}, which sends its keys, is not running; the button does nothing \
                     until it runs"
                ),
            )
        }
    }
}

/// None for a device whose profile names no companion software. `running` lists the file names of
/// the processes that run.
pub fn all(device: &DeviceSelection, running: fn() -> Vec<String>) -> Vec<Box<dyn Check>> {
    device
        .id
        .as_deref()
        .and_then(profile::companion_of)
        .map(|companion| Box::new(DeviceButton { companion, running }) as Box<dyn Check>)
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OWN_ID;

    fn device(id: &str) -> DeviceSelection {
        DeviceSelection {
            id: Some(id.to_string()),
            ..DeviceSelection::none()
        }
    }

    fn examined(running: fn() -> Vec<String>) -> Finding {
        let checks = all(&device("onexplayer"), running);
        assert_eq!(checks.len(), 1);
        checks[0].examine()
    }

    #[test]
    fn a_onexplayer_button_needs_onexconsole() {
        let with = examined(|| vec!["explorer.exe".into(), "onexconsole.exe".into()]);
        assert_eq!(with.severity, Severity::Ok);
        let without = examined(|| vec!["explorer.exe".into()]);
        assert_eq!(without.severity, Severity::Warning);
        assert_eq!(
            without.detail,
            "OneXConsole.exe, which sends its keys, is not running; the button does nothing \
             until it runs"
        );
    }

    #[test]
    fn a_device_without_companion_software_is_not_checked() {
        let none = || Vec::new();
        assert!(all(&DeviceSelection::none(), none).is_empty());
        assert!(all(&device(OWN_ID), none).is_empty());
    }
}
