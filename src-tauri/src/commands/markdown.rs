use crate::error::AppError;
use serde::Serialize;

const MAX_CHECKED_UTF16_UNITS: usize = 262_144;

#[derive(Debug, Clone, Serialize)]
pub struct SpellingRange {
    pub start: usize,
    pub end: usize,
}

fn validate_check_request(text: &str, languages: &[String]) -> Result<(), AppError> {
    if text.contains('\0') || text.encode_utf16().count() > MAX_CHECKED_UTF16_UNITS {
        return Err(AppError::validation("The spelling request is too large."));
    }
    if !(1..=4).contains(&languages.len()) {
        return Err(AppError::validation(
            "Select between one and four writing languages.",
        ));
    }
    for (index, language) in languages.iter().enumerate() {
        validate_language(language)?;
        if languages[..index]
            .iter()
            .any(|earlier| earlier.eq_ignore_ascii_case(language))
        {
            return Err(AppError::validation("Writing languages must be unique."));
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn check_markdown_spelling(
    text: String,
    languages: Vec<String>,
) -> Result<Vec<SpellingRange>, AppError> {
    validate_check_request(&text, &languages)?;
    if text.is_empty() {
        return Ok(Vec::new());
    }
    #[cfg(windows)]
    {
        let findings = tauri::async_runtime::spawn_blocking(move || {
            crate::spellcheck::windows::check_markdown(&text, &languages)
        })
        .await
        .map_err(|_| AppError::io("Windows spellcheck worker failed."))??;
        Ok(findings
            .into_iter()
            .map(|finding| SpellingRange {
                start: finding.start,
                end: finding.end,
            })
            .collect())
    }
    #[cfg(not(windows))]
    {
        Err(AppError::io(
            "Windows spellcheck is only available on Windows.",
        ))
    }
}

#[tauri::command]
pub async fn suggest_spellings(word: String, language: String) -> Result<Vec<String>, AppError> {
    let word = validate_word(&word)?;
    let language = validate_language(&language)?;
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || {
            crate::spellcheck::windows::suggest_spellings(&word, &language)
        })
        .await
        .map_err(|_| AppError::io("Windows spellcheck worker failed."))?
    }
    #[cfg(not(windows))]
    {
        let _ = (word, language);
        Err(AppError::io(
            "Windows spellcheck is only available on Windows.",
        ))
    }
}

#[tauri::command]
pub async fn list_spelling_languages() -> Result<Vec<String>, AppError> {
    tauri::async_runtime::spawn_blocking(crate::spellcheck::supported_languages)
        .await
        .map_err(|_| AppError::io("Windows spellcheck worker failed."))?
}

const MAX_WORD_LENGTH: usize = 128;
const MAX_LANGUAGE_TAG_LENGTH: usize = 35;

fn validate_word(word: &str) -> Result<String, AppError> {
    let trimmed = word.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_WORD_LENGTH
        || trimmed
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(AppError::validation(
            "Select one valid word to add to the dictionary.",
        ));
    }
    Ok(trimmed.to_owned())
}

fn validate_language(language: &str) -> Result<String, AppError> {
    let trimmed = language.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_LANGUAGE_TAG_LENGTH
        || trimmed
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(AppError::validation(
            "Select a supported spellcheck language.",
        ));
    }
    Ok(trimmed.to_owned())
}

#[cfg(windows)]
#[tauri::command]
pub async fn add_word_to_native_dictionary(word: String, language: String) -> Result<(), AppError> {
    let word = validate_word(&word)?;
    let language = validate_language(&language)?;

    tauri::async_runtime::spawn_blocking(move || {
        crate::spellcheck::windows::add_word(&word, &language)
    })
    .await
    .map_err(|_| AppError::io("Windows spellcheck worker failed."))?
}

#[cfg(not(windows))]
#[tauri::command]
pub async fn add_word_to_native_dictionary(
    _word: String,
    _language: String,
) -> Result<(), AppError> {
    Err(AppError::io(
        "Native dictionary editing is only available on Windows.",
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        validate_check_request, validate_language, validate_word, MAX_CHECKED_UTF16_UNITS,
        MAX_LANGUAGE_TAG_LENGTH, MAX_WORD_LENGTH,
    };
    use crate::error::ErrorCode;

    #[test]
    fn trims_and_accepts_one_word() {
        assert_eq!(validate_word("  JOI  ").unwrap(), "JOI");
    }

    #[test]
    fn rejects_empty_or_multi_word_input() {
        for value in ["", "   ", "two words", "line\nbreak"] {
            let error = validate_word(value).expect_err("invalid word should be rejected");
            assert_eq!(error.code, ErrorCode::Validation);
        }
    }

    #[test]
    fn rejects_words_longer_than_the_windows_limit() {
        let value = "a".repeat(MAX_WORD_LENGTH + 1);
        let error = validate_word(&value).expect_err("oversized word should be rejected");
        assert_eq!(error.code, ErrorCode::Validation);
    }

    #[test]
    fn trims_and_accepts_one_language_tag() {
        assert_eq!(validate_language(" en-US ").unwrap(), "en-US");
    }

    #[test]
    fn rejects_empty_or_invalid_language_tags() {
        for value in ["", "   ", "en US", "en\nUS", "en-US\0"] {
            let error = validate_language(value).expect_err("invalid language tag");
            assert_eq!(error.code, ErrorCode::Validation);
        }
    }

    #[test]
    fn rejects_language_tags_longer_than_the_provider_limit() {
        let value = "x".repeat(MAX_LANGUAGE_TAG_LENGTH + 1);
        let error = validate_language(&value).expect_err("oversized tag");
        assert_eq!(error.code, ErrorCode::Validation);
    }

    #[test]
    fn check_request_requires_unique_one_to_four_languages() {
        for languages in [
            vec![],
            vec!["en-US".into(); 5],
            vec!["en-US".into(), "EN-us".into()],
        ] {
            let error = validate_check_request("text", &languages).expect_err("invalid languages");
            assert_eq!(error.code, ErrorCode::Validation);
        }
        assert!(validate_check_request("text", &["en-US".into(), "es-ES".into()]).is_ok());
    }

    #[test]
    fn check_request_bounds_utf16_length_and_rejects_nul() {
        let oversized = "a".repeat(MAX_CHECKED_UTF16_UNITS + 1);
        for text in [oversized, "bad\0text".into()] {
            let error = validate_check_request(&text, &["en-US".into()])
                .expect_err("invalid spelling text");
            assert_eq!(error.code, ErrorCode::Validation);
        }
    }

    #[test]
    fn suggestion_requests_use_the_single_word_validation() {
        assert!(validate_word("Albada").is_ok());
        assert_eq!(
            validate_word("two words").expect_err("multiple words").code,
            ErrorCode::Validation
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn reports_native_dictionary_as_windows_only() {
        let error = tauri::async_runtime::block_on(super::add_word_to_native_dictionary(
            "JOI".into(),
            "en-US".into(),
        ))
        .expect_err("non-Windows builds must not provide a native dictionary");
        assert_eq!(error.code, ErrorCode::Io);
    }
}
