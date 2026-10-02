# AGENTS.md — Developer & AI Instructions for Pomors

This document defines the architecture, project requirements, code style, safety rules, and workflows for **Pomors**—a cross-platform CLI Pomodoro timer written in Rust.

---

## 1. Project Overview

* **Name:** `Pomors`
* **Language:** Rust (2021 edition or later)
* **Platforms:** macOS, Linux, Windows (PowerShell/CMD/WSL)
* **License:** ISC
* **Goal:** A reliable, maintainable, lightweight terminal-based Pomodoro timer with session logging, audio alerts, and interactive controls.

---

## 2. Core Functional Requirements

1. **Timer Engine:**
   * Default work session: **25 minutes**.
   * Default break session: **5 minutes**.
   * Configurable via CLI flags (e.g., `-w 25`, `-b 5`).
   * Interactive pause/resume controls (e.g., Spacebar or `p`/`r`).
   * Terminal Progress Bar indicating elapsed vs. remaining time.
   * Audio feedback: Produce **3 beeps** at session completion (using cross-platform terminal bell `\x07` or native audio where available).

2. **Session Logging & Analytics:**
   * Store completed sessions in a user data directory (OS-compliant path via `dirs` crate: `~/.config/pomors/` or `%APPDATA%\pomors\`).
   * Log schema: ISO-8601 Timestamp, Type (Work/Break), Duration (minutes).
   * Analytics view: Show total sessions and time spent grouped by **daily** and **monthly** summaries.

3. **Installer & Scripts:**
   * `install.sh` / `uninstall.sh`: Cross-platform Bash installer script supporting macOS and Linux environments.

4. **Documentation & Metadata:**
   * Semantic Versioning (`0.1.0` starting point in `Cargo.toml`).
   * `README.md` with badges, installation guide, usage examples, and configuration reference.
   * `LICENSE` file containing the **ISC License**.

---

## 3. Rust Code Quality & Architecture Rules

* **Idiomatic Rust:** Follow standard Rust API guidelines. Enforce strict type safety and clear domain boundaries.
* **Error Handling:** Use `thiserror` for library error types or `anyhow` for CLI app entry point error propagation. Never call `unwrap()` or `expect()` in production code paths unless proven invariant by local code structure.
* **CLI Architecture:**
  * Use `clap` (v4+) with derive macros for argument parsing.
  * Use `crossterm` / `indicatif` or `ratatui` for terminal UI, keyboard event handling, and progress visualization.
* **Cross-Platform Storage:** Never hardcode file paths like `/home/` or `/Users/`. Always use cross-platform path resolution via standard libraries or standard crates (`dirs`).
* **Audio Strategy:** Standard terminal bell (`\x07`) as a lightweight fallback; optional native beep handling. Avoid heavy C-bindings audio drivers if they break cross-compilation.

---

## 4. Testing & Verification Requirements

* **Unit Testing:** Write modular tests for timer logic, session storage parsing, and analytics calculations.
* **Property/Integration Tests:** Mock time inputs where needed to ensure timer state machines handle start/pause/resume transitions predictably.
* **Check Commands:** All generated code must pass:
  * `cargo check`
  * `cargo clippy -- -D warnings`
  * `cargo fmt -- --check`
  * `cargo test`

---

## 5. Instructions for AI Coding Agents

1. **Incremental Execution:** Build features modularly:
   * **Step 1:** Cargo project setup, CLI argument parser (`clap`), ISC license.
   * **Step 2:** Core timer loop state machine with pause/resume and unit tests.
   * **Step 3:** Terminal UI rendering (progress bar + keyboard event listener).
   * **Step 4:** Session persistence & daily/monthly analytics viewer.
   * **Step 5:** Beep notifications + cross-platform installer scripts (`install.sh`).
   * **Step 6:** Complete `README.md`.
2. **Do Not Overwrite Unrelated Code:** Work strictly within the requested module boundaries.
3. **Always Check Portability:** Verify that terminal inputs and path resolutions work seamlessly across Linux, macOS, and Windows.
4. **Safety First:** Validate all file IO operations when creating or reading log files.