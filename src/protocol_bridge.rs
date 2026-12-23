use crate::models::{BackendEvent, StreamSource, TrackId, UiCommand, VideoTrack};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use halo::{
    decode_ticket, parse_ticket, request_peer_connect, subscribe, subscribe_with_discovery,
    AudioInput, ChatMessage as HaloChatMessage, Keypair, Publisher, Ticket,
};
use std::collections::VecDeque;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, TryLockError};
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

fn parse_discovery_addr(value: &str) -> Result<Option<std::net::SocketAddr>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    value
        .parse()
        .map(Some)
        .map_err(|error| format!("Adresse HALO Discovery invalide ({value}) : {error}"))
}

struct SessionTask {
    task: JoinHandle<Result<(), String>>,
    chat_tx: mpsc::Sender<String>,
    microphone_enabled: Option<Arc<AtomicBool>>,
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

fn queue_microphone_samples<T>(
    samples: &[T],
    sender: &mpsc::Sender<Vec<i16>>,
    enabled: &AtomicBool,
    convert: impl Fn(T) -> i16,
) where
    T: Copy,
{
    let pcm = if enabled.load(Ordering::Relaxed) {
        samples.iter().copied().map(convert).collect()
    } else {
        vec![0; samples.len()]
    };
    let _ = sender.try_send(pcm);
}

fn start_microphone(
    device_name: &str,
    enabled: Arc<AtomicBool>,
    event_tx: Sender<BackendEvent>,
) -> Result<(cpal::Stream, AudioInput), String> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|error| format!("Impossible de lister les microphones : {error}"))?;
    let mut selected_device = None;
    for device in devices {
        let name = device
            .description()
            .map_err(|error| format!("Impossible de lire le nom d'un microphone : {error}"))?
            .to_string();
        if name.trim().trim_end_matches(',') == device_name {
            selected_device = Some(device);
            break;
        }
    }
    let device = selected_device
        .ok_or_else(|| format!("Le microphone sélectionné « {device_name} » n'existe plus."))?;
    let input_config = device
        .default_input_config()
        .map_err(|error| format!("Impossible de configurer le microphone : {error}"))?;
    let sample_rate = input_config.sample_rate();
    let channels = input_config.channels();
    let config: StreamConfig = input_config.clone().into();
    let (sample_tx, sample_rx) = mpsc::channel::<Vec<i16>>(16);
    let error_callback = || {
        let event_tx = event_tx.clone();
        move |error| {
            let _ = event_tx.send(BackendEvent::BackendError {
                reason: format!("Erreur de capture du microphone : {error}"),
            });
        }
    };

    let stream = match input_config.sample_format() {
        SampleFormat::F32 => {
            let sender = sample_tx.clone();
            let enabled = enabled.clone();
            device.build_input_stream::<f32, _, _>(
                &config,
                move |samples, _| {
                    queue_microphone_samples(samples, &sender, &enabled, |sample| {
                        (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
                    });
                },
                error_callback(),
                None,
            )
        }
        SampleFormat::I16 => {
            let sender = sample_tx.clone();
            let enabled = enabled.clone();
            device.build_input_stream::<i16, _, _>(
                &config,
                move |samples, _| {
                    queue_microphone_samples(samples, &sender, &enabled, |sample| sample);
                },
                error_callback(),
                None,
            )
        }
        SampleFormat::U16 => {
            let sender = sample_tx;
            device.build_input_stream::<u16, _, _>(
                &config,
                move |samples, _| {
                    queue_microphone_samples(samples, &sender, &enabled, |sample| {
                        (sample as i32 - i16::MAX as i32 - 1) as i16
                    });
                },
                error_callback(),
                None,
            )
        }
        format => {
            return Err(format!(
                "Le format audio du microphone ({format:?}) n'est pas pris en charge."
            ));
        }
    }
    .map_err(|error| format!("Impossible de démarrer la capture du microphone : {error}"))?;

    stream
        .play()
        .map_err(|error| format!("Impossible d'activer le microphone : {error}"))?;

    Ok((
        stream,
        AudioInput {
            sample_rate,
            channels,
            samples: sample_rx,
        },
    ))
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
    discovery: Option<(Ticket, [u8; 32], std::net::SocketAddr)>,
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
            match discovery {
                Some((ticket, node_id, server)) => {
                    subscribe_with_discovery(&ticket, node_id, stdin, Some(server)).await
                }
                None => subscribe(addr, stdin).await,
            }
            .map_err(|error| format!("Erreur d'abonnement HALO : {error:#}"))
        },
        decode_frames(stdout, event_tx, frame_tx, viewer_name, streamer_preview)
    )
    .map(|_| ());

    let _ = child.kill().await;
    result
}

