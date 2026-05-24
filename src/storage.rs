use crate::domain::LibraryEntry;
use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct LibraryStore {
    path: PathBuf,
}

impl LibraryStore {
    pub fn new() -> Result<Self> {
        let path = ProjectDirs::from("dev", "cinetui", "cinetui")
            .map(|dirs| dirs.data_dir().join("library.json"))
            .unwrap_or_else(|| PathBuf::from("library.json"));

        Ok(Self { path })
    }

    #[cfg(test)]
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<Vec<LibraryEntry>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }

        let json = fs::read_to_string(&self.path)
            .with_context(|| format!("failed to read {}", self.path.display()))?;
        serde_json::from_str(&json)
            .with_context(|| format!("failed to parse {}", self.path.display()))
    }

    pub fn save(&self, entries: &[LibraryEntry]) -> Result<()> {
        ensure_parent_dir(&self.path)?;
        let json =
            serde_json::to_string_pretty(entries).context("failed to encode library JSON")?;
        fs::write(&self.path, json)
            .with_context(|| format!("failed to write {}", self.path.display()))
    }
}

fn ensure_parent_dir(path: &Path) -> Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    fs::create_dir_all(parent).with_context(|| format!("failed to create {}", parent.display()))
}

#[cfg(test)]
mod tests {
    use super::LibraryStore;
    use crate::domain::{LibraryEntry, MediaType, OmdbDetails};

    fn entry() -> LibraryEntry {
        LibraryEntry::new(OmdbDetails {
            imdb_id: "tt0468569".to_string(),
            title: "The Dark Knight".to_string(),
            year: "2008".to_string(),
            media_type: MediaType::Movie,
            rated: Some("PG-13".to_string()),
            runtime: Some("152 min".to_string()),
            genre: Some("Action, Crime, Drama".to_string()),
            plot: Some("Batman faces the Joker.".to_string()),
            imdb_rating: Some("9.0".to_string()),
            box_office: Some("$534,987,076".to_string()),
            actors: Some("Christian Bale, Heath Ledger".to_string()),
        })
    }

    #[test]
    fn library_round_trips_json() {
        let path =
            std::env::temp_dir().join(format!("cinetui-test-{}-library.json", std::process::id()));
        let store = LibraryStore::at(path.clone());
        let entries = vec![entry()];

        store.save(&entries).unwrap();
        let loaded = store.load().unwrap();
        let _ = std::fs::remove_file(path);

        assert_eq!(loaded, entries);
    }
}
