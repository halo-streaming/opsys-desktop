# Comment OPSYS utilise le protocole HALO

Ce document explique comment l’interface OPSYS et le protocole HALO travaillent ensemble pour publier et regarder une vidéo.

## 1. L’idée générale

On peut comparer OPSYS à une équipe :

- **L’interface** est le tableau de bord : elle affiche les boutons, le ticket et la vidéo.
- **Le backend OPSYS** est l’interprète : il reçoit les demandes de l’interface et appelle HALO.
- **HALO** est le transporteur : il envoie la vidéo à travers le réseau.
- **FFmpeg** transforme la vidéo pour l’envoyer ou la lire.
- **egui** affiche les images dans la fenêtre.

```text
Streamer OPSYS
  Choisit un fichier
       │
       ▼
  UiCommand::StartStream
       │
       ▼
  protocol_bridge
       │
       ├── HALO Publisher : publie le flux
       ├── Ticket : adresse que le Viewer utilise pour rejoindre
       └── Abonnement local : crée l’aperçu du streamer
                  │
                  ▼
             Flux fMP4
                  │
                  ▼
               FFmpeg
                  │
                  ▼
             Images RGBA
                  │
                  ▼
              écran egui
```

Pour un Viewer, le trajet est similaire, sauf qu’il commence par le ticket :

```text
Viewer OPSYS
  Colle le ticket
       │
       ▼
  UiCommand::ConnectWithTicket
       │
       ▼
  protocol_bridge décode le ticket
       │
       ▼
  HALO Subscriber reçoit le flux fMP4
       │
       ▼
  FFmpeg décode le flux en images RGBA
       │
       ▼
  app.rs met à jour la texture egui
       │
       ▼
  Le Viewer voit la vidéo
```

## 2. Les fichiers d’OPSYS

Les chemins ci-dessous sont relatifs au dossier `opsys-desktop`.

### `Cargo.toml` — dépendances du desktop

Ce fichier indique les bibliothèques nécessaires à OPSYS.

La dépendance locale :

```toml
halo = { path = "../halo" }
```

demande à Cargo d’utiliser le crate HALO situé à côté du dossier desktop.

Pour conserver cette dépendance sur un autre ordinateur, garder une structure similaire :

```text
Master_project/
├── halo/
└── opsys-desktop/
```

FFmpeg doit également être installé sur les machines qui publient ou regardent un flux.

### `src/main.rs` — démarrage de l’application

`main` :

1. crée un canal de commandes entre l’interface et le backend ;
2. crée un canal d’événements du backend vers l’interface ;
3. démarre le worker backend avec `spawn_backend_worker` ;
4. lance la fenêtre eframe et construit `HaloApp`.

Les deux canaux transportent les types définis dans `src/models.rs`.

### `src/models.rs` — vocabulaire commun

Ce fichier définit les messages que l’interface et le backend s’échangent.

Les commandes vont de l’interface vers le backend :

- `StartStream { video_path }` demande de publier un fichier ;
- `ConnectWithTicket { ticket, viewer_name_hint }` demande de rejoindre un flux ;
- `SendChat { content }` demande d’envoyer un message ;
- `Disconnect` demande d’arrêter la session.

Les événements vont du backend vers l’interface :

- `StreamStarted` donne au streamer son ticket ;
- `ViewerConnected` signale la réception de la première image ;
- `TrackUpdated` transporte une image suivante ;
- `StreamerPreviewFrame` transporte une image destinée à l’aperçu local ;
- `ConnectionFailed`, `BackendError` et `StreamEnded` signalent des erreurs ou une fin de session.

`VideoTrack` représente une image vidéo pour l’interface : identifiant, nom, largeur, hauteur et pixels RGBA.

### `src/protocol_bridge.rs` — pont entre OPSYS et HALO

C’est le fichier qui relie concrètement l’interface à la bibliothèque HALO.

#### Worker et commandes

`spawn_backend_worker` démarre un runtime Tokio dans un thread dédié. Il lit les commandes de l’interface et démarre ou arrête les tâches de publication, de réception et de chat.

`wait_for_work` attend la prochaine commande ou la fin d’une tâche de session.

#### Publication

`start_publisher` :

