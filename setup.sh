#!/usr/bin/env bash
# Spell Desktop — One-shot setup script
# Installs Rust, Tauri CLI, generates icons, and builds the app.
set -e

BOLD='\033[1m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
RESET='\033[0m'

step() { echo -e "\n${CYAN}▶ $1${RESET}"; }
ok()   { echo -e "${GREEN}✓ $1${RESET}"; }
warn() { echo -e "${YELLOW}⚠ $1${RESET}"; }

echo -e "${BOLD}✨ Spell Desktop Setup${RESET}"
echo "================================"

# ── 1. Rust ────────────────────────────────────────────────────────
step "Checking Rust / Cargo..."
if ! command -v cargo &>/dev/null; then
  if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
  fi
fi

if ! command -v cargo &>/dev/null; then
  step "Installing Rust via rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path
  source "$HOME/.cargo/env"
  ok "Rust installed: $(rustc --version)"
else
  ok "Rust found: $(rustc --version)"
fi

# ── 2. macOS system deps ───────────────────────────────────────────
if [[ "$(uname)" == "Darwin" ]]; then
  step "Checking macOS dependencies..."
  if ! xcode-select -p &>/dev/null; then
    warn "Xcode Command Line Tools not found. Installing..."
    xcode-select --install
    echo "  Re-run this script after installation completes."
    exit 1
  fi
  ok "Xcode CLT: $(xcode-select -p)"
fi

# ── 3. Tauri CLI ───────────────────────────────────────────────────
step "Installing Tauri CLI v2..."
cargo install tauri-cli --version "^2" --locked 2>/dev/null || \
  cargo install tauri-cli --version "^2"
ok "Tauri CLI: $(cargo tauri --version)"

# ── 4. Generate icons ──────────────────────────────────────────────
step "Generating app icons..."
python3 scripts/gen_icons.py
cd desktop
cargo tauri icon src-tauri/icons/source.png
cd ..
ok "Icons generated"

# ── 5. Build ───────────────────────────────────────────────────────
step "Building Spell Desktop (this takes ~2-5 minutes first time)..."
cd desktop
cargo tauri build
cd ..

# ── Done ───────────────────────────────────────────────────────────
echo ""
echo -e "${BOLD}${GREEN}✨ Spell built successfully!${RESET}"
echo ""
echo "Next steps:"
echo "  1. Open Spell (find it in desktop/target/release/bundle/)"
echo "  2. The ✨ icon appears in your menu bar"
echo "  3. Click it → Settings → add your Groq API key"
echo "     Get free key: https://console.groq.com/keys"
echo "  4. Copy any text → press Cmd+Shift+F → select action"
echo ""
echo "For development (hot-reload):"
echo "  cd desktop && cargo tauri dev"
