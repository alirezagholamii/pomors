use crate::storage::SessionRecord;
use crate::SessionKind;
use chrono::NaiveDate;
use std::collections::BTreeMap;
use std::io::{self, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub work_sessions: u64,
    pub break_sessions: u64,
    pub work_minutes: u64,
    pub break_minutes: u64,
}

impl Summary {
    pub fn total_sessions(self) -> u64 {
        self.work_sessions + self.break_sessions
    }

    pub fn total_minutes(self) -> u64 {
        self.work_minutes + self.break_minutes
    }

    fn add(&mut self, record: &SessionRecord) {
        match record.kind {
            SessionKind::Work => {
                self.work_sessions += 1;
                self.work_minutes += u64::from(record.duration_minutes);
            }
            SessionKind::Break => {
                self.break_sessions += 1;
                self.break_minutes += u64::from(record.duration_minutes);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Analytics {
    pub total: Summary,
    pub daily: BTreeMap<NaiveDate, Summary>,
    pub monthly: BTreeMap<(i32, u32), Summary>,
}

impl Analytics {
    pub fn from_records(records: &[SessionRecord]) -> Self {
        let mut result = Self::default();
        for record in records {
            let date = record.timestamp.date_naive();
            result.total.add(record);
            result.daily.entry(date).or_default().add(record);
            result
                .monthly
                .entry((date.year(), date.month()))
                .or_default()
                .add(record);
        }
        result
    }

    /// Render recorded months chronologically, using a shared scale for total minutes.
    /// Bar width is bounded so even very large durations remain safe to display.
    pub fn write_monthly_graph(&self, out: &mut impl Write, bar_width: usize) -> io::Result<()> {
        writeln!(out, "Monthly logs (work + break minutes)")?;
        if self.monthly.is_empty() {
            return writeln!(out, "No completed sessions yet.");
        }

        let width = bar_width.clamp(1, 40);
        let max_minutes = self
            .monthly
            .values()
            .map(|summary| summary.total_minutes())
            .max()
            .unwrap_or(0);
        writeln!(
            out,
            "Bars share a scale; longest bar = {max_minutes} min.\n"
        )?;
        for ((year, month), summary) in &self.monthly {
            let minutes = summary.total_minutes();
            let filled = if minutes == 0 {
                0
            } else {
                // Use wider arithmetic to avoid overflow when scaling large totals.
                ((u128::from(minutes) * width as u128) / u128::from(max_minutes)).max(1) as usize
            };
            let bar = "#".repeat(filled);
            writeln!(
                out,
                "{year:04}-{month:02} |{bar:<width$}| {minutes} min / {} sessions",
                summary.total_sessions()
            )?;
        }
        Ok(())
    }
}

use chrono::Datelike;

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    #[test]
    fn groups_daily_and_monthly_totals() -> Result<(), Box<dyn std::error::Error>> {
        let entries = [
            ("2026-09-30T23:00:00+02:00", SessionKind::Work, 25),
            ("2026-10-01T00:15:00+02:00", SessionKind::Break, 5),
            ("2026-10-01T08:00:00+02:00", SessionKind::Work, 30),
        ];
        let records = entries
            .into_iter()
            .map(|(timestamp, kind, duration_minutes)| {
                Ok(SessionRecord {
                    timestamp: DateTime::parse_from_rfc3339(timestamp)?,
                    kind,
                    duration_minutes,
                })
            })
            .collect::<Result<Vec<_>, chrono::ParseError>>()?;
        let result = Analytics::from_records(&records);
        assert_eq!(result.total.total_sessions(), 3);
        assert_eq!(result.total.total_minutes(), 60);
        assert_eq!(result.daily.len(), 2);
        assert_eq!(
            result.monthly.get(&(2026, 10)).map(|s| s.work_minutes),
            Some(30)
        );
        assert_eq!(
            result.monthly.get(&(2026, 9)).map(|s| s.work_minutes),
            Some(25)
        );
        Ok(())
    }

    #[test]
    fn monthly_graph_orders_months_and_scales_combined_minutes() -> io::Result<()> {
        let mut analytics = Analytics::default();
        analytics.monthly.insert(
            (2026, 1),
            Summary {
                work_sessions: 3,
                break_sessions: 3,
                work_minutes: 75,
                break_minutes: 15,
            },
        );
        analytics.monthly.insert(
            (2025, 12),
            Summary {
                work_sessions: 1,
                work_minutes: 30,
                ..Summary::default()
            },
        );
        let mut output = Vec::new();
        analytics.write_monthly_graph(&mut output, 12)?;
        let output = String::from_utf8_lossy(&output);
        assert!(output.contains("longest bar = 90 min"));
        assert!(output.ends_with(concat!(
            "2025-12 |####        | 30 min / 1 sessions\n",
            "2026-01 |############| 90 min / 6 sessions\n"
        )));
        Ok(())
    }

    #[test]
    fn monthly_graph_handles_empty_and_zero_totals() -> io::Result<()> {
        let mut analytics = Analytics::default();
        let mut output = Vec::new();
        analytics.write_monthly_graph(&mut output, 10)?;
        assert!(String::from_utf8_lossy(&output).contains("No completed sessions yet."));

        analytics.monthly.insert((2026, 1), Summary::default());
        output.clear();
        analytics.write_monthly_graph(&mut output, 0)?;
        assert!(String::from_utf8_lossy(&output).contains("2026-01 | | 0 min / 0 sessions"));
        Ok(())
    }

    #[test]
    fn monthly_graph_bounds_bars_and_keeps_small_values_visible() -> io::Result<()> {
        let mut analytics = Analytics::default();
        for (month, minutes) in [(1, 1), (2, u64::MAX)] {
            analytics.monthly.insert(
                (2026, month),
                Summary {
                    work_sessions: 1,
                    work_minutes: minutes,
                    ..Summary::default()
                },
            );
        }
        let mut output = Vec::new();
        analytics.write_monthly_graph(&mut output, usize::MAX)?;
        let output = String::from_utf8_lossy(&output);
        let rows: Vec<_> = output.lines().filter(|line| line.contains('|')).collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].matches('#').count(), 1);
        assert_eq!(rows[1].matches('#').count(), 40);
        Ok(())
    }
}