1. charge ou crée une identité HALO avec `Keypair` ;
2. crée le publisher avec `Publisher::bind(video_path, keypair.node_id())` ;
3. récupère le ticket généré par HALO ;
4. envoie `BackendEvent::StreamStarted` pour afficher le ticket ;
5. démarre `Publisher::run()` ;
6. démarre également un abonné local pour que le streamer voie l’aperçu.

#### Réception et décodage vidéo

`start_viewer` décode le ticket avec `parse_ticket`, puis démarre la réception vidéo et le chat.

`receive_video` :

1. démarre FFmpeg comme processus séparé ;
2. branche l’entrée standard de FFmpeg sur `halo::subscribe` ;
3. demande à FFmpeg de convertir le flux en images RGBA de 640 × 360 ;
4. envoie la sortie vidéo décodée à `decode_frames`.

`decode_frames` lit les images RGBA une par une :

- pour un Viewer, la première image est envoyée comme `ViewerConnected`, puis les suivantes comme `TrackUpdated` ;
- pour l’aperçu du streamer, les images sont envoyées comme `StreamerPreviewFrame`.

Le format RGBA signifie que chaque pixel est décrit par quatre composantes : rouge, vert, bleu et transparence.

#### Chat

Le code du pont peut aussi gérer le chat HALO :

- le streamer reçoit les messages avec un abonnement au canal de chat du publisher ;
- le Viewer utilise `run_viewer_chat` pour lire et envoyer les messages via TCP ;
- les événements `ChatReceived` alimentent l’interface.

Le transport du chat est distinct du flux vidéo MoQ.

### `src/app.rs` — état et affichage global de l’application

`HaloApp` contient l’écran actuel, le canal de commandes et le canal d’événements.

`process_backend_events` lit les événements :

- `StreamStarted` crée l’écran StreamerLive et stocke le ticket ;
- `ViewerConnected` crée l’écran ViewerLive ;
- `TrackUpdated` remplace l’image affichée ;
- `StreamerPreviewFrame` met à jour l’aperçu du streamer sans changer d’écran ;
- les événements d’erreur affichent un message à l’utilisateur.

`upload_track_texture` convertit les pixels RGBA en texture utilisable par egui.

Pendant une session vidéo, `update` demande régulièrement à egui de repeindre l’écran afin que les nouvelles images apparaissent.

### `src/ui/streamer.rs` — écran de diffusion

`render_setup` affiche le formulaire streamer :

1. le bouton ouvre le sélecteur de fichiers ;
2. le chemin choisi est conservé dans l’état de l’écran ;
3. le bouton de démarrage envoie `UiCommand::StartStream`.

`render_live` affiche le ticket généré par HALO, permet de le copier et affiche le lecteur qui reçoit les images de l’aperçu local.

L’écran ne parle pas directement au réseau : il envoie des commandes au backend et affiche les données préparées par celui-ci.

### `src/ui/viewer.rs` — écran de visionnage

`render_setup` permet au Viewer de coller le ticket et d’envoyer `UiCommand::ConnectWithTicket`.

`render_live` affiche le lecteur vidéo et le panneau de chat. Il dépend des événements que le backend envoie après la connexion.

### `src/ui/mod.rs` — composants UI partagés

Ce module contient des composants utilisés par le streamer et le Viewer :

- `render_multi_track_player` affiche les pistes vidéo et leurs textures ;
- `render_chat_panel` affiche les messages et permet d’en envoyer.

Le composant vidéo ne reçoit pas directement un flux réseau. Il reçoit des `VideoTrack` et des textures déjà préparées par `app.rs`.

### `src/ui/system_discovery.rs` — détection des périphériques et sources

Ce fichier détecte des caméras, microphones, écrans et fenêtres.

La détection n’est pas identique à la diffusion : repérer un écran ne signifie pas que HALO sait le publier. Le publisher HALO présent dans ce projet sait publier un fichier vidéo. Le partage d’écran ou de caméra nécessite une source vidéo en direct compatible.

## 3. Les fichiers HALO

Les chemins ci-dessous sont relatifs au dossier `halo`.

### `src/lib.rs` — API publique du crate

Ce fichier réexporte les fonctions et types que les autres crates peuvent utiliser, par exemple `Keypair`, `Publisher`, `subscribe` et les fonctions de ticket.

Quand une nouvelle fonctionnalité HALO doit être utilisée depuis OPSYS, elle doit généralement être rendue publique ici.

