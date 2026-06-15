use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Progress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: Option<f64>,
    pub eta_secs: Option<u64>,
    /// 0.0..=100.0 when total is known, else None.
    pub percent: Option<f64>,
}

/// The yt-dlp `--progress-template` value that produces lines `parse_line` understands.
pub const PROGRESS_TEMPLATE: &str =
    "download:PROG|%(progress.downloaded_bytes)s|%(progress.total_bytes,progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s";

/// Parse a single stdout line. Returns `None` for lines that are not progress lines.
pub fn parse_line(line: &str) -> Option<Progress> {
    let rest = line.trim().strip_prefix("PROG|")?;
    let mut parts = rest.split('|');
    let downloaded_bytes = parts.next()?.trim().parse::<u64>().ok()?;
    let total_bytes = parse_u64_opt(parts.next()?);
    let speed_bps = parse_f64_opt(parts.next()?);
    let eta_secs = parse_u64_opt(parts.next()?);
    let percent = total_bytes.map(|t| {
        if t == 0 {
            0.0
        } else {
            ((downloaded_bytes as f64 / t as f64) * 100.0).min(100.0)
        }
    });
    Some(Progress {
        downloaded_bytes,
        total_bytes,
        speed_bps,
        eta_secs,
        percent,
    })
}

fn parse_u64_opt(s: &str) -> Option<u64> {
    let s = s.trim();
    if s == "NA" || s.is_empty() {
        None
    } else {
        s.parse::<u64>().ok()
    }
}

fn parse_f64_opt(s: &str) -> Option<f64> {
    let s = s.trim();
    if s == "NA" || s.is_empty() {
        None
    } else {
        s.parse::<f64>().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_non_progress_lines() {
        assert_eq!(parse_line("[youtube] Extracting URL"), None);
    }

    #[test]
    fn parses_full_line() {
        let p = parse_line("PROG|1048576|10485760|524288.0|18").unwrap();
        assert_eq!(p.downloaded_bytes, 1_048_576);
        assert_eq!(p.total_bytes, Some(10_485_760));
        assert_eq!(p.speed_bps, Some(524288.0));
        assert_eq!(p.eta_secs, Some(18));
        assert_eq!(p.percent, Some(10.0));
    }

    #[test]
    fn handles_na_fields() {
        let p = parse_line("PROG|2048|NA|NA|NA").unwrap();
        assert_eq!(p.downloaded_bytes, 2048);
        assert_eq!(p.total_bytes, None);
        assert_eq!(p.speed_bps, None);
        assert_eq!(p.eta_secs, None);
        assert_eq!(p.percent, None);
    }

    #[test]
    fn percent_is_clamped_when_downloaded_exceeds_estimate() {
        let p = parse_line("PROG|200|100|NA|NA").unwrap();
        assert_eq!(p.percent, Some(100.0));
    }
}
