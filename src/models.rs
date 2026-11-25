// use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackId(pub String);

#[derive(Debug, Clone)]
pub struct VideoTrack {
    pub id: TrackId,
    pub label: String, // ex: "Caméra Principale", "Partage d'écran"
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub author: String, // Indicatif pour l'instant (vérification identité prévue plus tard)
    pub content: String,
    pub is_self: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StreamVisibility {
    Private,
    Public,
}

/// Commandes envoyées par l'UI vers le module protocole / socket
#[derive(Debug, Clone)]
pub enum UiCommand {
    ConnectWithTicket {
        ticket: String,
        viewer_name_hint: String,
    },
    StartStream {
        visibility: StreamVisibility,
        selected_devices: Vec<String>,
    },
    SendChat {
        content: String,
    },
    Disconnect,
}

/// Événements remontés par le protocole / MoQ vers l'UI
#[derive(Debug, Clone)]
pub enum BackendEvent {
    ConnectionFailed { reason: String },
    ViewerConnected { initial_tracks: Vec<VideoTrack> },
    StreamStarted { ticket: String, active_tracks: Vec<VideoTrack> },
    TrackUpdated(VideoTrack),
    TrackRemoved(TrackId),
    ChatReceived(ChatMessage),
    StreamEnded { reason: String },
}
