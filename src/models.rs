#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackId(pub String);

#[derive(Debug, Clone)]
pub struct VideoTrack {
    pub id: TrackId,
    pub label: String,
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub author: String,
    pub content: String,
    pub is_self: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StreamVisibility {
    Private,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamSourceKind {
    VideoFile,
    Camera,
}

#[derive(Debug, Clone)]
pub enum StreamSource {
    VideoFile(std::path::PathBuf),
    Camera(std::path::PathBuf),
}

#[derive(Debug, Clone)]
pub enum UiCommand {
    ConnectWithTicket {
        ticket: String,
        viewer_name_hint: String,
        discovery_addr: String,
    },
    StartStream {
        source: StreamSource,
        microphone: Option<String>,
        microphone_enabled: bool,
        discovery_addr: String,
    },
    SetMicrophoneEnabled(bool),
    SendChat {
        content: String,
    },
    Disconnect,
}

#[derive(Debug, Clone)]
pub enum BackendEvent {
    ViewerConnectionProgress {
        message: String,
    },
    ViewerChatUnavailable {
        reason: String,
    },
    ConnectionFailed {
        reason: String,
    },
    ViewerConnected {
        initial_tracks: Vec<VideoTrack>,
    },
    StreamStarted {
        ticket: String,
        active_tracks: Vec<VideoTrack>,
        microphone_available: bool,
        microphone_enabled: bool,
    },
    MicrophoneStateChanged {
        enabled: bool,
    },
    TrackRemoved(TrackId),
    ChatReceived(ChatMessage),
    ChatSendFailed {
        reason: String,
    },
    StreamEnded {
        reason: String,
    },
    BackendError {
        reason: String,
    },
}
