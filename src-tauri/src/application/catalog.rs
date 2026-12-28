//! Regras de catálogo (PV-014): extensões suportadas e relógio ISO.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::MediaType;

pub const PHOTO_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "bmp"];
pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mov", "mkv", "webm", "avi", "m4v"];

/// Classifica pela extensão (sem diferenciar maiúsculas). `None` =
/// extensão não suportada.
pub fn media_type_for_path(path: &Path) -> Option<MediaType> {
    let extension = path.extension()?.to_str()?.to_lowercase();
    if PHOTO_EXTENSIONS.contains(&extension.as_str()) {
        Some(MediaType::Photo)
    } else if VIDEO_EXTENSIONS.contains(&extension.as_str()) {
        Some(MediaType::Video)
    } else {
        None
    }
}

/// Instante atual em ISO 8601 UTC (`2026-12-28T20:00:00Z`), sem
/// dependência externa de data/hora.
pub fn now_iso() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    iso_from_unix_seconds(seconds)
}

pub fn iso_from_unix_seconds(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (hour, minute, second) = (
        day_seconds / 3600,
        (day_seconds % 3600) / 60,
        day_seconds % 60,
    );
    // Algoritmo civil de Howard Hinnant (dias desde 1970-01-01).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_are_classified_case_insensitively() {
        assert_eq!(
            media_type_for_path(Path::new("foto.JPG")),
            Some(MediaType::Photo)
        );
        assert_eq!(
            media_type_for_path(Path::new("clip.Mp4")),
            Some(MediaType::Video)
        );
        assert_eq!(media_type_for_path(Path::new("notas.txt")), None);
        assert_eq!(media_type_for_path(Path::new("sem-extensao")), None);
    }

    #[test]
    fn iso_conversion_matches_known_instants() {
        assert_eq!(iso_from_unix_seconds(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_from_unix_seconds(1_798_444_800), "2026-12-28T08:00:00Z");
        assert_eq!(iso_from_unix_seconds(951_782_400), "2000-02-29T00:00:00Z");
    }
}
