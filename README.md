# EastSideRepair

**FR.** EastSideRepair est un jeu d'apprentissage de bureau (Linux d'abord, aussi Windows et macOS) pour apprendre l'électronique depuis zéro, puis la réparation de cartes graphiques. Marque **Interchouette (ITC)**. Pas d'outils réels, pas de fumée de plomb.

**EN.** EastSideRepair is a desktop learning game (Linux first, also Windows/macOS) that teaches electronics from zero, then GPU board-level repair. Brand **Interchouette (ITC)**. No real tools, no lead fumes.

Stack: Rust, Tauri 2, Leptos (WASM, CSR), Trunk. The same frontend builds as a plain web app.

## Ce que contient cette version / What this build includes

- Piste **Bases de physique-chimie** (3 leçons)
- **Jour 1** (électricité, Ohm, puissance) et **Jour 2** (série/parallèle) avec QCM de rappel
- Labo : simulateur loi d'Ohm + multimètre virtuel
- Atelier : 5 cas complets (court 12 V, condo VRAM, PWM mort, BGA fissuré, BIOS corrompu)
- 10 modèles GPU, faces avant/arrière, outils, indices, score, succès
- Tuteur IA optionnel (URL Ollama), désactivé par défaut
- Jalons pour le reste du plan 12 mois

## Debian / Ubuntu

```bash
sudo apt update
sudo apt install -y build-essential pkg-config curl \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev patchelf libxdo-dev libssl-dev

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --locked
```

### Web (WASM)

```bash
trunk serve --config crates/esr-ui/Trunk.toml
# http://127.0.0.1:1420
trunk build --release --config crates/esr-ui/Trunk.toml
# sortie / output: dist/
```

### Application Tauri

```bash
cargo tauri dev
cargo tauri build
```

### Tests

```bash
cargo fmt --all -- --check
cargo clippy -p esr-core --all-targets -- -D warnings
cargo clippy -p esr-ui --target wasm32-unknown-unknown -- -D warnings
cargo test -p esr-core
```

## Windows / macOS

Install Rust, Trunk, and the Tauri prerequisites for your OS ([Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/)), then the same `trunk` and `cargo tauri` commands.

## Licence

MIT · Interchouette / ITC
