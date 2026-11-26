use crate::models::{BackendEvent, UiCommand};
use halo::{Keypair, Publisher};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;
use tokio::task::JoinHandle;

type PublisherTask = JoinHandle<anyhow::Result<()>>;

enum WorkerEvent {
    Command(Result<UiCommand, TryRecvError>),
    Publisher(Result<anyhow::Result<()>, tokio::task::JoinError>),
}

async fn receive_command(cmd_rx: &Receiver<UiCommand>) -> Result<UiCommand, TryRecvError> {
    loop {
        match cmd_rx.try_recv() {
            Ok(command) => return Ok(command),
            Err(TryRecvError::Disconnected) => return Err(TryRecvError::Disconnected),
            Err(TryRecvError::Empty) => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    }
}

async fn wait_for_work(
    cmd_rx: &Receiver<UiCommand>,
    publisher_task: &mut Option<PublisherTask>,
) -> WorkerEvent {
    match publisher_task.as_mut() {
        Some(task) => tokio::select! {
            command = receive_command(cmd_rx) => WorkerEvent::Command(command),
            result = task => WorkerEvent::Publisher(result),
        },
        None => WorkerEvent::Command(receive_command(cmd_rx).await),
    }
}

pub fn spawn_backend_worker(
    cmd_rx: Receiver<UiCommand>,
    event_tx: Sender<BackendEvent>,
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
            let mut publisher_task: Option<PublisherTask> = None;

            loop {
                match wait_for_work(&cmd_rx, &mut publisher_task).await {
                    WorkerEvent::Command(Ok(UiCommand::StartStream { video_path })) => {
                        if publisher_task.is_some() {
                            let _ = event_tx.send(BackendEvent::BackendError {
                                reason: "Une diffusion est déjà en cours.".into(),
                            });
                            continue;
                        }

                        let keypair = match Keypair::new() {
                            Ok(keypair) => keypair,
                            Err(error) => {
                                let _ = event_tx.send(BackendEvent::BackendError {
                                    reason: format!(
                                        "Impossible de charger l'identité HALO : {error:#}"
                                    ),
                                });
                                continue;
                            }
                        };

                        let publisher =
                            match Publisher::bind(&video_path, keypair.node_id()) {
                                Ok(publisher) => publisher,
                                Err(error) => {
                                    let _ = event_tx.send(BackendEvent::BackendError {
                                        reason: format!(
                                            "Impossible de démarrer le publisher HALO : \
                                             {error:#}"
                                        ),
                                    });
                                    continue;
                                }
                            };

                        let ticket = publisher.ticket().to_owned();

                        if event_tx
                            .send(BackendEvent::StreamStarted {
                                ticket,
                                active_tracks: Vec::new(),
                            })
                            .is_err()
                        {
                            return;
                        }

                        publisher_task = Some(tokio::spawn(publisher.run()));
                    }

                    WorkerEvent::Command(Ok(UiCommand::Disconnect)) => {
                        if let Some(task) = publisher_task.take() {
                            task.abort();
                        }
                    }

                    WorkerEvent::Command(Ok(UiCommand::ConnectWithTicket { .. })) => {
                        let _ = event_tx.send(BackendEvent::ConnectionFailed {
                            reason: "La réception Viewer n'est pas encore intégrée à OPSYS."
                                .into(),
                        });
                    }

                    WorkerEvent::Command(Ok(UiCommand::SendChat { content })) => {
                        let _ = event_tx.send(BackendEvent::BackendError {
                            reason: format!(
                                "Le chat réseau n'est pas encore intégré. \
                                 Message non envoyé : {content}"
                            ),
                        });
                    }

                    WorkerEvent::Command(Err(TryRecvError::Disconnected)) => {
                        if let Some(task) = publisher_task.take() {
                            task.abort();
                        }
                        return;
                    }

                    WorkerEvent::Command(Err(TryRecvError::Empty)) => {
                        continue;
                    }

                    WorkerEvent::Publisher(result) => {
                        publisher_task = None;

                        let reason = match result {
                            Ok(Ok(())) => "Le publisher HALO s'est arrêté.".to_owned(),
                            Ok(Err(error)) => {
                                format!("Le publisher HALO a échoué : {error:#}")
                            }
                            Err(error) => {
                                format!("La tâche du publisher a échoué : {error}")
                            }
                        };

                        let _ = event_tx.send(BackendEvent::BackendError { reason });
                    }
                }
            }
        });
    });
}