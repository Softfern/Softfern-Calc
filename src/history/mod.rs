//! Local calculation history with JSON persistence and CSV/JSON export.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::{Result, history_path};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Maximum number of stored entries. Older entries are discarded first.
pub const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub expression: String,
    pub result: String,
    pub mode: String,
    pub timestamp: String,
}

impl Entry {
    fn new(expression: String, result: String, mode: String) -> Self {
        let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let now = Utc::now();
        Self {
            id: format!("{}-{}", now.timestamp_millis(), sequence),
            expression,
            result,
            mode,
            timestamp: now.to_rfc3339(),
        }
    }

    pub fn time_label(&self) -> String {
        chrono::DateTime::parse_from_rfc3339(&self.timestamp)
            .map(|date| date.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|_| self.timestamp.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct History {
    pub entries: Vec<Entry>,
}

impl History {
    pub fn load() -> Self {
        match history_path() {
            Ok(path) => Self::load_from(&path),
            Err(error) => {
                tracing::warn!("Cannot resolve history path: {error}");
                Self::default()
            }
        }
    }

    pub fn load_from(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(contents) => match serde_json::from_str::<Self>(&contents) {
                Ok(history) => history,
                Err(error) => {
                    tracing::warn!("Invalid history file: {error}");
                    Self::default()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                tracing::warn!("Could not read history: {error}");
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&history_path()?)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, json)?;
        std::fs::rename(&temporary, path)?;
        Ok(())
    }

    pub fn add(&mut self, expression: String, result: String, mode: String) {
        self.entries.insert(0, Entry::new(expression, result, mode));
        self.entries.truncate(MAX_ENTRIES);
    }

    pub fn remove(&mut self, id: &str) {
        self.entries.retain(|entry| entry.id != id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn search<'a>(&'a self, query: &'a str) -> impl Iterator<Item = &'a Entry> {
        let needle = query.trim().to_lowercase();
        self.entries.iter().filter(move |entry| {
            needle.is_empty()
                || entry.expression.to_lowercase().contains(&needle)
                || entry.result.to_lowercase().contains(&needle)
                || entry.mode.to_lowercase().contains(&needle)
        })
    }

    pub fn export_json(&self, path: &Path) -> Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn export_csv(&self, path: &Path) -> Result<()> {
        let mut csv = String::from("timestamp,mode,expression,result\n");
        for entry in &self.entries {
            csv.push_str(&format!(
                "{},{},{},{}\n",
                escape_csv(&entry.timestamp),
                escape_csv(&entry.mode),
                escape_csv(&entry.expression),
                escape_csv(&entry.result),
            ));
        }
        std::fs::write(path, csv)?;
        Ok(())
    }
}

fn escape_csv(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_search_remove_and_clear() {
        let mut history = History::default();
        history.add("2 + 3".to_owned(), "5".to_owned(), "Standard".to_owned());
        history.add(
            "sqrt(9)".to_owned(),
            "3".to_owned(),
            "Scientific".to_owned(),
        );
        assert_eq!(history.entries.len(), 2);
        assert_eq!(history.search("SQRT").count(), 1);
        assert_eq!(history.search("5").count(), 1);
        let id = history.entries[0].id.clone();
        history.remove(&id);
        assert_eq!(history.entries.len(), 1);
        history.clear();
        assert!(history.entries.is_empty());
    }

    #[test]
    fn persistence_and_export() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.json");
        let mut history = History::default();
        history.add("10 / 4".to_owned(), "2.5".to_owned(), "Standard".to_owned());
        history.save_to(&path).unwrap();
        assert_eq!(History::load_from(&path), history);

        let json = directory.path().join("export.json");
        let csv = directory.path().join("export.csv");
        history.export_json(&json).unwrap();
        history.export_csv(&csv).unwrap();
        assert!(std::fs::read_to_string(json).unwrap().contains("10 / 4"));
        let csv_text = std::fs::read_to_string(csv).unwrap();
        assert!(csv_text.starts_with("timestamp,mode,expression,result\n"));
        assert!(csv_text.contains("\"2.5\""));
    }

    #[test]
    fn entry_limit_is_enforced() {
        let mut history = History::default();
        for index in 0..(MAX_ENTRIES + 10) {
            history.add(index.to_string(), index.to_string(), "Standard".to_owned());
        }
        assert_eq!(history.entries.len(), MAX_ENTRIES);
    }
}
