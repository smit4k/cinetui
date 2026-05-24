use crate::{
    domain::{LibraryEntry, SearchResult, WatchStatus},
    omdb::OmdbClient,
    storage::LibraryStore,
};
use anyhow::{Context, Result};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Browse,
    Search,
    SelectStatus,
    EditRating,
    ConfirmDelete,
}

pub struct App {
    pub library: Vec<LibraryEntry>,
    pub selected: usize,
    pub search_results: Vec<SearchResult>,
    pub search_selected: usize,
    pub status_selected: usize,
    pub search_query: String,
    pub rating_input: String,
    pub mode: Mode,
    pub message: Option<String>,
    pub should_quit: bool,
    store: LibraryStore,
    omdb: OmdbClient,
}

impl App {
    pub fn new(library: Vec<LibraryEntry>, store: LibraryStore, omdb: OmdbClient) -> Self {
        Self {
            library,
            selected: 0,
            search_results: Vec::new(),
            search_selected: 0,
            status_selected: 0,
            search_query: String::new(),
            rating_input: String::new(),
            mode: Mode::Browse,
            message: Some("Press / to search OMDb, q to quit".to_string()),
            should_quit: false,
            store,
            omdb,
        }
    }

    pub async fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return Ok(());
        }

        match self.mode {
            Mode::Browse => self.handle_browse_key(key).await,
            Mode::Search => self.handle_search_key(key).await,
            Mode::SelectStatus => self.handle_status_key(key),
            Mode::EditRating => self.handle_rating_key(key),
            Mode::ConfirmDelete => self.handle_delete_key(key),
        }
    }

    pub fn selected_entry(&self) -> Option<&LibraryEntry> {
        self.library.get(self.selected)
    }

    pub fn selected_search_result(&self) -> Option<&SearchResult> {
        self.search_results.get(self.search_selected)
    }

    async fn handle_browse_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('/') => {
                self.mode = Mode::Search;
                self.search_query.clear();
                self.search_results.clear();
                self.search_selected = 0;
                self.message = Some("Type a title, Enter to search, Esc to cancel".to_string());
            }
            KeyCode::Char('j') | KeyCode::Down => self.select_next(),
            KeyCode::Char('k') | KeyCode::Up => self.select_previous(),
            KeyCode::Char('g') => self.selected = 0,
            KeyCode::Char('G') => self.select_last(),
            KeyCode::Char('s') => self.start_status_select(),
            KeyCode::Char('r') => self.start_rating_edit(),
            KeyCode::Char('d') => {
                if self.selected_entry().is_some() {
                    self.mode = Mode::ConfirmDelete;
                    self.message = Some("Delete selected item? y/n".to_string());
                }
            }
            KeyCode::Char('R') => self.refresh_selected().await?,
            _ => {}
        }

        Ok(())
    }

    async fn handle_search_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Browse;
                self.message = Some("Search cancelled".to_string());
            }
            KeyCode::Backspace => {
                self.search_query.pop();
            }
            KeyCode::Enter => {
                if self.search_results.is_empty() {
                    self.run_search().await?;
                } else {
                    self.add_selected_search_result().await?;
                }
            }
            KeyCode::Down => self.select_next_search_result(),
            KeyCode::Up => self.select_previous_search_result(),
            KeyCode::Char(value) => {
                self.search_query.push(value);
                self.search_results.clear();
                self.search_selected = 0;
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_rating_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Browse;
                self.rating_input.clear();
                self.message = Some("Rating edit cancelled".to_string());
            }
            KeyCode::Backspace => {
                self.rating_input.pop();
            }
            KeyCode::Enter => self.commit_rating()?,
            KeyCode::Char(value) if value.is_ascii_digit() && self.rating_input.len() < 2 => {
                self.rating_input.push(value);
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_delete_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => self.delete_selected()?,
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                self.mode = Mode::Browse;
                self.message = Some("Delete cancelled".to_string());
            }
            _ => {}
        }

        Ok(())
    }

    fn select_next(&mut self) {
        if self.library.is_empty() {
            return;
        }

        self.selected = (self.selected + 1).min(self.library.len() - 1);
    }

    fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    fn select_last(&mut self) {
        if let Some(index) = self.library.len().checked_sub(1) {
            self.selected = index;
        }
    }

    fn select_next_search_result(&mut self) {
        if self.search_results.is_empty() {
            return;
        }

        self.search_selected = (self.search_selected + 1).min(self.search_results.len() - 1);
    }

    fn select_previous_search_result(&mut self) {
        self.search_selected = self.search_selected.saturating_sub(1);
    }

    fn start_rating_edit(&mut self) {
        if let Some(entry) = self.selected_entry() {
            self.rating_input = entry.rating.to_string();
            self.mode = Mode::EditRating;
            self.message = Some("Enter rating 0-10, Enter to save, Esc to cancel".to_string());
        }
    }

    fn start_status_select(&mut self) {
        let Some(entry) = self.selected_entry() else {
            self.message = Some("No selected item".to_string());
            return;
        };

        self.status_selected = WatchStatus::ALL
            .iter()
            .position(|status| *status == entry.status)
            .unwrap_or(0);
        self.mode = Mode::SelectStatus;
        self.message = Some("Choose status with Up/Down, Enter to save, Esc to cancel".to_string());
    }

    fn handle_status_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Browse;
                self.message = Some("Status edit cancelled".to_string());
            }
            KeyCode::Char('j') | KeyCode::Down => self.select_next_status(),
            KeyCode::Char('k') | KeyCode::Up => self.select_previous_status(),
            KeyCode::Enter => self.commit_status()?,
            _ => {}
        }

        Ok(())
    }

    fn select_next_status(&mut self) {
        self.status_selected = (self.status_selected + 1).min(WatchStatus::ALL.len() - 1);
    }

    fn select_previous_status(&mut self) {
        self.status_selected = self.status_selected.saturating_sub(1);
    }

    fn commit_status(&mut self) -> Result<()> {
        let Some(status) = WatchStatus::ALL.get(self.status_selected).copied() else {
            self.mode = Mode::Browse;
            self.message = Some("Invalid status selection".to_string());
            return Ok(());
        };
        let Some(entry) = self.library.get_mut(self.selected) else {
            self.mode = Mode::Browse;
            self.message = Some("No selected item".to_string());
            return Ok(());
        };

        entry.status = status;
        let title = entry.title.clone();
        self.mode = Mode::Browse;
        self.save()?;
        self.message = Some(format!("Updated {title} to {status}"));
        Ok(())
    }

    fn commit_rating(&mut self) -> Result<()> {
        let rating = self.rating_input.parse::<u8>().ok();
        let Some(rating) = rating else {
            self.message = Some("Rating must be a number from 0 to 10".to_string());
            return Ok(());
        };

        let Some(entry) = self.library.get_mut(self.selected) else {
            self.mode = Mode::Browse;
            return Ok(());
        };

        if !entry.set_rating(rating) {
            self.message = Some("Rating must be from 0 to 10".to_string());
            return Ok(());
        }

        let title = entry.title.clone();
        self.rating_input.clear();
        self.mode = Mode::Browse;
        self.save()?;
        self.message = Some(format!("Rated {title} {rating}/10"));
        Ok(())
    }

    fn delete_selected(&mut self) -> Result<()> {
        if self.library.is_empty() {
            self.mode = Mode::Browse;
            return Ok(());
        }

        let removed = self.library.remove(self.selected);
        if self.selected >= self.library.len() {
            self.selected = self.library.len().saturating_sub(1);
        }
        self.mode = Mode::Browse;
        self.save()?;
        self.message = Some(format!("Deleted {}", removed.title));
        Ok(())
    }

    async fn run_search(&mut self) -> Result<()> {
        if self.search_query.trim().is_empty() {
            self.message = Some("Enter a title to search".to_string());
            return Ok(());
        }

        self.message = Some(format!(
            "Searching OMDb for {}...",
            self.search_query.trim()
        ));
        match self.omdb.search(&self.search_query).await {
            Ok(results) if results.is_empty() => {
                self.search_results.clear();
                self.search_selected = 0;
                self.message = Some("No results found".to_string());
            }
            Ok(results) => {
                self.search_results = results;
                self.search_selected = 0;
                self.message = Some("Select a result and press Enter to add it".to_string());
            }
            Err(error) => {
                self.search_results.clear();
                self.search_selected = 0;
                self.message = Some(format!("Search failed: {error:#}"));
            }
        }

        Ok(())
    }

    async fn add_selected_search_result(&mut self) -> Result<()> {
        let Some(result) = self.selected_search_result().cloned() else {
            self.message = Some("No search result selected".to_string());
            return Ok(());
        };

        if self
            .library
            .iter()
            .any(|entry| entry.imdb_id == result.imdb_id)
        {
            self.message = Some(format!("{} is already in your list", result.title));
            self.mode = Mode::Browse;
            return Ok(());
        }

        self.message = Some(format!("Fetching details for {}...", result.title));
        match self.omdb.details(&result.imdb_id).await {
            Ok(details) => {
                let entry = LibraryEntry::new(details);
                self.library.push(entry);
                self.selected = self.library.len().saturating_sub(1);
                self.mode = Mode::Browse;
                self.save()?;
                self.message = Some(format!("Added {}", result.title));
            }
            Err(error) => {
                self.message = Some(format!("Add failed: {error:#}"));
            }
        }

        Ok(())
    }

    async fn refresh_selected(&mut self) -> Result<()> {
        let Some(entry) = self.selected_entry() else {
            self.message = Some("No selected item".to_string());
            return Ok(());
        };
        let imdb_id = entry.imdb_id.clone();
        let current_title = entry.title.clone();

        self.message = Some(format!("Refreshing {current_title}..."));
        match self.omdb.details(&imdb_id).await {
            Ok(details) => {
                let Some(entry) = self.library.get_mut(self.selected) else {
                    return Ok(());
                };
                entry.refresh_details(details);
                let title = entry.title.clone();
                self.save()?;
                self.message = Some(format!("Refreshed {title}"));
            }
            Err(error) => {
                self.message = Some(format!("Refresh failed: {error:#}"));
            }
        }

        Ok(())
    }

    fn save(&self) -> Result<()> {
        self.store
            .save(&self.library)
            .context("failed to save local library")
    }
}

