use crate::models::{
    BackendEvent, ChatMessage, StreamSourceKind, StreamVisibility, TrackId, UiCommand, VideoTrack,
};
use crate::ui;
use eframe::egui;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};
use tokio::sync::watch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareTargetKind {
    EntireScreen,
    WindowOrApp,
    Game,
}

#[derive(Clone, Debug)]
pub struct CaptureDevice {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub connected: bool,
    pub enabled: bool,
}

pub enum Screen {
    Home,
    ViewerSetup {
        ticket_input: String,
        viewer_name_hint: String,
        connecting: bool,
        connection_status: String,
        chat_unavailable_reason: Option<String>,
        error_popup: Option<String>,
    },
    ViewerLive {
        selected_track: Option<TrackId>,
        tracks: HashMap<TrackId, VideoTrack>,
        textures: HashMap<TrackId, egui::TextureHandle>,
        chat: Vec<ChatMessage>,
        chat_draft: String,
        chat_unavailable_reason: Option<String>,
    },
    StreamerSetup {
        visibility: StreamVisibility,
        devices: Vec<CaptureDevice>,
        share_enabled: bool,
        share_sources: Vec<crate::ui::system_discovery::ShareSourceOption>,
        selected_share_idx: usize,
        imported_video_path: Option<String>,
        source_kind: StreamSourceKind,
        selected_camera: Option<String>,
        selected_microphone: Option<String>,
        microphone_enabled: bool,
    },
    StreamerLive {
        visibility: StreamVisibility,
        ticket: String,
        selected_track: Option<TrackId>,
        tracks: HashMap<TrackId, VideoTrack>,
        textures: HashMap<TrackId, egui::TextureHandle>,
        chat: Vec<ChatMessage>,
        chat_draft: String,
        microphone_available: bool,
        microphone_enabled: bool,
    },
}

pub struct HaloApp {
    pub screen: Screen,
    pub discovery_addr: String,
    pub cmd_tx: Sender<UiCommand>,
    pub event_rx: Receiver<BackendEvent>,
    pub frame_rx: watch::Receiver<Option<VideoTrack>>,
    pub logo_tex: Option<egui::TextureHandle>,
    pub microphone_tex: Option<egui::TextureHandle>,
    pub microphone_muted_tex: Option<egui::TextureHandle>,
    pub backend_error: Option<String>,
}

impl HaloApp {
    pub fn new(
        cmd_tx: Sender<UiCommand>,
        event_rx: Receiver<BackendEvent>,
        frame_rx: watch::Receiver<Option<VideoTrack>>,
    ) -> Self {
        Self {
            screen: Screen::Home,
            discovery_addr: std::env::var("HALO_DISCOVERY_ADDR").unwrap_or_default(),
            cmd_tx,
            event_rx,
            frame_rx,
            logo_tex: None,
            microphone_tex: None,
            microphone_muted_tex: None,
            backend_error: None,
        }
    }

