# OPSYS Desktop

OPSYS Desktop est une application Rust pour publier et regarder des vidéos avec le protocole HALO.

## Fonctionnalités actuelles

- Publier un fichier vidéo depuis l’écran Streamer.
- Diffuser une caméra Linux compatible V4L2 depuis l’écran Streamer.
- Sélectionner un microphone avant la diffusion et l’activer au démarrage ou plus tard.
- Activer ou couper le microphone pendant une diffusion sans interrompre la vidéo.
- Afficher et copier le ticket HALO de la diffusion.
- Rejoindre une diffusion depuis l’écran Viewer avec un ticket.
- Voir la vidéo dans le Viewer et afficher un aperçu local chez le Streamer.
- Envoyer des messages de chat entre les participants.

Le partage d’écran n’est pas encore pris en charge.

## Prérequis

### Matériel et logiciels

- Un PC Debian/Linux avec une session graphique.
- Une connexion réseau entre le Streamer et les Viewers.
- Rust et Cargo, version stable récente. Le crate HALO utilise Rust Edition 2024.
- FFmpeg, nécessaire à l’encodage et au décodage vidéo.
- Un périphérique audio d’entrée pour diffuser sa voix et un périphérique de sortie pour l’entendre.
- Pour la caméra, une caméra V4L2 sous Linux et les droits d’accès à son périphérique (`/dev/video*`).
- Les bibliothèques système pour compiler l’interface graphique, l’audio et la capture d’écran.

### Installer les dépendances sur Debian/Ubuntu

```bash
sudo apt update
sudo apt install -y \
  build-essential \
  pkg-config \
  curl \
  ffmpeg \
  libasound2-dev \
  libdbus-1-dev \
  libegl1-mesa-dev \
  libgl1-mesa-dev \
  libwayland-dev \
  libx11-dev \
  libx11-xcb-dev \
  libxcb1-dev \
  libxcb-randr0-dev \
  libxcb-render0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  libxcb-xinerama0-dev \
  libxcursor-dev \
  libxi-dev \
  libxinerama-dev \
  libxkbcommon-dev \
  libxkbcommon-x11-dev \
  libxrandr-dev
```

Les noms de certains paquets peuvent varier selon la version de Debian ou Ubuntu.

### Installer Rust

Si Rust n’est pas déjà installé :

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Recharge ensuite la configuration du shell, ou ouvre un nouveau terminal, puis vérifie :

```bash
rustc --version
cargo --version
```

Une version stable récente est nécessaire, car le crate HALO utilise l’édition Rust 2024.

### Vérifier FFmpeg

```bash
ffmpeg -version
```

FFmpeg doit être disponible dans le `PATH` des comptes qui lancent OPSYS. Pour vérifier que l’encodeur H.264 est présent :

```bash
ffmpeg -hide_banner -encoders | grep libx264
```

## Préparer le dossier du projet

Le projet desktop utilise HALO comme dépendance locale :

```toml
halo = { path = "../halo" }
```

Les dossiers doivent donc rester côte à côte :

```text
Master_project/
├── halo/
└── opsys-desktop/
```

Copie ou clone les deux dossiers en conservant cette structure.

## Compiler et lancer

```bash
cd opsys-desktop
cargo check
cargo run
```

La première compilation télécharge et compile les dépendances Rust ; elle peut prendre plusieurs minutes.

## Démarrer une diffusion

1. Lance OPSYS.
2. Choisis le mode Streamer.
3. Choisis « Fichier vidéo » pour sélectionner un fichier, ou « Caméra (Linux) » pour sélectionner un périphérique V4L2.
4. Choisis éventuellement un microphone. Il reste coupé par défaut; coche « Activer au démarrage » si tu veux l’activer immédiatement.
5. Clique sur le bouton de démarrage.
6. Copie le ticket affiché dans l’application.
7. Pendant la diffusion, utilise le bouton avec l’icône du microphone sous l’aperçu caméra pour l’activer ou le couper sans reconnecter les spectateurs.
8. Garde OPSYS ouvert pendant toute la diffusion.

