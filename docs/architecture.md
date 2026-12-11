# Pomors architecture

Pomors is a Rust CLI with two entry points. The default command and `pomors start` run work and break sessions in an interactive terminal. `pomors stats` reads the completed-session log and writes summaries to standard output.

## Modules

| Module | Responsibility |
| --- | --- |
| [`src/main.rs`](../src/main.rs) | Parses arguments with `clap`, runs work/break cycles, handles terminal input and rendering with `crossterm`, sounds completion bells, and selects the stats view. |
| [`src/lib.rs`](../src/lib.rs) | Exposes the library modules and defines the shared `SessionKind` enum (`Work` or `Break`). |
| [`src/timer.rs`](../src/timer.rs) | Tracks the timer state and calculates elapsed time, remaining time, and progress from caller-supplied time. |
| [`src/storage.rs`](../src/storage.rs) | Resolves the log path, defines `SessionRecord`, and reads and appends JSON Lines records. |
| [`src/analytics.rs`](../src/analytics.rs) | Aggregates session counts and minutes and renders the monthly ASCII graph to a caller-supplied writer. |

```mermaid
flowchart LR
    CLI[CLI] --> Start[Default command or start]
    CLI --> Stats[stats]
    Start --> Timer[Interactive session loop]
    Timer -->|Completed| Completion[Ring three bells and append record]
    Timer -->|Quit| Exit[Exit without a record for that session]
    Completion --> Log[(sessions.jsonl)]
    Stats --> Load[Load log]
    Log --> Load
    Load --> Analytics[Aggregate sessions]
    Analytics --> Output[Text summaries or monthly graph]
```

## Timer and terminal

The CLI accepts positive integer values for work minutes, break minutes, and cycle count. Each cycle runs `Work` followed by `Break`. Each session creates a fresh `Timer` and supplies elapsed time from a monotonic `Instant`. The timer starts in `Running`, freezes accrued time in `Paused`, and resumes from that accrued time. It enters `Complete` when active elapsed time reaches the configured duration. The timer state machine can be tested with explicit `Duration` values.

The CLI uses raw mode to receive keystrokes without Enter. It renders the session kind, cycle, progress bar, remaining time, and pause status, then polls for keyboard events with a 100 ms timeout. Space and `p` toggle pause, `r` resumes, and `q`, Esc, or Ctrl+C exits the run. A guard restores the cursor and disables raw mode as the session loop exits, including when an error propagates.

After the session loop returns successfully with a completed timer, the CLI sends three terminal bell characters (`\x07`), captures a local timestamp with a fixed offset, and appends the record. It reports success after the append succeeds. The terminal controls whether the bell is audible. Quitting mid-session preserves records already written for earlier sessions.

## Session storage

`dirs::config_dir()` supplies the OS user configuration directory. The log lives at `pomors/sessions.jsonl` under that directory. The first successful append creates the file and any missing parent directories. Each line contains a JSON object.

```json
{"timestamp":"2026-10-02T12:00:00+02:00","kind":"Work","duration_minutes":25}
```

| Field | Meaning |
| --- | --- |
| `timestamp` | RFC 3339 timestamp recorded at completion, including the local UTC offset. |
| `kind` | `Work` or `Break`. |
| `duration_minutes` | Configured session length in whole minutes. Writes require a positive value. |

Loading a missing log returns an empty history. A line that cannot be decoded as a session record stops the read and reports the log path and one-based line number. File I/O errors include the affected path.

## Analytics

`stats` loads the log once and builds overall, daily, and monthly summaries in a single pass. Each summary tracks work and break counts and minutes. Daily and monthly keys come from the calendar date at the stored offset, so a session keeps its original date when viewed from another time zone. The `BTreeMap` keys keep daily and monthly rows in chronological order.

The default view prints the overall, daily, and monthly summaries. `stats --graph` displays only months with records and scales all ASCII bars against the largest combined work and break total. Each row also shows exact minutes and session count. When standard output is redirected, the graph uses a fixed 40-character bar width.
