# OPSYS

Application bureau cross-platform écrite en **Rust** avec **eframe / egui** pour le streaming et le visionnage P2P basse latence (**protocole HALO**), intégrant une découverte dynamique du matériel, le partage d'écran/fenêtres et un lecteur multi-flux avec tchat intégré.

---

## Fonctionnalités

* **Accueil adaptatif (`Home`)** : mise en page responsive avec thème personnalisé HALO, accès rapide aux modes **Viewer** et **Streamer**.
* **Mode Viewer** :
  * Connexion via un ticket HALO (avec gestion des erreurs et état de connexion).
  * **Vue multi-flux** : affichage d'un écran sélectionné à la fois ou d'une grille **« Tous les écrans »** sans rognage, avec passage en plein écran au clic sur une vignette.
  * **Tchat en direct** : panneau latéral (sur écran large) ou inférieur (sur écran compact) avec envoi par clic ou touche `Entrée`.
* **Mode Streamer** :
  * Choix de la visibilité (**Privé** avec ticket ou **Public**) et copie du ticket en direct.
  * **Découverte matérielle dynamique** : détection des caméras via `/sys/class/video4linux` (avec filtrage des doublons et capteurs IR) et des microphones via `cpal`, avec bouton d'actualisation et sélection manuelle (aucune case cochée par défaut).
  * **Partage d'écran / fenêtres / applications** : énumération des écrans et fenêtres ouvertes via `xcap`.
  * **Importation de fichier vidéo** : sélection directe d'un fichier sur l'ordinateur via `rfd::FileDialog`.

---

## Stack technique

* **Langage** : Rust
* **Interface graphique** : `eframe` / `egui` (`0.29`)
* **Audio** : `cpal` (ALSA / PipeWire)
* **Capture d'écrans et fenêtres** : `xcap`
* **Sélecteur de fichiers natif** : `rfd`

---

## Prérequis système (Debian / Linux)

Sur Debian/Linux, installe les dépendances système nécessaires à la compilation audio et graphique :

```bash
sudo apt update && sudo apt install -y pkg-config libasound2-dev
