use crate::domain::{MediaType, OmdbDetails, SearchResult};
use anyhow::{Context, Result, anyhow};
use reqwest::Url;
use serde::Deserialize;

const OMDB_URL: &str = "https://www.omdbapi.com/";

#[derive(Debug, Clone)]
pub struct OmdbClient {
    api_key: String,
    http: reqwest::Client,
}

impl OmdbClient {
    pub fn new(api_key: String) -> Result<Self> {
        if api_key.trim().is_empty() {
            return Err(anyhow!("OMDB_API_KEY must not be empty"));
        }

        Ok(Self {
            api_key,
            http: reqwest::Client::new(),
        })
    }

    pub async fn search(&self, query: &str) -> Result<Vec<SearchResult>> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        let url = self.url(&[("s", query)])?;
        let response = self
            .http
            .get(url)
            .send()
            .await
            .context("failed to query OMDb search")?
            .error_for_status()
            .context("OMDb search returned an HTTP error")?
            .json::<SearchEnvelope>()
            .await
            .context("failed to decode OMDb search response")?;

        if response.response == "False" {
            return Err(anyhow!(
                "{}",
                response
                    .error
                    .unwrap_or_else(|| "OMDb search failed".to_string())
            ));
        }

        Ok(response
            .search
            .unwrap_or_default()
            .into_iter()
            .map(SearchItem::into_result)
            .collect())
    }

    pub async fn details(&self, imdb_id: &str) -> Result<OmdbDetails> {
        let url = self.url(&[("i", imdb_id), ("plot", "full")])?;
        let response = self
            .http
            .get(url)
            .send()
            .await
            .context("failed to query OMDb details")?
            .error_for_status()
            .context("OMDb details returned an HTTP error")?
            .json::<DetailsEnvelope>()
            .await
            .context("failed to decode OMDb details response")?;

        if response.response == "False" {
            return Err(anyhow!(
                "{}",
                response
                    .error
                    .unwrap_or_else(|| "OMDb details failed".to_string())
            ));
        }

        Ok(response.into_details())
    }

    fn url(&self, params: &[(&str, &str)]) -> Result<Url> {
        let mut url = Url::parse(OMDB_URL).context("invalid OMDb base URL")?;
        {
            let mut query = url.query_pairs_mut();
            query.append_pair("apikey", &self.api_key);
            for (key, value) in params {
                query.append_pair(key, value);
            }
        }
        Ok(url)
    }
}

#[derive(Debug, Deserialize)]
struct SearchEnvelope {
    #[serde(rename = "Search")]
    search: Option<Vec<SearchItem>>,
    #[serde(rename = "Response")]
    response: String,
    #[serde(rename = "Error")]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchItem {
    #[serde(rename = "Title")]
    title: String,
    #[serde(rename = "Year")]
    year: String,
    #[serde(rename = "imdbID")]
    imdb_id: String,
    #[serde(rename = "Type")]
    media_type: String,
}

impl SearchItem {
    fn into_result(self) -> SearchResult {
        SearchResult {
            imdb_id: self.imdb_id,
            title: clean_required(self.title),
            year: clean_required(self.year),
            media_type: MediaType::from_omdb(&self.media_type),
        }
    }
}

#[derive(Debug, Deserialize)]
struct DetailsEnvelope {
    #[serde(rename = "Title")]
    title: Option<String>,
    #[serde(rename = "Year")]
    year: Option<String>,
    #[serde(rename = "Rated")]
    rated: Option<String>,
    #[serde(rename = "Runtime")]
    runtime: Option<String>,
    #[serde(rename = "Genre")]
    genre: Option<String>,
    #[serde(rename = "Plot")]
    plot: Option<String>,
    #[serde(rename = "imdbRating")]
    imdb_rating: Option<String>,
    #[serde(rename = "imdbID")]
    imdb_id: Option<String>,
    #[serde(rename = "Type")]
    media_type: Option<String>,
    #[serde(rename = "BoxOffice")]
    box_office: Option<String>,
    #[serde(rename = "Actors")]
    actors: Option<String>,
    #[serde(rename = "Response")]
    response: String,
    #[serde(rename = "Error")]
    error: Option<String>,
}

impl DetailsEnvelope {
    fn into_details(self) -> OmdbDetails {
        OmdbDetails {
            imdb_id: clean_required(self.imdb_id.unwrap_or_default()),
            title: clean_required(self.title.unwrap_or_default()),
            year: clean_required(self.year.unwrap_or_default()),
            media_type: self
                .media_type
                .as_deref()
                .map(MediaType::from_omdb)
                .unwrap_or(MediaType::Unknown),
            rated: clean_optional(self.rated),
            runtime: clean_optional(self.runtime),
            genre: clean_optional(self.genre),
            plot: clean_optional(self.plot),
            imdb_rating: clean_optional(self.imdb_rating),
            box_office: clean_optional(self.box_office),
            actors: clean_optional(self.actors),
        }
    }
}

fn clean_optional(value: Option<String>) -> Option<String> {
    let value = value?.trim().to_string();
    if value.is_empty() || value == "N/A" {
        None
    } else {
        Some(value)
    }
}

fn clean_required(value: String) -> String {
    let value = value.trim();
    if value.is_empty() || value == "N/A" {
        "Not available".to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{DetailsEnvelope, SearchEnvelope};
    use crate::domain::MediaType;

    #[test]
    fn search_response_parses_results() {
        let json = r#"{
            "Search": [
                {
                    "Title": "Alien",
                    "Year": "1979",
                    "imdbID": "tt0078748",
                    "Type": "movie",
                    "Poster": "N/A"
                }
            ],
            "totalResults": "1",
            "Response": "True"
        }"#;

        let response: SearchEnvelope = serde_json::from_str(json).unwrap();
        let result = response.search.unwrap().remove(0).into_result();

        assert_eq!(result.title, "Alien");
        assert_eq!(result.media_type, MediaType::Movie);
    }

    #[test]
    fn details_response_converts_na_to_none() {
        let json = r#"{
            "Title": "Severance",
            "Year": "2022-",
            "Rated": "TV-MA",
            "Runtime": "50 min",
            "Genre": "Drama, Mystery",
            "Plot": "N/A",
            "imdbRating": "8.7",
            "imdbID": "tt11280740",
            "Type": "series",
            "BoxOffice": "N/A",
            "Actors": "Adam Scott, Britt Lower",
            "Response": "True"
        }"#;

        let response: DetailsEnvelope = serde_json::from_str(json).unwrap();
        let details = response.into_details();

        assert_eq!(details.media_type, MediaType::Series);
        assert_eq!(details.plot, None);
        assert_eq!(details.box_office, None);
    }
}
