# Spell

## Stack
- Rust + Tauri 2.x (desktop app)
- Python (scripts/tools)
- Flutter (Android — Phase 2)

## Commands
- `cd desktop && cargo tauri dev`     — hot-reload dev
- `cd desktop && cargo tauri build`   — production build
- `cd desktop && cargo test`          — run tests
- `cargo clippy`                      — lint
- `bash setup.sh`                     — first-time setup (installs Rust, Tauri CLI, icons, builds)

## Conventions
- Rust: clippy clean, use `anyhow` for errors, no unwrap in prod
- All AI prompts in `shared/prompts/` — NOT hardcoded in Rust
- GROQ_API_KEY stored via settings UI → persisted in SQLite (never in code)
- Never commit .env files or API keys

## Project Structure
- `desktop/src-tauri/src/` — Rust source (main.rs, groq_client.rs, storage.rs)
- `desktop/src/`           — HTML/CSS/JS frontend (overlay.html, settings.html)
- `shared/prompts/`        — AI prompt templates
- `scripts/`               — Python helper scripts
- `setup.sh`               — one-shot setup script

## MVP Flow
1. App starts → tray icon ✨ in menu bar
2. User copies text → presses Cmd+Shift+F (Mac) / Ctrl+Shift+F (Win)
3. Overlay popup appears → pick Fix / Rephrase / Translate / Instruct
4. Groq API processes → result shown with Replace/Copy buttons
5. History saved to local SQLite
