use anyhow::{Context, Result};
use chrono::Local;
use clap::{Parser, Subcommand};
use crossterm::cursor::{Hide, MoveToColumn, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, Clear, ClearType};
use crossterm::{execute, queue};
use pomors::analytics::{Analytics, Summary};
use pomors::storage::{self, SessionRecord};
use pomors::timer::{Timer, TimerState};
use pomors::SessionKind;
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(name = "pomors", version, about = "A terminal Pomodoro timer")]
struct Cli {
    #[arg(short = 'w', long = "work", default_value_t = 25, value_parser = clap::value_parser!(u32).range(1..), global = true, help = "Work session length in minutes")]
    work_minutes: u32,
    #[arg(short = 'b', long = "break", default_value_t = 5, value_parser = clap::value_parser!(u32).range(1..), global = true, help = "Break session length in minutes")]
    break_minutes: u32,
    #[arg(short = 'c', long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..), global = true, help = "Number of work and break cycles")]
    cycles: u32,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run work and break sessions (the default)
    Start,
    /// Run a one-minute mindfulness session without logging it
    Mind,
    /// Show daily and monthly session totals
    Stats {
        /// Show a monthly bar graph of completed work and break minutes
        #[arg(long)]
        graph: bool,
    },
}

struct RawModeGuard;

impl RawModeGuard {
    fn enter() -> Result<Self> {
        terminal::enable_raw_mode().context("could not enable terminal raw mode")?;
        if let Err(error) = execute!(io::stdout(), Hide) {
            let _ = terminal::disable_raw_mode();
            return Err(error).context("could not hide cursor");
        }
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            Show,
            MoveToColumn(0),
            Clear(ClearType::CurrentLine)
        );
        let _ = terminal::disable_raw_mode();
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if let Some(Command::Stats { graph }) = cli.command {
        return print_stats(&storage::default_log_path()?, graph);
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        anyhow::bail!("an interactive terminal is required to run the timer");
    }
    if let Some(Command::Mind) = cli.command {
        if run_session("Mindfulness", Duration::from_secs(60))? {
            ring_bell(&mut io::stdout())?;
            println!("Mindfulness session complete.");
        } else {
            println!("Mindfulness session stopped.");
        }
        return Ok(());
    }

    let path = storage::default_log_path()?;
    for cycle in 1..=cli.cycles {
        for (kind, minutes) in [
            (SessionKind::Work, cli.work_minutes),
            (SessionKind::Break, cli.break_minutes),
        ] {
            let label = format!("{kind} {cycle}/{}", cli.cycles);
            let duration = Duration::from_secs(u64::from(minutes) * 60);
            if !run_session(&label, duration)? {
                println!("Stopped. Incomplete session was not logged.");
                return Ok(());
            }
            ring_three_bells()?;
            storage::append(
                &path,
                &SessionRecord {
                    timestamp: Local::now().fixed_offset(),
                    kind,
                    duration_minutes: minutes,
                },
            )?;
            println!("{kind} session complete and logged.");
        }
    }
    Ok(())
}

fn run_session(label: &str, duration: Duration) -> Result<bool> {
    println!("Space/p: pause or resume; r: resume; q/Esc/Ctrl+C: quit");
    let origin = Instant::now();
    let mut timer = Timer::new(duration, Duration::ZERO);
    let _guard = RawModeGuard::enter()?;
    let mut stdout = io::stdout();
    loop {
        let now = origin.elapsed();
        timer.tick(now);
        render(&mut stdout, label, &timer, now)?;
        if timer.state() == TimerState::Complete {
            writeln!(stdout)?;
            return Ok(true);
        }
        if event::poll(Duration::from_millis(100)).context("could not poll keyboard")? {
            if let Event::Key(key) = event::read().context("could not read keyboard")? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                let now = origin.elapsed();
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        writeln!(stdout)?;
                        return Ok(false);
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        writeln!(stdout)?;
                        return Ok(false);
                    }
                    KeyCode::Char(' ') | KeyCode::Char('p') => {
                        if timer.state() == TimerState::Running {
                            timer.pause(now);
                        } else {
                            timer.resume(now);
                        }
                    }
                    KeyCode::Char('r') => timer.resume(now),
                    _ => {}
                }
            }
        }
    }
}

fn render(out: &mut impl Write, label: &str, timer: &Timer, now: Duration) -> Result<()> {
    let remaining = timer
        .remaining(now)
        .as_secs()
        .saturating_add(u64::from(timer.remaining(now).subsec_nanos() > 0));
    let filled = (timer.progress(now) * 30.0).floor() as usize;
    let bar = format!("{}{}", "#".repeat(filled), "-".repeat(30 - filled));
    let status = if timer.state() == TimerState::Paused {
        " PAUSED"
    } else {
        ""
    };
    queue!(out, MoveToColumn(0), Clear(ClearType::CurrentLine))?;
    write!(
        out,
        "{label} [{bar}] {:02}:{:02}{status}",
        remaining / 60,
        remaining % 60
    )?;
    out.flush()?;
    Ok(())
}

fn ring_three_bells() -> Result<()> {
    let mut stdout = io::stdout();
    for _ in 0..3 {
        ring_bell(&mut stdout)?;
        std::thread::sleep(Duration::from_millis(150));
    }
    Ok(())
}

fn ring_bell(out: &mut impl Write) -> io::Result<()> {
    write!(out, "\x07")?;
    out.flush()
}

fn print_stats(path: &std::path::Path, graph: bool) -> Result<()> {
    let records = storage::load(path)?;
    let analytics = Analytics::from_records(&records);
    if graph {
        let width = if io::stdout().is_terminal() {
            terminal::size()
                .map(|(columns, _)| usize::from(columns).saturating_sub(44))
                .unwrap_or(40)
        } else {
            40
        };
        analytics.write_monthly_graph(&mut io::stdout().lock(), width)?;
        return Ok(());
    }
    println!("Total: {} sessions, {} minutes (work: {} sessions / {} minutes; break: {} sessions / {} minutes)",
        analytics.total.total_sessions(), analytics.total.total_minutes(),
        analytics.total.work_sessions, analytics.total.work_minutes,
        analytics.total.break_sessions, analytics.total.break_minutes);
    if records.is_empty() {
        println!("No completed sessions yet.");
        return Ok(());
    }
    println!("\nDaily:");
    for (date, summary) in &analytics.daily {
        print_summary(&date.to_string(), summary);
    }
    println!("\nMonthly:");
    for ((year, month), summary) in &analytics.monthly {
        print_summary(&format!("{year:04}-{month:02}"), summary);
    }
    Ok(())
}

fn print_summary(label: &str, summary: &Summary) {
    println!(
        "{label}: {} sessions, {} minutes (work {} / {} min; break {} / {} min)",
        summary.total_sessions(),
        summary.total_minutes(),
        summary.work_sessions,
        summary.work_minutes,
        summary.break_sessions,
        summary.break_minutes
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mind_selects_mindfulness_command() -> Result<()> {
        let cli = Cli::try_parse_from(["pomors", "mind"])?;
        assert!(matches!(cli.command, Some(Command::Mind)));
        Ok(())
    }

    #[test]
    fn stats_graph_is_opt_in() -> Result<()> {
        let cli = Cli::try_parse_from(["pomors", "stats"])?;
        assert!(matches!(cli.command, Some(Command::Stats { graph: false })));
        let cli = Cli::try_parse_from(["pomors", "stats", "--graph"])?;
        assert!(matches!(cli.command, Some(Command::Stats { graph: true })));
        assert!(Cli::try_parse_from(["pomors", "start", "--graph"]).is_err());
        Ok(())
    }
}
