use url::Url;

#[derive(Debug, PartialEq)]
pub enum UrlError {
    Empty,
    NotHttp,
    Malformed,
}

/// Trim and validate that `input` is an http(s) URL. Returns the normalized URL string.
pub fn validate_url(input: &str) -> Result<String, UrlError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(UrlError::Empty);
    }
    let parsed = Url::parse(trimmed).map_err(|_| UrlError::Malformed)?;
    match parsed.scheme() {
        "http" | "https" => Ok(trimmed.to_string()),
        _ => Err(UrlError::NotHttp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_youtube() {
        let got = validate_url("  https://www.youtube.com/watch?v=abc123  ").unwrap();
        assert_eq!(got, "https://www.youtube.com/watch?v=abc123");
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(validate_url("   "), Err(UrlError::Empty));
    }

    #[test]
    fn rejects_non_http_scheme() {
        assert_eq!(validate_url("ftp://example.com/x"), Err(UrlError::NotHttp));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(validate_url("not a url"), Err(UrlError::Malformed));
    }
}
