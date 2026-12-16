use crate::app::CaptureDevice;
use cpal::traits::{DeviceTrait, HostTrait};
use std::collections::HashSet;
use std::fs;
use xcap::{Monitor, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareSourceOption {
    Screen {
        monitor_id: u32,
        label: String,
        width: u32,
        height: u32,
    },
    WindowOrApp {
        id: String,
        app_or_title: String,
    },
}

impl ShareSourceOption {
    pub fn display_label(&self) -> String {
        match self {
            ShareSourceOption::Screen { label, .. } => format!("Écran — {label}"),
            ShareSourceOption::WindowOrApp { app_or_title, .. } => {
                format!("Fenêtre / App — {app_or_title}")
            }
        }
    }
}

/// Détecte une caméra et les microphones connectés.
pub fn discover_connected_devices() -> Vec<CaptureDevice> {
    let mut devices = Vec::new();
    let mut found_camera = false;

    if let Ok(entries) = fs::read_dir("/sys/class/video4linux") {
        let mut camera_entries: Vec<_> = entries.flatten().collect();
        camera_entries.sort_by_key(|entry| entry.file_name());

        for entry in camera_entries {
            if found_camera {
                break;
            }

            let sys_name = entry.file_name().to_string_lossy().to_string();
            let device_path = format!("/dev/{sys_name}");

            if !std::path::Path::new(&device_path).exists() {
                continue;
            }

            let friendly_name = fs::read_to_string(entry.path().join("name"))
                .ok()
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| format!("Caméra ({sys_name})"));

            let lower_name = friendly_name.to_lowercase();
            if lower_name.contains("ir") || lower_name.contains("infrared") {
                continue;
            }

            devices.push(CaptureDevice {
                id: device_path,
                name: friendly_name,
                kind: "Caméra".to_string(),
                connected: true,
                enabled: false,
            });
            found_camera = true;
        }
    }

    let host = cpal::default_host();
    if let Ok(input_devices) = host.input_devices() {
        let mut seen_microphones = HashSet::new();

        for (index, device) in input_devices.enumerate() {
            let label = device
                .description()
                .map(|description| description.to_string())
                .unwrap_or_else(|_| format!("Microphone #{}", index + 1));

            let clean_label = label.trim().trim_end_matches(',').to_string();
            let lower_label = clean_label.to_lowercase();

            if clean_label.is_empty()
                || lower_label.contains("discard all samples")
                || lower_label.contains("generate zero samples")
                || lower_label.contains("null")
            {
                continue;
            }

            if !seen_microphones.insert(clean_label.clone()) {
                continue;
            }

            devices.push(CaptureDevice {
                id: format!("mic_{index}_{clean_label}"),
                name: clean_label,
                kind: "Micro".to_string(),
                connected: true,
                enabled: false,
            });
        }
    }

    devices
}

/// Détecte les écrans et les fenêtres visibles.
pub fn discover_share_sources() -> Vec<ShareSourceOption> {
    let mut sources = Vec::new();
    let mut seen_labels = HashSet::new();

    if let Ok(monitors) = Monitor::all() {
        for monitor in monitors {
            let raw_name = monitor.name();
            let name = if raw_name.trim().is_empty() {
                format!("Écran {}", monitor.id())
            } else {
                raw_name.trim().to_string()
            };

            let width = monitor.width();
            let height = monitor.height();
            let label = format!("{name} ({width}x{height})");

            if seen_labels.insert(format!("screen:{}", monitor.id())) {
                sources.push(ShareSourceOption::Screen {
                    monitor_id: monitor.id(),
                    label,
                    width,
                    height,
                });
            }
        }
    }

    if let Ok(windows) = Window::all() {
        for window in windows {
            if window.is_minimized() {
                continue;
            }

            let title = window.title().trim().to_string();
            let app = window.app_name().trim().to_string();

            if title.is_empty() && app.is_empty() {
                continue;
            }

            let label = if !app.is_empty() && !title.is_empty() && app != title {
                format!("{app} — {title}")
            } else if !title.is_empty() {
                title
            } else {
                app
            };

            if seen_labels.insert(format!("window:{label}")) {
                sources.push(ShareSourceOption::WindowOrApp {
                    id: window.id().to_string(),
                    app_or_title: label,
                });
            }
        }
    }

    sources
}

pub fn pick_video_file_from_computer() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Choisir un fichier vidéo à diffuser")
        .add_filter(
            "Fichiers vidéo",
            &["mp4", "mkv", "webm", "avi", "mov", "m4v"],
        )
        .add_filter("Tous les fichiers", &["*"])
        .pick_file()
        .map(|path| path.display().to_string())
}
