use crate::storage::SessionRecord;
use crate::SessionKind;
use chrono::NaiveDate;
use std::collections::BTreeMap;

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
}
