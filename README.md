# Pomors

![Rust 2021](https://img.shields.io/badge/Rust-2021-orange)
![ISC License](https://img.shields.io/badge/license-ISC-blue)

Pomors is a terminal Pomodoro timer for macOS, Linux, and Windows. It shows a live progress bar, accepts pause and resume keys, sounds terminal bells at completion, and records completed work and break sessions for daily and monthly summaries.

## Install

Install [Rust and Cargo](https://rustup.rs/), then from this repository:

```sh
cargo install --path .
```

On macOS or Linux, you can also run `./install.sh`. Use `./uninstall.sh` to remove the installed binary. On Windows, use `cargo install --path .` in PowerShell or CMD. The executable is installed in Cargo's `bin` directory, which must be on your `PATH`.

For local development, replace `pomors` in the examples below with `cargo run --`.

## Use

```sh
pomors                      # One 25-minute work session and one 5-minute break
pomors -w 45 -b 10          # Custom durations in minutes
pomors -c 4                # Four work/break cycles
pomors start -w 20 -b 5    # Explicit start command
pomors mind                # One-minute mindfulness timer without logging
pomors stats               # Completed sessions, by day and month
pomors stats --graph       # Monthly bar graph of completed minutes
pomors --help
```

During a timer, press **Space** or **p** to pause or resume, **r** to resume, and **q**, **Esc**, or **Ctrl+C** to quit. An incomplete session is not logged. The timer requires an interactive terminal. Terminal bells may be muted by your terminal settings.

Pomors rings one bell at the end of a mindfulness session. Mindfulness sessions never appear in your history or stats.

Use `pomors stats --graph` to compare recorded months by total work and break minutes. Bars share a scale, and each row includes the exact minutes and session count. Months without logs are omitted. The graph uses plain ASCII and also works when redirected to a file.

```text
Monthly logs (work + break minutes)
Bars share a scale; longest bar = 120 min.

2026-09 |####################                    | 60 min / 4 sessions
2026-10 |########################################| 120 min / 8 sessions
```

## Configuration and data

| Option | Default | Meaning |
| --- | ---: | --- |
| `-w`, `--work` | 25 | Work minutes per cycle; positive integer |
| `-b`, `--break` | 5 | Break minutes per cycle; positive integer |
| `-c`, `--cycles` | 1 | Number of work/break cycles; positive integer |

There is no configuration file. Completed work and break sessions are appended as JSON Lines to `pomors/sessions.jsonl` under the OS user configuration directory resolved by the [`dirs`](https://crates.io/crates/dirs) crate (for example, `~/.config/pomors/` on many Linux systems and `%APPDATA%\pomors\` on Windows). Each record contains an RFC 3339 timestamp with offset, a `Work` or `Break` type, and duration in minutes. `pomors stats` groups records by the local date stored in each timestamp.

## Development

```sh
cargo check
cargo clippy -- -D warnings
cargo fmt -- --check
cargo test
```

## License

ISC. See [LICENSE](LICENSE).
