use crate::models::{BackendEvent, StreamSource, TrackId, UiCommand, VideoTrack};
use halo::{parse_ticket, subscribe, ChatMessage as HaloChatMessage, Keypair, Publisher};
use std::process::Stdio;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::JoinHandle;

const FRAME_WIDTH: usize = 640;
const FRAME_HEIGHT: usize = 360;
const FRAME_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT * 4;

struct SessionTask {
    task: JoinHandle<Result<(), String>>,
    chat_tx: mpsc::Sender<String>,
}

enum WorkerEvent {
    Command(Result<UiCommand, TryRecvError>),
    Session(Result<Result<(), String>, tokio::task::JoinError>),
}

async fn receive_command(cmd_rx: &Receiver<UiCommand>) -> Result<UiCommand, TryRecvError> {
    loop {
        match cmd_rx.try_recv() {
            Ok(command) => return Ok(command),
            Err(TryRecvError::Disconnected) => {
                return Err(TryRecvError::Disconnected);
            }
            Err(TryRecvError::Empty) => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    }
}

async fn wait_for_work(
    cmd_rx: &Receiver<UiCommand>,
    session_task: &mut Option<SessionTask>,
) -> WorkerEvent {
    match session_task.as_mut() {
        Some(task) => tokio::select! {
            command = receive_command(cmd_rx) => WorkerEvent::Command(command),
            result = &mut task.task => WorkerEvent::Session(result),
        },
        None => WorkerEvent::Command(receive_command(cmd_rx).await),
    }
}

fn send_event(event_tx: &Sender<BackendEvent>, event: BackendEvent) -> Result<(), String> {
    event_tx
        .send(event)
        .map_err(|error| format!("L'interface OPSYS n'est plus disponible : {error}"))
}

async fn decode_frames<R>(
    mut stdout: R,
    event_tx: Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
    viewer_name: String,
    streamer_preview: bool,
) -> Result<(), String>
where
    R: AsyncRead + Unpin,
{
    let track_id = TrackId("halo-video".to_owned());
    let mut frame = vec![0_u8; FRAME_BYTES];
    let mut first_frame = true;

    loop {
        stdout
            .read_exact(&mut frame)
            .await
            .map_err(|error| format!("Erreur de lecture des images FFmpeg : {error}"))?;

        let track = VideoTrack {
            id: track_id.clone(),
            label: if viewer_name.trim().is_empty() {
                "Flux HALO".to_owned()
            } else {
                format!("Flux HALO — {}", viewer_name.trim())
            },
            width: FRAME_WIDTH,
            height: FRAME_HEIGHT,
            rgba: frame.clone(),
        };

        if !streamer_preview && first_frame {
            send_event(
                &event_tx,
                BackendEvent::ViewerConnected {
                    initial_tracks: vec![track.clone()],
                },
            )?;
        } else {
            frame_tx.send_replace(Some(track));
        }

        first_frame = false;
    }
}

async fn receive_video(
    addr: std::net::SocketAddr,
    event_tx: Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
    viewer_name: String,
    streamer_preview: bool,
) -> Result<(), String> {
    let mut child = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-fflags",
            "nobuffer",
            "-flags",
            "low_delay",
            "-probesize",
            "32",
            "-analyzeduration",
            "0",
            "-threads",
            "1",
            "-f",
            "mp4",
            "-i",
            "pipe:0",
            "-an",
            "-vf",
            "scale=640:360:force_original_aspect_ratio=decrease:flags=fast_bilinear,pad=640:360:(ow-iw)/2:(oh-ih)/2",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("Impossible de lancer FFmpeg : {error}"))?;

    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| "FFmpeg n'a pas ouvert son entrée standard.".to_owned())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "FFmpeg n'a pas ouvert sa sortie standard.".to_owned())?;

    let result = tokio::try_join!(
        async {
            subscribe(addr, stdin)
                .await
                .map_err(|error| format!("Erreur d'abonnement HALO : {error:#}"))
        },
        decode_frames(stdout, event_tx, frame_tx, viewer_name, streamer_preview)
    )
    .map(|_| ());

    let _ = child.kill().await;
    result
}