fn fill_audio_output<T: Copy>(
    output: &mut [T],
    samples: &Mutex<VecDeque<i16>>,
    silence: T,
    convert: impl Fn(i16) -> T,
) {
    let mut samples = match samples.try_lock() {
        Ok(samples) => samples,
        Err(TryLockError::Poisoned(error)) => error.into_inner(),
        Err(TryLockError::WouldBlock) => {
            output.fill(silence);
            return;
        }
    };

    for sample in output {
        *sample = samples.pop_front().map(&convert).unwrap_or(silence);
    }
}

struct AudioOutput {
    _stream: cpal::Stream,
    samples: Arc<Mutex<VecDeque<i16>>>,
    sample_rate: u32,
    channels: u16,
    sample_capacity: usize,
}

fn start_audio_output(event_tx: Sender<BackendEvent>) -> Result<AudioOutput, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "Aucun périphérique de sortie audio n'est disponible.".to_owned())?;
    let output_config = device
        .default_output_config()
        .map_err(|error| format!("Impossible de configurer la sortie audio : {error}"))?;
    let sample_rate = output_config.sample_rate();
    let channels = output_config.channels();
    if sample_rate == 0 || channels == 0 {
        return Err("La configuration audio de sortie est invalide.".to_owned());
    }

    let config: StreamConfig = output_config.clone().into();
    let sample_capacity = sample_rate as usize * channels as usize / 2;
    let samples = Arc::new(Mutex::new(VecDeque::with_capacity(sample_capacity)));
    let error_callback = {
        let event_tx = event_tx.clone();
        move |error| {
            let _ = event_tx.send(BackendEvent::BackendError {
                reason: format!("Erreur de lecture audio : {error}"),
            });
        }
    };

    let stream = match output_config.sample_format() {
        SampleFormat::F32 => {
            let samples = samples.clone();
            device.build_output_stream::<f32, _, _>(
                &config,
                move |output, _| {
                    fill_audio_output(output, &samples, 0.0, |sample| sample as f32 / 32768.0);
                },
                error_callback,
                None,
            )
        }
        SampleFormat::I16 => {
            let samples = samples.clone();
            device.build_output_stream::<i16, _, _>(
                &config,
                move |output, _| fill_audio_output(output, &samples, 0, |sample| sample),
                error_callback,
                None,
            )
        }
        SampleFormat::U16 => {
            let samples = samples.clone();
            device.build_output_stream::<u16, _, _>(
                &config,
                move |output, _| {
                    fill_audio_output(output, &samples, u16::MAX / 2 + 1, |sample| {
                        (sample as i32 + 32768) as u16
                    });
                },
                error_callback,
                None,
            )
        }
        format => {
            return Err(format!(
                "Le format de sortie audio ({format:?}) n'est pas pris en charge."
            ));
        }
    }
    .map_err(|error| format!("Impossible de créer la sortie audio : {error}"))?;

    stream
        .play()
        .map_err(|error| format!("Impossible de démarrer la sortie audio : {error}"))?;

    Ok(AudioOutput {
        _stream: stream,
        samples,
        sample_rate,
        channels,
        sample_capacity,
    })
}

async fn decode_audio<R>(
    mut stdout: R,
    samples: Arc<Mutex<VecDeque<i16>>>,
    sample_capacity: usize,
) -> Result<(), String>
where
    R: AsyncRead + Unpin,
{
    let mut buffer = [0_u8; 8192];
    let mut leftover = None;
    loop {
        let count = stdout
            .read(&mut buffer)
            .await
            .map_err(|error| format!("Erreur de lecture du flux audio : {error}"))?;
        if count == 0 {
            return Ok(());
        }

        let mut bytes = Vec::with_capacity(count + usize::from(leftover.is_some()));
        if let Some(byte) = leftover.take() {
            bytes.push(byte);
        }
        bytes.extend_from_slice(&buffer[..count]);
        let aligned_len = bytes.len() & !1;
        leftover = bytes.get(aligned_len).copied();
        let mut samples = samples
            .lock()
            .map_err(|_| "La file audio est indisponible.".to_owned())?;
        let (pairs, _) = bytes[..aligned_len].as_chunks::<2>();
        samples.extend(
            pairs
                .iter()
                .map(|[low, high]| i16::from_le_bytes([*low, *high])),
        );
        while samples.len() > sample_capacity {
            samples.pop_front();
        }
    }
}

