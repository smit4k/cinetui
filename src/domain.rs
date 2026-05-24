use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaType {
    Movie,
    Series,
    Episode,
    Unknown,
}

impl MediaType {
    pub fn from_omdb(value: &str) -> Self {
        match value {
            "movie" => Self::Movie,
            "series" => Self::Series,
            "episode" => Self::Episode,
            _ => Self::Unknown,
        }
    }
}

impl fmt::Display for MediaType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Movie => "Movie",
            Self::Series => "Series",
            Self::Episode => "Episode",
            Self::Unknown => "Unknown",
        };
        formatter.write_str(label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatchStatus {
    Planned,
    InProgress,
    Completed,
    OnHold,
    Dropped,
}

impl WatchStatus {
    pub const ALL: [Self; 5] = [
        Self::Planned,
        Self::InProgress,
        Self::Completed,
        Self::OnHold,
        Self::Dropped,
    ];
}

impl fmt::Display for WatchStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Planned => "Planned",
            Self::InProgress => "In progress",
            Self::Completed => "Completed",
            Self::OnHold => "On hold",
            Self::Dropped => "Dropped",
        };
        formatter.write_str(label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OmdbDetails {
    pub imdb_id: String,
    pub title: String,
    pub year: String,
    pub media_type: MediaType,
    pub rated: Option<String>,
    pub runtime: Option<String>,
    pub genre: Option<String>,
    pub plot: Option<String>,
    pub imdb_rating: Option<String>,
    pub box_office: Option<String>,
    pub actors: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub imdb_id: String,
    pub media_type: MediaType,
    pub title: String,
    pub year: String,
    pub status: WatchStatus,
    pub rating: u8,
    pub details: OmdbDetails,
}

impl LibraryEntry {
    pub fn new(details: OmdbDetails) -> Self {
        Self {
            imdb_id: details.imdb_id.clone(),
            media_type: details.media_type,
            title: details.title.clone(),
            year: details.year.clone(),
            status: WatchStatus::Planned,
            rating: 0,
            details,
        }
    }

    pub fn set_rating(&mut self, rating: u8) -> bool {
        if rating > 10 {
            return false;
        }

        self.rating = rating;
        true
    }

    pub fn refresh_details(&mut self, details: OmdbDetails) {
        self.media_type = details.media_type;
        self.title = details.title.clone();
        self.year = details.year.clone();
        self.details = details;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub imdb_id: String,
    pub title: String,
    pub year: String,
    pub media_type: MediaType,
}

#[cfg(test)]
mod tests {
    use super::{LibraryEntry, MediaType, OmdbDetails};

    fn details() -> OmdbDetails {
        OmdbDetails {
            imdb_id: "tt0111161".to_string(),
            title: "The Shawshank Redemption".to_string(),
            year: "1994".to_string(),
            media_type: MediaType::Movie,
            rated: Some("R".to_string()),
            runtime: Some("142 min".to_string()),
            genre: Some("Drama".to_string()),
            plot: Some("Two imprisoned men bond over years.".to_string()),
            imdb_rating: Some("9.3".to_string()),
            box_office: Some("$28,767,189".to_string()),
            actors: Some("Tim Robbins, Morgan Freeman".to_string()),
        }
    }

    #[test]
    fn rating_accepts_zero_to_ten() {
        let mut entry = LibraryEntry::new(details());

        assert!(entry.set_rating(10));
        assert_eq!(entry.rating, 10);
    }

    #[test]
    fn rating_rejects_values_above_ten() {
        let mut entry = LibraryEntry::new(details());

        assert!(!entry.set_rating(11));
        assert_eq!(entry.rating, 0);
    }
}