fn start_publisher(
    source: StreamSource,
    event_tx: &Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
) -> Result<SessionTask, String> {
    let keypair = Keypair::new()
        .map_err(|error| format!("Impossible de charger l'identité HALO : {error:#}"))?;
    let publisher = match source {
        StreamSource::VideoFile(path) => Publisher::bind(path, keypair.node_id()),
        StreamSource::Camera(device) => Publisher::bind_camera(device, keypair.node_id()),
    }
    .map_err(|error| format!("Impossible de démarrer le publisher HALO : {error:#}"))?;
    let ticket = publisher.ticket().to_owned();
    let preview_addr = parse_ticket(&ticket)
        .map_err(|error| format!("Impossible de lire le ticket du publisher : {error:#}"))?;

    send_event(
        event_tx,
        BackendEvent::StreamStarted {
            ticket,
            active_tracks: Vec::new(),
        },
    )?;

    let preview_event_tx = event_tx.clone();
    let chat_event_tx = event_tx.clone();
    let chat_sender = publisher.chat_sender();
    let mut chat_rx = publisher.subscribe_chat();
    let sender_id = new_chat_sender_id();
    let (chat_tx, mut outgoing_chat) = mpsc::channel::<String>(64);

    let task = tokio::spawn(async move {
        let publisher_task = async {
            publisher
                .run()
                .await
                .map_err(|error| format!("Publisher HALO : {error:#}"))
        };

        let preview_task = receive_video(
            preview_addr,
            preview_event_tx,
            frame_tx,
            "Aperçu local".to_owned(),
            true,
        );

        let incoming_chat = async {
            loop {
                let message = match chat_rx.recv().await {
                    Ok(message) => message,
                    Err(broadcast::error::RecvError::Lagged(missed)) => {
                        return Err(format!("Le streamer a manqué {missed} messages du chat."));
                    }
                    Err(broadcast::error::RecvError::Closed) => return Ok(()),
                };
                send_event(
                    &chat_event_tx,
                    BackendEvent::ChatReceived(crate::models::ChatMessage {
                        author: message.author,
                        content: message.content,
                        is_self: message.sender_id == sender_id,
                    }),
                )?;
            }
        };

        let outgoing_chat = async {
            while let Some(content) = outgoing_chat.recv().await {
                if content.len() > 2048 {
                    return Err("Le message dépasse la taille maximale autorisée.".to_owned());
                }
                chat_sender
                    .send(HaloChatMessage {
                        sender_id: sender_id.clone(),
                        author: "Streamer".to_owned(),
                        content,
                    })
                    .map_err(|error| format!("Impossible d'envoyer le message : {error}"))?;
            }
            Ok::<(), String>(())
        };

        tokio::try_join!(publisher_task, preview_task, incoming_chat, outgoing_chat).map(|_| ())
    });

    Ok(SessionTask { task, chat_tx })
}

fn start_viewer(
    ticket: String,
    viewer_name: String,
    event_tx: &Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
) -> Result<SessionTask, String> {
    let addr =
        parse_ticket(ticket.trim()).map_err(|error| format!("Ticket HALO invalide : {error:#}"))?;

    let event_tx = event_tx.clone();
    let sender_id = new_chat_sender_id();
    let author = if viewer_name.trim().is_empty() {
        "Viewer".to_owned()
    } else {
        viewer_name.trim().to_owned()
    };
    let chat_author = author.clone();
    let chat_sender_id = sender_id.clone();
    let (chat_tx, chat_rx) = mpsc::channel(64);

    let task = tokio::spawn(async move {
        tokio::try_join!(
            receive_video(addr, event_tx.clone(), frame_tx, viewer_name, false),
            run_viewer_chat(addr, chat_author, chat_sender_id, chat_rx, event_tx)
        )
        .map(|_| ())
    });

    Ok(SessionTask { task, chat_tx })
}

fn new_chat_sender_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!(
        "{}-{timestamp}-{}",
        std::process::id(),
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    )
}