async fn receive_audio(
    addr: std::net::SocketAddr,
    discovery: Option<(Ticket, [u8; 32], std::net::SocketAddr)>,
    event_tx: Sender<BackendEvent>,
) -> Result<(), String> {
    let output = start_audio_output(event_tx.clone())?;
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
            "-map",
            "0:a:0?",
            "-vn",
            "-acodec",
            "pcm_s16le",
            "-f",
            "s16le",
            "-ar",
            &output.sample_rate.to_string(),
            "-ac",
            &output.channels.to_string(),
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("Impossible de lancer le décodeur audio FFmpeg : {error}"))?;
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| "FFmpeg n'a pas ouvert son entrée audio.".to_owned())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "FFmpeg n'a pas ouvert sa sortie audio.".to_owned())?;
    let subscription = async {
        match discovery {
            Some((ticket, node_id, server)) => {
                subscribe_with_discovery(&ticket, node_id, stdin, Some(server)).await
            }
            None => subscribe(addr, stdin).await,
        }
    };
    let (subscription, decoding) = tokio::join!(
        subscription,
        decode_audio(stdout, output.samples.clone(), output.sample_capacity)
    );
    let status = child
        .wait()
        .await
        .map_err(|error| format!("Impossible d'attendre FFmpeg audio : {error}"))?;
    let mut stderr = Vec::new();
    if let Some(mut stderr_pipe) = child.stderr.take() {
        stderr_pipe
            .read_to_end(&mut stderr)
            .await
            .map_err(|error| format!("Impossible de lire l'erreur FFmpeg audio : {error}"))?;
    }
    let stderr = String::from_utf8_lossy(&stderr);

    if stderr.contains("does not contain any stream") {
        return Ok(());
    }
    if !status.success() {
        return Err(format!("Le décodeur audio FFmpeg a échoué : {stderr}"));
    }
    subscription.map_err(|error| format!("Erreur d'abonnement audio HALO : {error:#}"))?;
    decoding?;
    Ok(())
}

async fn run_viewer_audio(
    addr: std::net::SocketAddr,
    discovery: Option<(Ticket, [u8; 32], std::net::SocketAddr)>,
    event_tx: Sender<BackendEvent>,
) -> Result<(), String> {
    if let Err(reason) = receive_audio(addr, discovery, event_tx.clone()).await {
        send_event(
            &event_tx,
            BackendEvent::BackendError {
                reason: format!("La vidéo continue sans audio : {reason}"),
            },
        )?;
        std::future::pending::<()>().await;
    }
    Ok(())
}