#[cfg(test)]
mod tests {
    use super::App;
    use crate::{
        domain::{LibraryEntry, MediaType, OmdbDetails},
        omdb::OmdbClient,
        storage::LibraryStore,
    };

    fn app() -> App {
        let store = LibraryStore::at(std::env::temp_dir().join(format!(
            "cinetui-app-test-{}-library.json",
            std::process::id()
        )));
        let omdb = OmdbClient::new("test-key".to_string()).unwrap();
        App::new(vec![entry()], store, omdb)
    }

    fn entry() -> LibraryEntry {
        LibraryEntry::new(OmdbDetails {
            imdb_id: "tt0110912".to_string(),
            title: "Pulp Fiction".to_string(),
            year: "1994".to_string(),
            media_type: MediaType::Movie,
            rated: Some("R".to_string()),
            runtime: Some("154 min".to_string()),
            genre: Some("Crime, Drama".to_string()),
            plot: Some("The lives of criminals intertwine.".to_string()),
            imdb_rating: Some("8.9".to_string()),
            box_office: Some("$107,928,762".to_string()),
            actors: Some("John Travolta, Uma Thurman".to_string()),
        })
    }

    #[test]
    fn selected_entry_returns_current_library_entry() {
        let app = app();

        assert_eq!(app.selected_entry().unwrap().title, "Pulp Fiction");
    }
}
