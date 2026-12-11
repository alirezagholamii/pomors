# AGENTS.md

Pomors is a lightweight Pomodoro timer for macOS, Linux, and Windows. It uses Rust 2021 and the ISC license. See [README.md](README.md) for installation and usage and [docs/architecture.md](docs/architecture.md) for module responsibilities, runtime behavior, and the session log format.

## Behavior to preserve

- `pomors` and `pomors start` run one work session followed by one break by default. `-w` (`--work`), `-b` (`--break`), and `-c` (`--cycles`) accept positive integers and default to 25 minutes, 5 minutes, and one cycle.
- The timer requires interactive input and output. Show progress and remaining time. Space and `p` toggle pause, `r` resumes, and `q`, Esc, or Ctrl+C quits. Paused time does not count toward the session.
- Emit three terminal bells at completion and log each completed session. Quitting discards the active incomplete session and preserves previously completed sessions.
- Store history as JSON Lines at `pomors/sessions.jsonl` under the OS user configuration directory from `dirs::config_dir()`. Preserve compatibility with existing records when changing storage.
- `pomors stats` shows overall, daily, and monthly counts and minutes with a work/break breakdown. Group records by the local calendar date in their stored timestamps. `pomors stats --graph` shows monthly totals as a plain ASCII bar chart and supports redirected output.
- Keep the Bash installer and uninstaller usable on macOS and Linux. Windows users can install through Cargo. Preserve session history on uninstall.

## Implementation guidelines

- Keep CLI parsing, terminal I/O, and orchestration in `src/main.rs`. Use `clap` derive for arguments and `crossterm` for terminal handling.
- Keep timer state transitions in `src/timer.rs`. Pass monotonic elapsed time into the state machine so it can be tested deterministically. Restore raw mode and cursor state on normal exits and handled errors.
- Keep session file I/O and serialization in `src/storage.rs` and aggregation in `src/analytics.rs`. Use `SessionKind` from `src/lib.rs` across modules.
- Validate file operations and propagate errors with enough context to diagnose them. Use `thiserror` for library error types and `anyhow` for CLI error propagation. Use `unwrap()` or `expect()` in production only when the invariant is evident from the surrounding code.
- Resolve user paths with `dirs` and join components with `Path` or `PathBuf`. Check platform-specific effects when changing paths, terminal behavior, or installation. Retain the terminal bell as the portable fallback if adding native audio.
- Keep changes within the requested scope. Update the README when user-facing behavior changes and the architecture guide when module boundaries, control flow, or data formats change. Use semantic versioning for `Cargo.toml`.

## Verification

Cover changes to timer transitions, storage parsing, and analytics with focused tests. Use explicit time inputs for timer tests and temporary files for storage tests. Add integration or property tests when they cover behavior missed by unit tests.

Run these checks for Rust changes.

```sh
cargo check
cargo clippy -- -D warnings
cargo fmt -- --check
cargo test
```

When changing terminal interaction, paths, or install scripts, verify affected platform behavior and report platforms you could not exercise.