async fn run_viewer_chat(
    addr: std::net::SocketAddr,
    author: String,
    sender_id: String,
    mut outgoing: mpsc::Receiver<String>,
    event_tx: Sender<BackendEvent>,
) -> Result<(), String> {
    let stream = TcpStream::connect(addr)
        .await
        .map_err(|error| format!("Impossible de se connecter au chat HALO : {error}"))?;
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    loop {
        tokio::select! {
            result = reader.read_u32() => {
                let message_len = result
                    .map_err(|error| format!("Erreur de lecture du chat HALO : {error}"))? as usize;
                if message_len == 0 || message_len > 4096 {
                    return Err("La taille du message de chat HALO est invalide.".to_owned());
                }
                let mut encoded = vec![0; message_len];
                reader
                    .read_exact(&mut encoded)
                    .await
                    .map_err(|error| format!("Erreur de lecture du chat HALO : {error}"))?;
                let message: HaloChatMessage = serde_json::from_slice(&encoded)
                    .map_err(|error| format!("Message de chat HALO invalide : {error}"))?;
                if message.content.len() > 2048 {
                    return Err("Le message reçu dépasse la taille maximale.".to_owned());
                }
                send_event(
                    &event_tx,
                    BackendEvent::ChatReceived(crate::models::ChatMessage {
                        author: message.author,
                        content: message.content,
                        is_self: message.sender_id == sender_id,
                    }),
                )?;
            }
            content = outgoing.recv() => {
                let Some(content) = content else {
                    return Ok(());
                };
                if content.len() > 2048 {
                    return Err("Le message dépasse la taille maximale autorisée.".to_owned());
                }
                let message = HaloChatMessage {
                    sender_id: sender_id.clone(),
                    author: author.clone(),
                    content,
                };
                let encoded = serde_json::to_vec(&message)
                    .map_err(|error| format!("Impossible d'encoder le message : {error}"))?;
                if encoded.len() > 4096 {
                    return Err("Le message dépasse la taille maximale autorisée.".to_owned());
                }
                writer
                    .write_u32(encoded.len() as u32)
                    .await
                    .map_err(|error| format!("Impossible d'envoyer le message HALO : {error}"))?;
                writer
                    .write_all(&encoded)
                    .await
                    .map_err(|error| format!("Impossible d'envoyer le message HALO : {error}"))?;
            }
        }
    }
}

pub fn spawn_backend_worker(
    cmd_rx: Receiver<UiCommand>,
    event_tx: Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
) {
    thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime,
            Err(error) => {
                let _ = event_tx.send(BackendEvent::BackendError {
                    reason: format!("Impossible de créer le runtime Tokio : {error}"),
                });
                return;
            }
        };

        runtime.block_on(async move {
            let mut session_task: Option<SessionTask> = None;
            let mut viewer_session = false;

            loop {
                match wait_for_work(&cmd_rx, &mut session_task).await {
                    WorkerEvent::Command(Ok(UiCommand::StartStream { source })) => {
                        if session_task.is_some() {
                            let _ = event_tx.send(BackendEvent::BackendError {
                                reason: "Une session est déjà active.".into(),
                            });
                            continue;
                        }

                        frame_tx.send_replace(None);
                        match start_publisher(source, &event_tx, frame_tx.clone()) {
                            Ok(task) => {
                                session_task = Some(task);
                                viewer_session = false;
                            }
                            Err(reason) => {
                                let _ = event_tx.send(BackendEvent::BackendError { reason });
                            }
                        }
                    }

                    WorkerEvent::Command(Ok(UiCommand::ConnectWithTicket {
                        ticket,
                        viewer_name_hint,
                    })) => {
                        if session_task.is_some() {
                            let _ = event_tx.send(BackendEvent::ConnectionFailed {
                                reason: "Une session est déjà active.".into(),
                            });
                            continue;
                        }

                        frame_tx.send_replace(None);
                        match start_viewer(ticket, viewer_name_hint, &event_tx, frame_tx.clone()) {
                            Ok(task) => {
                                session_task = Some(task);
                                viewer_session = true;
                            }
                            Err(reason) => {
                                let _ = event_tx.send(BackendEvent::ConnectionFailed { reason });
                            }
                        }
                    }

                    WorkerEvent::Command(Ok(UiCommand::Disconnect)) => {
                        frame_tx.send_replace(None);
                        if let Some(task) = session_task.take() {
                            task.task.abort();
                        }
                    }

                    WorkerEvent::Command(Ok(UiCommand::SendChat { content })) => {
                        if let Some(task) = session_task.as_ref() {
                            if let Err(error) = task.chat_tx.try_send(content) {
                                let _ = event_tx.send(BackendEvent::ChatSendFailed {
                                    reason: format!("Impossible d'envoyer le message : {error}"),
                                });
                            }
                        }
                    }

                    WorkerEvent::Command(Err(TryRecvError::Disconnected)) => {
                        if let Some(task) = session_task.take() {
                            task.task.abort();
                        }
                        return;
                    }

                    WorkerEvent::Command(Err(TryRecvError::Empty)) => {}

                    WorkerEvent::Session(result) => {
                        frame_tx.send_replace(None);
                        session_task = None;

                        let reason = match result {
                            Ok(Ok(())) => "La session HALO s'est arrêtée.".to_owned(),
                            Ok(Err(error)) => error,
                            Err(error) => {
                                format!("La tâche de session HALO a échoué : {error}")
                            }
                        };

                        if viewer_session {
                            let _ = event_tx.send(BackendEvent::StreamEnded { reason });
                        } else {
                            let _ = event_tx.send(BackendEvent::BackendError { reason });
                        }
                    }
                }
            }
        });
    });
}
