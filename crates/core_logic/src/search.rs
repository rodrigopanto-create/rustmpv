use serde::Deserialize;

pub const RESULT_LIMIT: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResult {
    pub title: String,
    pub channel: String,
    pub duration: Option<f64>,
    pub url: String,
}

#[derive(Deserialize)]
struct SearchResponse {
    entries: Vec<Option<SearchEntry>>,
}

#[derive(Deserialize)]
struct SearchEntry {
    id: Option<String>,
    title: Option<String>,
    channel: Option<String>,
    uploader: Option<String>,
    duration: Option<f64>,
}

pub fn search_target(query: &str) -> Result<String, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Introduce una busqueda".to_owned());
    }
    Ok(format!("ytsearch{RESULT_LIMIT}:{query}"))
}

pub fn parse_results(json: &str) -> Result<Vec<SearchResult>, String> {
    let response: SearchResponse = serde_json::from_str(json)
        .map_err(|error| format!("Respuesta de busqueda invalida: {error}"))?;
    Ok(response
        .entries
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let id = entry.id?;
            if id.len() != 11
                || !id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
            {
                return None;
            }
            Some(SearchResult {
                title: entry
                    .title
                    .filter(|title| !title.is_empty())
                    .unwrap_or_else(|| id.clone()),
                channel: entry.channel.or(entry.uploader).unwrap_or_default(),
                duration: entry
                    .duration
                    .filter(|duration| duration.is_finite() && *duration >= 0.0),
                url: format!("https://www.youtube.com/watch?v={id}"),
            })
        })
        .take(RESULT_LIMIT)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_search_target_and_rejects_empty_queries() {
        assert_eq!(search_target("  musica  ").unwrap(), "ytsearch10:musica");
        assert!(search_target("  ").is_err());
    }

    #[test]
    fn parses_flat_results_and_skips_invalid_ids() {
        let results = parse_results(r#"{"entries":[null,{"id":"abcDEF_123-","title":"Cancion","channel":"Artista","uploader":"Otro","duration":123},{"id":"invalid/id","title":"Invalid"}]}"#).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].url,
            "https://www.youtube.com/watch?v=abcDEF_123-"
        );
        assert_eq!(results[0].channel, "Artista");
        assert_eq!(results[0].duration, Some(123.0));
        assert!(parse_results("{}").is_err());
    }
}
