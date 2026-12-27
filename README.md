# YouTubeGo

Imported from a zip archive. Despite the name, the code does not implement anything YouTube-related: the contents are a stylized cyberpunk landing page with a simulated "scan" progress animation, alongside Docker/fix scripts and a Rust backend sketch.

## What's inside

- `app/` — Vite + React + TypeScript single-page site (`App.tsx`): dark landing page with an animated fake scan progress bar. Includes a `dist/` build output and thumbnail images.
- `app/Cargo.toml` — a small Rust Rocket project (`guard-backend`) with serde/serde_json; not wired into the frontend.
- `app/docker_run_now.sh`, `app/fix_docker.sh`, `app/app_fix.txt`, `app/app_final_fix.txt`, `app/handleScan_new.txt` — fix/diagnostic notes and scripts.

## Run

The frontend is a standard Vite app (`npm run dev` from `app/`). The Rust backend builds with `cargo` but has no documented run steps.

## Status

Early scratch work — the landing page UI exists, but the scan is simulated client-side and nothing beyond it is implemented.