    fn process_backend_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                BackendEvent::ViewerConnectionProgress { message } => {
                    if let Screen::ViewerSetup {
                        connection_status, ..
                    } = &mut self.screen
                    {
                        *connection_status = message;
                    }
                }
                BackendEvent::ConnectionFailed { reason } => {
                    if let Screen::ViewerSetup {
                        connecting,
                        error_popup,
                        ..
                    } = &mut self.screen
                    {
                        *connecting = false;
                        *error_popup = Some(reason);
                    }
                }
                BackendEvent::ViewerConnected { initial_tracks } => {
                    let chat_unavailable_reason = match &self.screen {
                        Screen::ViewerSetup {
                            chat_unavailable_reason,
                            ..
                        } => chat_unavailable_reason.clone(),
                        _ => None,
                    };
                    let first_id = initial_tracks.first().map(|t| t.id.clone());
                    let mut tracks = HashMap::new();
                    let mut textures = HashMap::new();
                    for t in initial_tracks {
                        textures.insert(t.id.clone(), upload_track_texture(ctx, &t));
                        tracks.insert(t.id.clone(), t);
                    }
                    self.screen = Screen::ViewerLive {
                        selected_track: first_id,
                        tracks,
                        textures,
                        chat: vec![],
                        chat_draft: String::new(),
                        chat_unavailable_reason,
                    };
                }
                BackendEvent::ViewerChatUnavailable { reason } => match &mut self.screen {
                    Screen::ViewerSetup {
                        chat_unavailable_reason,
                        ..
                    }
                    | Screen::ViewerLive {
                        chat_unavailable_reason,
                        ..
                    } => *chat_unavailable_reason = Some(reason),
                    _ => {}
                },
                BackendEvent::StreamStarted {
                    ticket,
                    active_tracks,
                    microphone_available,
                    microphone_enabled,
                } => {
                    let visibility = match &self.screen {
                        Screen::StreamerSetup { visibility, .. } => visibility.clone(),
                        _ => StreamVisibility::Private,
                    };
                    let first_id = active_tracks.first().map(|t| t.id.clone());
                    let mut tracks = HashMap::new();
                    let mut textures = HashMap::new();
                    for t in active_tracks {
                        textures.insert(t.id.clone(), upload_track_texture(ctx, &t));
                        tracks.insert(t.id.clone(), t);
                    }
                    self.screen = Screen::StreamerLive {
                        visibility,
                        ticket,
                        selected_track: first_id,
                        tracks,
                        textures,
                        chat: vec![],
                        chat_draft: String::new(),
                        microphone_available,
                        microphone_enabled,
                    };
                }
                BackendEvent::MicrophoneStateChanged { enabled } => {
                    if let Screen::StreamerLive {
                        microphone_enabled, ..
                    } = &mut self.screen
                    {
                        *microphone_enabled = enabled;
                    }
                }
                BackendEvent::TrackRemoved(id) => match &mut self.screen {
                    Screen::ViewerLive {
                        tracks, textures, ..
                    }
                    | Screen::StreamerLive {
                        tracks, textures, ..
                    } => {
                        tracks.remove(&id);
                        textures.remove(&id);
                    }
                    _ => {}
                },
                BackendEvent::ChatReceived(msg) => match &mut self.screen {
                    Screen::ViewerLive { chat, .. } | Screen::StreamerLive { chat, .. } => {
                        chat.push(msg);
                    }
                    _ => {}
                },
                BackendEvent::ChatSendFailed { reason } => {
                    self.backend_error = Some(reason);
                }
                BackendEvent::StreamEnded { reason } => {
                    self.screen = Screen::ViewerSetup {
                        ticket_input: String::new(),
                        viewer_name_hint: String::new(),
                        connecting: false,
                        connection_status: String::new(),
                        chat_unavailable_reason: None,
                        error_popup: Some(reason),
                    };
                }
                BackendEvent::BackendError { reason } => {
                    if matches!(&self.screen, Screen::StreamerLive { .. }) {
                        self.screen = Screen::Home;
                    }
                    self.backend_error = Some(reason);
                }
            }
        }

        if matches!(self.frame_rx.has_changed(), Ok(true)) {
            if let Some(track) = self.frame_rx.borrow_and_update().clone() {
                let texture = upload_track_texture(ctx, &track);
                match &mut self.screen {
                    Screen::ViewerLive {
                        tracks, textures, ..
                    } => {
                        textures.insert(track.id.clone(), texture);
                        tracks.insert(track.id.clone(), track);
                    }
                    Screen::StreamerLive {
                        selected_track,
                        tracks,
                        textures,
                        ..
                    } => {
                        if selected_track.is_none() {
                            *selected_track = Some(track.id.clone());
                        }
                        textures.insert(track.id.clone(), texture);
                        tracks.insert(track.id.clone(), track);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn upload_track_texture(ctx: &egui::Context, track: &VideoTrack) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied([track.width, track.height], &track.rgba);
    ctx.load_texture(&track.id.0, image, egui::TextureOptions::LINEAR)
}

impl eframe::App for HaloApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_backend_events(ctx);

        if matches!(
            &self.screen,
            Screen::ViewerLive { .. } | Screen::StreamerLive { .. }
        ) {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        if let Some(message) = self.backend_error.clone() {
            let mut close = false;

            egui::Window::new("Erreur du backend")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(message);
                    if ui.button("Fermer").clicked() {
                        close = true;
                    }
                });

            if close {
                self.backend_error = None;
            }
        }

        match &mut self.screen {
            Screen::Home => {
                if let Some(next_screen) =
                    ui::home::render(ctx, &mut self.logo_tex, &mut self.discovery_addr)
                {
                    self.screen = next_screen;
                }
            }
            Screen::ViewerSetup { .. } => {
                ui::viewer::render_setup(ctx, &mut self.screen, &self.cmd_tx, &self.discovery_addr);
            }
            Screen::ViewerLive { .. } => {
                ui::viewer::render_live(ctx, &mut self.screen, &self.cmd_tx);
            }
            Screen::StreamerSetup { .. } => {
                ui::streamer::render_setup(
                    ctx,
                    &mut self.screen,
                    &self.cmd_tx,
                    &self.discovery_addr,
                );
            }
            Screen::StreamerLive { .. } => {
                ui::streamer::render_live(
                    ctx,
                    &mut self.screen,
                    &self.cmd_tx,
                    &mut self.microphone_tex,
                    &mut self.microphone_muted_tex,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{HaloApp, Screen};
    use crate::models::{BackendEvent, TrackId};
    use std::collections::HashMap;
    use std::sync::mpsc;
    use tokio::sync::watch;

    fn make_app() -> (HaloApp, mpsc::Sender<BackendEvent>) {
        let (cmd_tx, _) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let (_frame_tx, frame_rx) = watch::channel(None);
        (HaloApp::new(cmd_tx, event_rx, frame_rx), event_tx)
    }

    fn viewer_setup() -> Screen {
        Screen::ViewerSetup {
            ticket_input: String::new(),
            viewer_name_hint: String::new(),
            connecting: true,
            connection_status: "Connexion".to_owned(),
            chat_unavailable_reason: None,
            error_popup: None,
        }
    }

    #[test]
    fn chat_unavailable_before_first_video_frame_survives_viewer_transition() {
        let (mut app, event_tx) = make_app();
        app.screen = viewer_setup();
        event_tx
            .send(BackendEvent::ViewerChatUnavailable {
                reason: "TCP refusé".to_owned(),
            })
            .unwrap();
        event_tx
            .send(BackendEvent::ViewerConnected {
                initial_tracks: vec![],
            })
            .unwrap();

        app.process_backend_events(&egui::Context::default());

        match app.screen {
            Screen::ViewerLive {
                chat_unavailable_reason,
                ..
            } => assert_eq!(chat_unavailable_reason.as_deref(), Some("TCP refusé")),
            _ => panic!("viewer should enter the live screen"),
        }
    }

    #[test]
    fn chat_unavailable_after_viewer_connect_updates_live_state() {
        let (mut app, event_tx) = make_app();
        app.screen = Screen::ViewerLive {
            selected_track: None,
            tracks: HashMap::<TrackId, crate::models::VideoTrack>::new(),
            textures: HashMap::new(),
            chat: vec![],
            chat_draft: String::new(),
            chat_unavailable_reason: None,
        };
        event_tx
            .send(BackendEvent::ViewerChatUnavailable {
                reason: "Chat déconnecté".to_owned(),
            })
            .unwrap();

        app.process_backend_events(&egui::Context::default());

        match app.screen {
            Screen::ViewerLive {
                chat_unavailable_reason,
                ..
            } => assert_eq!(chat_unavailable_reason.as_deref(), Some("Chat déconnecté")),
            _ => panic!("viewer should remain on the live screen"),
        }
    }
}
