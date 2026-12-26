# EastSideRepair

**FR.** EastSideRepair est un jeu d'apprentissage de bureau pour apprendre l'électronique depuis zéro, puis la réparation de cartes graphiques. Marque **Interchouette (ITC)**. Pas d'outils réels, pas de fumée de plomb.

**EN.** EastSideRepair is a desktop learning game that teaches electronics from zero, then GPU board-level repair. Brand **Interchouette (ITC)**. No real tools, no lead fumes.

## Stack

- `esr-core` : logique pure Rust, cas NorthWestRepair, score, tests.
- Coquille **Tauri 2 + Leptos** : menus, cours, TD, QCM, progression, choix des cas, debriefs.
- Établi **Makepad** (`esr-bench`) : carte GPU 3D, outils, multimètre, injection, caméra thermique, air chaud.

Prototype : l'établi Makepad natif s'ouvre et se manipule sous Linux/X11. Le build WASM Makepad compile, mais au chargement il panique (`no filesystem on this platform`, `std::env::temp_dir`) et l'iframe reste noire. L'application de bureau lance donc l'établi comme fenêtre native. Dans le navigateur, l'établi 2D Leptos reste jouable.

## Ce que contient cette version / What this build includes

- Bases de physique-chimie, Jour 1, Jour 2 avec QCM d'ouverture
- Niveau 0 : mesurer R0 et calculer le courant
- 15 cas jouables : NWR-001, NWR-048, NWR-002, NWR-019, NWR-013, NWR-042, NWR-071, NWR-025, NWR-033, NWR-044, NWR-035, NWR-015, NWR-038, NWR-050, NWR-040
- Catalogue de recherche : `content/research/nwr/` (83 cas). Les champs nuls restent inconnus.

## Lancer sur deb

Session de demain : cours, puis TD, puis jeu. Sur Debian 12 (bookworm), affichage X11.

Le `rustc` de Debian 12 est 1.63 : trop ancien. Installer Rust stable avec rustup, pas le paquet `rustc` de la distribution. Tauri 2 demande au moins Rust 1.77.

```bash
sudo apt update
sudo apt install -y build-essential pkg-config clang curl ca-certificates \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev patchelf libxdo-dev libssl-dev \
  libx11-dev libxcursor-dev libxkbcommon-dev libxrandr-dev libxi-dev \
  libgl1-mesa-dev libegl1-mesa-dev libasound2-dev libpulse-dev libdrm-dev \
  libwayland-dev xdotool ffmpeg

# Si rustup n'est pas déjà installé :
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup default stable
rustc --version

rustup target add wasm32-unknown-unknown
cargo install trunk --locked --version 0.21.8
cargo install tauri-cli --locked --version 2.13.1

# Cours dans le navigateur
unset NO_COLOR
trunk serve --config crates/esr-ui/Trunk.toml
# http://127.0.0.1:1420  — Bases, Jour 1, Jour 2

# Établi 3D, Niveau 0 puis un cas
cargo build -p esr-bench
./target/debug/esr-bench --case niveau-0
./target/debug/esr-bench --screens 1 --case nwr-001

# Application Tauri (cours + bouton Ouvrir l'établi 3D)
cargo build -p esr-bench
cargo tauri dev
```

`xdotool` place les fenêtres de l'établi sur X11. S'il manque, l'établi s'ouvre quand même, sans replacement automatique. `ffmpeg` fournit `ffplay` pour les sons ; sans périphérique audio, l'établi continue en silence. `libwebkit2gtk-4.1-dev` est requis par Tauri.

### Build release

Le profil debug de Makepad peut être lent sur un GPU ancien. Pour l'établi :

```bash
cargo build --release -p esr-bench
./target/release/esr-bench --case niveau-0
# GPU ancien, ou rendu logiciel :
LIBGL_ALWAYS_SOFTWARE=1 ./target/release/esr-bench --low --case niveau-0
# Puis l'application de bureau, qui préfère l'établi release s'il est déjà compilé :
cargo tauri dev
```

`--low`, ou `LIBGL_ALWAYS_SOFTWARE=1`, réduit les particules et la caméra thermique. `esr-bench` active aussi ce mode tout seul si `LIBGL_ALWAYS_SOFTWARE=1`.

## Debian / Ubuntu

```bash
sudo apt update
sudo apt install -y build-essential pkg-config clang curl ca-certificates \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev patchelf libxdo-dev libssl-dev \
  libx11-dev libxcursor-dev libxkbcommon-dev libxrandr-dev libxi-dev \
  libgl1-mesa-dev libegl1-mesa-dev libasound2-dev libpulse-dev libdrm-dev \
  libwayland-dev xdotool ffmpeg

rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --locked
cargo install --git https://github.com/makepad/makepad --branch main cargo-makepad --locked
cargo makepad wasm install-toolchain
```

### Cours (Leptos)

```bash
unset NO_COLOR
trunk serve --config crates/esr-ui/Trunk.toml
# http://127.0.0.1:1420
```

### Établi 3D (Makepad, natif)

```bash
ESR_CASE=nwr-001 cargo run -p esr-bench
# 1, 2 ou 3 fenêtres / windows. `--screens 3` ouvre la carte, le rack et le boardview.
cargo run -p esr-bench -- --screens 3 --case nwr-001
```

### Application Tauri

```bash
cargo build -p esr-bench
cargo tauri dev
```

Depuis un cas, **Ouvrir l'établi 3D** lance `esr-bench`. Le nombre d'écrans se choisit à côté du bouton et dans Réglages.

Makepad opens one native window per screen from the same process, so the session in `esr-core` stays shared. Window positions are written to `~/.config/eastsiderepair/bench-layout.json`. A portrait window keeps the board usable: the tool column stays narrow and the board fills the rest.

### WASM Makepad (prototype, ne démarre pas encore)

```bash
cargo makepad wasm build -p esr-bench --release
# sortie : target/makepad-wasm-app/release/esr-bench
# servir avec Cross-Origin-Opener-Policy et Cross-Origin-Embedder-Policy
```

### Tests

```bash
cargo fmt --all -- --check
cargo clippy -p esr-core --all-targets -- -D warnings
cargo clippy -p esr-ui --target wasm32-unknown-unknown -- -D warnings
cargo test -p esr-core
```

GitHub Actions may not start on this organisation while billing or the spending limit blocks runners. Local checks are the ones that count until that is fixed.

## Sons / Sounds

Les effets (bip multimètre, souffle d'air chaud, blip, fanfare de POST) sont générés par `esr-bench` au démarrage. Aucun échantillon tiers. Bouton **Son** pour couper.

The bench generates its own sound effects at startup. No third-party samples. Use the **Son** button to mute.

## Licence

MIT · Interchouette / ITC