async fn start_publisher(
    source: StreamSource,
    microphone: Option<String>,
    initial_microphone_enabled: bool,
    discovery_addr: String,
    event_tx: &Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
) -> Result<SessionTask, String> {
    let keypair = Keypair::new()
        .map_err(|error| format!("Impossible de charger l'identité HALO : {error:#}"))?;
    let microphone_enabled = Arc::new(AtomicBool::new(
        microphone.is_some() && initial_microphone_enabled,
    ));
    let (microphone_stream, audio_input) = if let Some(device_name) = microphone {
        let (stream, input) =
            start_microphone(&device_name, microphone_enabled.clone(), event_tx.clone())?;
        (Some(stream), Some(input))
    } else {
        (None, None)
    };
    let discovery = parse_discovery_addr(&discovery_addr)?;
    let publisher = match source {
        StreamSource::VideoFile(path) => {
            Publisher::bind_with_discovery(path, keypair.node_id(), discovery).await
        }
        StreamSource::Camera(device) => {
            Publisher::bind_camera_with_discovery(device, keypair.node_id(), discovery).await
        }
    }
    .map_err(|error| format!("Impossible de démarrer le publisher HALO : {error:#}"))?;
    let microphone_available = microphone_stream.is_some();
    let ticket = publisher.ticket().to_owned();
    let preview_addr = publisher
        .local_addr()
        .map_err(|error| format!("Impossible de lire l'adresse locale du publisher : {error:#}"))?;
    let preview_addr = if preview_addr.ip().is_unspecified() {
        std::net::SocketAddr::new(
            if preview_addr.is_ipv4() {
                std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
            } else {
                std::net::IpAddr::V6(std::net::Ipv6Addr::LOCALHOST)
            },
            preview_addr.port(),
        )
    } else {
        preview_addr
    };

    send_event(
        event_tx,
        BackendEvent::StreamStarted {
            ticket,
            active_tracks: Vec::new(),
            microphone_available: microphone_stream.is_some(),
            microphone_enabled: microphone_enabled.load(Ordering::Relaxed),
        },
    )?;

    let preview_event_tx = event_tx.clone();
    let chat_event_tx = event_tx.clone();
    let chat_sender = publisher.chat_sender();
    let mut chat_rx = publisher.subscribe_chat();
    let sender_id = new_chat_sender_id();
    let (chat_tx, mut outgoing_chat) = mpsc::channel::<String>(64);

    let task = tokio::spawn(async move {
        let _microphone_stream = microphone_stream;
        let publisher_task = async {
            publisher
                .run_with_audio(audio_input)
                .await
                .map_err(|error| format!("Publisher HALO : {error:#}"))
        };

        let preview_task = receive_video(
            preview_addr,
            None,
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

    Ok(SessionTask {
        task,
        chat_tx,
        microphone_enabled: microphone_available.then_some(microphone_enabled),
    })
}

async fn start_viewer(
    ticket: String,
    viewer_name: String,
    discovery_addr: String,
    event_tx: &Sender<BackendEvent>,
    frame_tx: watch::Sender<Option<VideoTrack>>,
) -> Result<SessionTask, String> {
    send_event(
        event_tx,
        BackendEvent::ViewerConnectionProgress {
            message: "Vérification du ticket HALO…".to_owned(),
        },
    )?;
    let decoded_ticket = decode_ticket(ticket.trim())
        .map_err(|error| format!("Ticket HALO invalide : {error:#}"))?;
    let discovery = parse_discovery_addr(&discovery_addr)?;
    let (addr, discovery_session) = match discovery {
        Some(server) => {
            send_event(
                event_tx,
                BackendEvent::ViewerConnectionProgress {
                    message: "Recherche du publisher via HALO Discovery…".to_owned(),
                },
            )?;
            let node_id = Keypair::new()
                .map_err(|error| {
                    format!("Impossible de créer l'identité HALO du viewer : {error:#}")
                })?
                .node_id();
            let bind = if server.is_ipv4() {
                "0.0.0.0:0"
            } else {
                "[::]:0"
            };
            let socket = std::net::UdpSocket::bind(bind).map_err(|error| {
                format!("Impossible d'ouvrir le socket de rendez-vous : {error}")
            })?;
            socket.set_nonblocking(true).map_err(|error| {
                format!("Impossible de configurer le socket de rendez-vous : {error}")
            })?;
            let addr = request_peer_connect(&socket, server, decoded_ticket.node_id)
                .await
                .map_err(|error| format!("Échec du rendez-vous halo-discovery : {error:#}"))?;
            send_event(
                event_tx,
                BackendEvent::ViewerConnectionProgress {
                    message: "Pair trouvé; établissement de la connexion directe…".to_owned(),
                },
            )?;
            (addr, Some((decoded_ticket, node_id, server)))
        }
        None => {
            send_event(
                event_tx,
                BackendEvent::ViewerConnectionProgress {
                    message: "Connexion directe au publisher…".to_owned(),
                },
            )?;
            (
                parse_ticket(ticket.trim())
                    .map_err(|error| format!("Ticket HALO invalide : {error:#}"))?,
                None,
            )
        }
    };

    send_event(
        event_tx,
        BackendEvent::ViewerConnectionProgress {
            message: "Ouverture des flux vidéo, audio et chat…".to_owned(),
        },
    )?;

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
            receive_video(
                addr,
                discovery_session.clone(),
                event_tx.clone(),
                frame_tx,
                viewer_name,
                false,
            ),
            run_viewer_audio(addr, discovery_session, event_tx.clone()),
            run_viewer_chat(addr, chat_author, chat_sender_id, chat_rx, event_tx)
        )
        .map(|_| ())
    });

    Ok(SessionTask {
        task,
        chat_tx,
        microphone_enabled: None,
    })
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
    outgoing: mpsc::Receiver<String>,
    event_tx: Sender<BackendEvent>,
) -> Result<(), String> {
    if let Err(reason) =
        run_viewer_chat_session(addr, author, sender_id, outgoing, event_tx.clone()).await
    {
        let _ = event_tx.send(BackendEvent::ViewerChatUnavailable { reason });
    }
    Ok(())
}

