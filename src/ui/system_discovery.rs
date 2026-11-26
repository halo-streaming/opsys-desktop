use crate::app::CaptureDevice;
use cpal::traits::{DeviceTrait, HostTrait};
use std::collections::HashSet;
use std::fs;
use xcap::{Monitor, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareSourceOption {
    Screen { id: String, label: String },
    WindowOrApp { id: String, app_or_title: String },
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

/// Détecte la caméra principale et les microphones connectés (rien de coché par défaut)
pub fn discover_connected_devices() -> Vec<CaptureDevice> {
    let mut devices = Vec::new();
    let mut found_camera = false;

    // 1. Caméra principale : ignore les capteurs IR et les doublons V4L2
    if let Ok(entries) = fs::read_dir("/sys/class/video4linux") {
        let mut cam_entries: Vec<_> = entries.flatten().collect();
        cam_entries.sort_by_key(|e| e.file_name());

        for entry in cam_entries {
            if found_camera {
                break;
            }
            let sys_name = entry.file_name().to_string_lossy().to_string();
            let dev_node = format!("/dev/{sys_name}");
            if !std::path::Path::new(&dev_node).exists() {
                continue;
            }

            let friendly_name = fs::read_to_string(entry.path().join("name"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("Caméra ({sys_name})"));

            let lower = friendly_name.to_lowercase();
            if lower.contains("ir") || lower.contains("infrared") {
                continue;
            }

            devices.push(CaptureDevice {
                id: dev_node,
                name: friendly_name,
                kind: "Caméra".to_string(),
                connected: true,
                enabled: false,
            });
            found_camera = true;
        }
    }

    // 2. Microphones : liste les entrées audio valides sans doublons
    let host = cpal::default_host();
    if let Ok(input_devices) = host.input_devices() {
        let mut seen_mics = HashSet::new();

        for (idx, dev) in input_devices.enumerate() {
            let label = dev
                .description()
                .map(|d| d.to_string())
                .unwrap_or_else(|_| format!("Microphone #{}", idx + 1));

            let clean = label.trim().trim_end_matches(',').to_string();
            let lower = clean.to_lowercase();

            if clean.is_empty()
                || lower.contains("discard all samples")
                || lower.contains("generate zero samples")
                || lower.contains("null")
            {
                continue;
            }

            if !seen_mics.insert(clean.clone()) {
                continue;
            }

            devices.push(CaptureDevice {
                id: format!("mic_{idx}_{clean}"),
                name: clean,
                kind: "Micro".to_string(),
                connected: true,
                enabled: false,
            });
        }
    }

    devices
}

/// Détecte tous les écrans connectés ainsi que les fenêtres et applications ouvertes
pub fn discover_share_sources() -> Vec<ShareSourceOption> {
    let mut sources = Vec::new();
    let mut seen_labels = HashSet::new();

    if let Ok(monitors) = Monitor::all() {
        for (i, mon) in monitors.into_iter().enumerate() {
            let raw_name = mon.name();
            let name = if raw_name.trim().is_empty() {
                format!("Écran {}", i + 1)
            } else {
                raw_name.trim().to_string()
            };

            let w = mon.width();
            let h = mon.height();
            let res = if w > 0 && h > 0 {
                format!(" ({w}x{h})")
            } else {
                String::new()
            };

            let label = format!("{name}{res}");
            if seen_labels.insert(format!("screen:{label}")) {
                sources.push(ShareSourceOption::Screen {
                    id: format!("monitor_{i}"),
                    label,
                });
            }
        }
    }

    if let Ok(windows) = Window::all() {
        for win in windows {
            if win.is_minimized() {
                continue;
            }
            let title = win.title().trim().to_string();
            let app = win.app_name().trim().to_string();

            if title.is_empty() && app.is_empty() {
                continue;
            }

            let combined = if !app.is_empty() && !title.is_empty() && app != title {
                format!("{app} — {title}")
            } else if !title.is_empty() {
                title
            } else {
                app
            };

            if seen_labels.insert(format!("win:{combined}")) {
                sources.push(ShareSourceOption::WindowOrApp {
                    id: win.id().to_string(),
                    app_or_title: combined,
                });
            }
        }
    }

    sources
}

/// Ouvre directement la boîte de dialogue de fichiers de l'ordinateur
pub fn pick_video_file_from_computer() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Choisir un fichier vidéo à diffuser")
        .add_filter("Fichiers vidéo", &["mp4", "mkv", "webm", "avi", "mov", "m4v"])
        .add_filter("Tous les fichiers", &["*"])
        .pick_file()
        .map(|path| path.display().to_string())
}