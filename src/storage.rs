use crate::SessionKind;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub timestamp: DateTime<FixedOffset>,
    pub kind: SessionKind,
    pub duration_minutes: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("could not determine the user configuration directory")]
    NoConfigDirectory,
    #[error("cannot access session log at {path:?}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid session record on line {line} of {path:?}: {source}")]
    InvalidRecord {
        path: PathBuf,
        line: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("could not encode session record: {0}")]
    Encode(#[from] serde_json::Error),
}

pub fn default_log_path() -> Result<PathBuf, StorageError> {
    let config = dirs::config_dir().ok_or(StorageError::NoConfigDirectory)?;
    Ok(config.join("pomors").join("sessions.jsonl"))
}

pub fn append(path: &Path, record: &SessionRecord) -> Result<(), StorageError> {
    if record.duration_minutes == 0 {
        return Err(StorageError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "duration must be positive",
            ),
        });
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| StorageError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let mut encoded = serde_json::to_vec(record)?;
    encoded.push(b'\n');
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|source| StorageError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    file.write_all(&encoded)
        .map_err(|source| StorageError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    file.flush().map_err(|source| StorageError::Io {
        path: path.to_path_buf(),
        source,
    })
}

pub fn load(path: &Path) -> Result<Vec<SessionRecord>, StorageError> {
    let file = match OpenOptions::new().read(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(StorageError::Io {
                path: path.to_path_buf(),
                source,
            })
        }
    };
    let mut records = Vec::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|source| StorageError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let record = serde_json::from_str(&line).map_err(|source| StorageError::InvalidRecord {
            path: path.to_path_buf(),
            line: index + 1,
            source,
        })?;
        records.push(record);
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    #[test]
    fn round_trip_and_report_bad_line() -> Result<(), Box<dyn std::error::Error>> {
        let path = std::env::temp_dir().join(format!(
            "pomors-test-{}-{}.jsonl",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        let record = SessionRecord {
            timestamp: DateTime::parse_from_rfc3339("2026-10-02T12:00:00+02:00")?,
            kind: SessionKind::Work,
            duration_minutes: 25,
        };
        append(&path, &record)?;
        assert_eq!(load(&path)?, vec![record]);
        std::fs::write(&path, "invalid\n")?;
        assert!(matches!(
            load(&path),
            Err(StorageError::InvalidRecord { line: 1, .. })
        ));
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn missing_log_is_empty() -> Result<(), Box<dyn std::error::Error>> {
        let path = std::env::temp_dir().join(format!("pomors-nonexistent-{}", std::process::id()));
        assert!(load(&path)?.is_empty());
        Ok(())
    }
}
