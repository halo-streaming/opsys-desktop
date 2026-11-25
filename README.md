# opsys-desktop
frontend de l'app de bureau 

halo-desktop/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs            # Point d'entrée de la fenêtre eframe/egui
    ├── app.rs             # Machine à états de l'application (Accueil, Viewer, Streamer)
    ├── models.rs          # Types partagés (Tracks vidéo, Messages tchat, Identité)
    ├── protocol_bridge.rs # Interface avec le protocole/socket (et simulateur Mock pour tester seul)
    └── ui/
        ├── mod.rs
        ├── home.rs        # Écran 1 : Choix Viewer / Streamer
        ├── viewer.rs      # Écrans Viewer : Saisie ticket, erreur connexion, player multi-tracks + tchat
        └── streamer.rs    # Écrans Streamer : Config public/privé + sources, live + copie ticket + tchat