async fn run_viewer_chat_session(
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
                    WorkerEvent::Command(Ok(UiCommand::StartStream {
                        source,
                        microphone,
                        microphone_enabled,
                        discovery_addr,
                    })) => {
                        if session_task.is_some() {
                            let _ = event_tx.send(BackendEvent::BackendError {
                                reason: "Une session est déjà active.".into(),
                            });
                            continue;
                        }

                        frame_tx.send_replace(None);
                        match start_publisher(
                            source,
                            microphone,
                            microphone_enabled,
                            discovery_addr,
                            &event_tx,
                            frame_tx.clone(),
                        )
                        .await
                        {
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
                        discovery_addr,
                    })) => {
                        if session_task.is_some() {
                            let _ = event_tx.send(BackendEvent::ConnectionFailed {
                                reason: "Une session est déjà active.".into(),
                            });
                            continue;
                        }

                        frame_tx.send_replace(None);
                        match start_viewer(
                            ticket,
                            viewer_name_hint,
                            discovery_addr,
                            &event_tx,
                            frame_tx.clone(),
                        )
                        .await
                        {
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

                    WorkerEvent::Command(Ok(UiCommand::SetMicrophoneEnabled(enabled))) => {
                        match session_task
                            .as_ref()
                            .and_then(|task| task.microphone_enabled.as_ref())
                        {
                            Some(microphone_enabled) => {
                                microphone_enabled.store(enabled, Ordering::Relaxed);
                                let _ =
                                    event_tx.send(BackendEvent::MicrophoneStateChanged { enabled });
                            }
                            None => {
                                let _ = event_tx.send(BackendEvent::BackendError {
                                    reason: "Aucun microphone actif dans cette diffusion.".into(),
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

#[cfg(test)]
mod tests {
    use super::{
        fill_audio_output, parse_discovery_addr, queue_microphone_samples, run_viewer_chat,
    };
    use crate::models::BackendEvent;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    #[test]
    fn parses_optional_discovery_address() {
        assert_eq!(parse_discovery_addr("").unwrap(), None);
        assert_eq!(parse_discovery_addr("  ").unwrap(), None);
        assert_eq!(
            parse_discovery_addr("192.0.2.10:4444").unwrap(),
            Some("192.0.2.10:4444".parse().unwrap())
        );
        assert_eq!(
            parse_discovery_addr("[2001:db8::10]:4444").unwrap(),
            Some("[2001:db8::10]:4444".parse().unwrap())
        );
        assert!(parse_discovery_addr("not-an-address").is_err());
    }

    #[tokio::test]
    async fn viewer_chat_connection_failure_does_not_fail_the_session_task() {
        let (event_tx, event_rx) = std::sync::mpsc::channel();
        let (_chat_tx, chat_rx) = tokio::sync::mpsc::channel(1);

        run_viewer_chat(
            "127.0.0.1:0".parse().unwrap(),
            "Viewer".to_owned(),
            "viewer-id".to_owned(),
            chat_rx,
            event_tx,
        )
        .await
        .unwrap();

        assert!(matches!(
            event_rx.try_recv().unwrap(),
            BackendEvent::ViewerChatUnavailable { .. }
        ));
    }

    #[test]
    fn muted_microphone_sends_silence_and_can_be_reenabled() {
        let (sample_tx, mut sample_rx) = tokio::sync::mpsc::channel(1);
        let enabled = AtomicBool::new(true);
        let convert = |sample: f32| (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;

        queue_microphone_samples(&[0.5_f32, -0.5], &sample_tx, &enabled, convert);
        assert_eq!(
            sample_rx.try_recv().unwrap(),
            vec![convert(0.5), convert(-0.5)]
        );

        enabled.store(false, Ordering::Relaxed);
        queue_microphone_samples(&[0.5_f32, -0.5], &sample_tx, &enabled, convert);
        assert_eq!(sample_rx.try_recv().unwrap(), vec![0, 0]);

        enabled.store(true, Ordering::Relaxed);
        queue_microphone_samples(&[0.25_f32], &sample_tx, &enabled, convert);
        assert_eq!(sample_rx.try_recv().unwrap(), vec![convert(0.25)]);
    }

    #[test]
    fn audio_output_consumes_samples_and_fills_missing_samples_with_silence() {
        let samples = Mutex::new(VecDeque::from([0_i16, i16::MIN, i16::MAX]));
        let mut output = [0.0_f32; 4];

        fill_audio_output(&mut output, &samples, 0.0, |sample| sample as f32 / 32768.0);

        assert_eq!(output, [0.0, -1.0, i16::MAX as f32 / 32768.0, 0.0]);
        assert!(samples.lock().unwrap().is_empty());
    }
}
