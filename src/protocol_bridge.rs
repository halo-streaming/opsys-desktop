use crate::models::{BackendEvent, ChatMessage, StreamVisibility, TrackId, UiCommand, VideoTrack};
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

/// Génère une image test RGBA pour simuler un flux vidéo sans webcam réelle
fn make_demo_frame(width: usize, height: usize, r: u8, g: u8, b: u8) -> Vec<u8> {
    let mut buf = Vec::with_capacity(width * height * 4);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&[r, g, b, 255]);
    }
    buf
}

pub fn spawn_backend_worker(cmd_rx: Receiver<UiCommand>, event_tx: Sender<BackendEvent>) {
    thread::spawn(move || {
        while let Ok(cmd) = cmd_rx.recv() {
            match cmd {
                UiCommand::ConnectWithTicket { ticket, .. } => {
                    // TODO: Brancher ici le vrai appel socket au protocole (déchiffrement version + IP:port)
                    thread::sleep(Duration::from_millis(400));

                    if ticket.is_empty() || ticket == "bad" {
                        let _ = event_tx.send(BackendEvent::ConnectionFailed {
                            reason: "Impossible de déchiffrer le ticket ou de joindre l'hôte (IP:port injoignable).".into(),
                        });
                    } else {
                        let tracks = vec![
                            VideoTrack {
                                id: TrackId("cam-1".into()),
                                label: "Caméra 1 (Streamer)".into(),
                                width: 640,
                                height: 360,
                                rgba: make_demo_frame(640, 360, 45, 95, 155),
                            },
                            VideoTrack {
                                id: TrackId("screen-1".into()),
                                label: "Partage d'écran".into(),
                                width: 640,
                                height: 360,
                                rgba: make_demo_frame(640, 360, 60, 130, 90),
                            },
                        ];
                        let _ = event_tx.send(BackendEvent::ViewerConnected {
                            initial_tracks: tracks,
                        });
                    }
                }
                UiCommand::StartStream {
                    visibility,
                    selected_devices,
                } => {
                    // TODO: Envoyer start_stream sur le socket et récupérer le vrai ticket
                    let mode_tag = match visibility {
                        StreamVisibility::Private => "priv",
                        StreamVisibility::Public => "pub",
                    };
                    let fake_ticket = format!("opsys_v1_{}_127.0.0.1:4433_demo", mode_tag);

                    let tracks: Vec<VideoTrack> = selected_devices
                        .into_iter()
                        .enumerate()
                        .map(|(i, dev)| VideoTrack {
                            id: TrackId(format!("local-{}", i)),
                            label: dev,
                            width: 640,
                            height: 360,
                            rgba: make_demo_frame(640, 360, 120, 70, 140),
                        })
                        .collect();

                    let _ = event_tx.send(BackendEvent::StreamStarted {
                        ticket: fake_ticket,
                        active_tracks: tracks,
                    });
                }
                UiCommand::SendChat { content } => {
                    // TODO: Envoyer le message via le protocole
                    let _ = event_tx.send(BackendEvent::ChatReceived(ChatMessage {
                        author: "Moi".into(),
                        content,
                        is_self: true,
                    }));
                }
                UiCommand::Disconnect => {
                    // TODO: Fermer la session proprement côté protocole
                }
            }
        }
    });
}