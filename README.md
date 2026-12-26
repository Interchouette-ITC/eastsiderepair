# EastSideRepair

**FR.** EastSideRepair est un jeu d'apprentissage de bureau (Linux d'abord, aussi Windows et macOS) pour partir de zéro en électricité et arriver à la réparation de cartes graphiques. Marque : **Interchouette (ITC)**. Pas d'atelier réel, pas de fumée de plomb.

**EN.** EastSideRepair is a desktop learning game (Linux first, also Windows and macOS) that starts from zero electricity knowledge and moves into GPU board repair. Brand: **Interchouette (ITC)**. No real tools, no lead fumes.

## Contenu / Content

- Parcours **Bases de physique-chimie** (atomes, unités, formules, équations, flux et plomb).
- Plan 12 mois : jours 1 à 10 complets (cours + TD + QCM dès le jour 2), stubs pour la suite.
- Labo : simulateur loi d'Ohm et multimètre virtuel.
- Arcade : 7 cas de réparation, vues avant/arrière, outils, indices, score, succès.
- UI et contenus bilingues FR/EN (FR par défaut).
- Tuteur IA optionnel (URL Ollama), désactivé par défaut.

Les leçons et les cas sont des fichiers JSON dans `content/`. Ajouter une leçon = ajouter un fichier et recompiler.

## Prérequis Debian / Ubuntu

```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev pkg-config
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --locked --version "^2"
```

## Lancer l'app web / Run the web app

```bash
trunk serve --config crates/esr-ui/Trunk.toml
# http://127.0.0.1:1420
```

Build statique :

```bash
trunk build --config crates/esr-ui/Trunk.toml --release
# sortie : crates/esr-ui/dist
```

## Lancer l'app Tauri / Run the desktop app

```bash
cargo tauri dev
cargo tauri build
```

## Tests

```bash
cargo fmt --all
cargo clippy -p esr-core --all-targets -- -D warnings
cargo test -p esr-core
cargo clippy -p esr-ui --target wasm32-unknown-unknown -- -D warnings
```

## Architecture

- `crates/esr-core` : logique pure (cours, progression, circuit, jeu) + tests
- `crates/esr-ui` : Leptos CSR / WASM
- `src-tauri` : coque Tauri 2
- `content/` : données JSON

Interchouette / ITC