### `src/halo_core/keypair.rs` — identité du nœud

`Keypair` représente l’identité cryptographique du nœud HALO.

`Keypair::new()` charge ou crée la clé privée persistante. `node_id()` renvoie la clé publique utilisée comme identifiant du nœud dans le ticket.

La clé privée ne doit pas être partagée ni affichée.

### `src/halo_protocol/node.rs` — création et lecture des tickets

`encode_ticket` transforme l’identifiant du nœud et son adresse IP en ticket z-base32.

`decode_ticket` vérifie le ticket et en extrait sa version, son identifiant et son IP.

`parse_ticket` transforme le ticket en adresse réseau, en utilisant le port HALO par défaut.

Le Viewer utilise cette adresse pour savoir où tenter la connexion.

### `src/halo_core/publisher.rs` — publication vidéo

`Publisher::bind` vérifie le fichier, prépare QUIC/TLS et construit le ticket du publisher.

`Publisher::ticket()` renvoie le ticket à communiquer au Viewer.

`Publisher::run()` attend les abonnés et publie le flux via MoQ. FFmpeg convertit le fichier vidéo en fMP4 : un format contenant des fragments vidéo adaptés au transport.

La publication ne commence pas nécessairement à encoder la vidéo avant qu’un abonné soit connecté.

Le code peut utiliser la variable d’environnement `HALO_PUBLISHER_IP` pour choisir l’adresse qui sera inscrite dans le ticket. Cette adresse doit être joignable par le Viewer.

### `src/halo_core/subscriber.rs` — réception vidéo

`subscribe(addr, output)` se connecte au publisher avec QUIC/MoQ et écrit les données fMP4 reçues vers une sortie asynchrone.

HALO fournit donc des données fMP4, pas des pixels RGBA directement. OPSYS utilise FFmpeg dans `protocol_bridge.rs` pour décoder ces données avant de les envoyer au lecteur egui.

## 4. Comment suivre une image jusqu’à l’écran

Pour comprendre une image, suis son trajet :

1. HALO envoie un fragment fMP4.
2. `subscribe` écrit ce fragment dans l’entrée de FFmpeg.
3. FFmpeg décode une image et la produit au format RGBA.
4. `decode_frames` lit les octets de l’image et construit un `VideoTrack`.
5. `decode_frames` envoie un événement par le canal backend → interface.
6. `process_backend_events` reçoit l’événement et appelle `upload_track_texture`.
7. Le lecteur egui affiche la texture.

Si l’image n’apparaît pas, vérifie dans cet ordre :

- le publisher affiche-t-il un ticket ?
- le Viewer arrive-t-il à se connecter au ticket ?
- FFmpeg est-il installé sur la machine du Viewer ?
- reçoit-on `ViewerConnected` ou `StreamerPreviewFrame` ?
- l’interface reçoit-elle les événements et se repeint-elle régulièrement ?

## 5. Installation et test sur un autre ordinateur

Installer :

- Rust et Cargo ;
- FFmpeg ;
- les dépendances système nécessaires à eframe, audio et capture d’écran ;
- les dossiers `halo` et `opsys-desktop`, en conservant leur relation de chemins relatifs.

Vérifier la compilation :

```bash
cd opsys-desktop
cargo check
```

Démarrer le streamer :

```bash
HALO_PUBLISHER_IP=<adresse-joignable-du-streamer> cargo run
```

Copier le ticket affiché, puis lancer OPSYS sur la machine Viewer et saisir ce ticket.

Pour un test sur la même machine, `::1` peut être utilisé comme adresse loopback. `::1` ne fonctionne pas pour joindre un autre ordinateur. Sur deux machines, il faut une adresse réseau que le Viewer peut atteindre.

## 6. Limites à connaître

- Le lecteur reçoit une image de taille fixe 640 × 360 dans l’implémentation actuelle.
- L’audio n’est pas nécessairement décodé ou joué par le lecteur OPSYS.
- Le chat est un transport séparé du flux vidéo.
- La découverte d’un écran ou d’une caméra ne veut pas dire que cette source est publiée par HALO.
- Un ticket contenant une adresse IP inaccessible ne permet pas de se connecter.
- L’utilisation d’un ticket ne signifie pas à elle seule que le pair est authentifié.