HALO utilise FFmpeg pour préparer la vidéo et l’audio. En mode caméra, FFmpeg ouvre le périphérique V4L2 à 640x480 et 30 images/seconde avec des buffers réduits pour limiter la latence. Lorsqu’un microphone sélectionné est coupé, un flux silencieux est envoyé afin que les spectateurs n’aient pas à se reconnecter lorsqu’il est réactivé.

## Rejoindre une diffusion

1. Lance OPSYS sur l’ordinateur Viewer.
2. Choisis le mode Viewer.
3. Colle le ticket fourni par le Streamer.
4. Clique sur le bouton de connexion.

FFmpeg doit également être installé sur l’ordinateur Viewer : OPSYS l’utilise pour décoder la vidéo et l’audio du flux reçu.

## Réseau et ticket HALO

Sur l’écran d’accueil, renseigne le champ **Serveur HALO Discovery** avec la même adresse sur le Streamer et le Viewer. Laisse-le vide pour tenter une connexion directe via le ticket. La variable `HALO_DISCOVERY_ADDR` peut aussi préremplir ce champ au lancement.

Exemple de préremplissage depuis le terminal :

```bash
HALO_DISCOVERY_ADDR="[ADRESSE_IPV6_DU_SERVEUR]:4444" cargo run
```

Le serveur doit prendre en charge les messages `Register` et `ConnectRequest` de HALO. Un serveur qui répond uniquement à `Probe` ne suffit pas pour le rendez-vous peer-to-peer. Il échange les adresses et notifications de connexion; vidéo et audio restent directes entre les participants.

Les connexions HALO utilisent :

- UDP `4443` pour la vidéo HALO sur QUIC ;
- TCP `4443` pour le chat HALO.

Le serveur de découverte doit être joignable en UDP `4444`. Les participants utilisent UDP `4443` pour QUIC/MoQ et TCP `4443` pour le chat. Le hole punching est UDP; la connexion de chat TCP peut toujours nécessiter une règle de pare-feu ou une route accessible.

Pour choisir explicitement l’adresse IP inscrite dans le ticket :

```bash
HALO_PUBLISHER_IP=ADRESSE_IP_JOIGNABLE cargo run
```

Remplace `ADRESSE_IP_JOIGNABLE` par l’adresse que le Viewer peut réellement atteindre. Par exemple, sur le réseau local, il peut s’agir de l’adresse LAN du Streamer.

`::1` est l’adresse de retour vers la machine locale. Elle convient uniquement lorsque le publisher et le Viewer tournent sur le même ordinateur ; elle ne permet pas à un autre ordinateur de se connecter.

Pour afficher les adresses disponibles sur Linux :

```bash
ip addr
```

## Identité HALO

HALO crée ou recharge un fichier `node.key` dans le répertoire courant pour conserver l’identité du nœud. Ne partage pas ce fichier et ne le publie pas dans un dépôt public.

## Dépannage

### `cargo check` échoue avec une bibliothèque système manquante

Relis la liste des paquets Debian/Ubuntu ci-dessus, installe le paquet indiqué par l’erreur, puis relance :

```bash
cargo check
```

### OPSYS ne trouve pas FFmpeg

Vérifie :

```bash
which ffmpeg
ffmpeg -version
```

Si la commande est absente, installe le paquet `ffmpeg`.

### Le ticket est affiché mais le Viewer ne se connecte pas

Vérifie :

- que le Streamer reste lancé ;
- que le ticket est copié en entier ;
- que Streamer et Viewer utilisent la même adresse de découverte si le rendez-vous est activé ;
- que le serveur supporte `Register` et `ConnectRequest` ;
- que le port `4443` est autorisé en UDP et TCP ;
- que `HALO_PUBLISHER_IP` n’est pas réglé sur `::1` si le Viewer est sur un autre ordinateur.

### L’aperçu Streamer reste vide

L’aperçu local s’abonne au publisher comme un Viewer. Il faut donc que le publisher soit lancé, que FFmpeg fonctionne et que l’adresse du ticket soit joignable depuis la même machine. Pour un test local, `HALO_PUBLISHER_IP=::1` peut être utilisé.

## Outils facultatifs

`halo-cli` est pratique pour tester le protocole indépendamment de l’interface OPSYS. Il n’est pas requis pour utiliser le Viewer intégré.

Si tu veux également utiliser `halo-cli` :

```bash
cd ../halo-cli
cargo check
```