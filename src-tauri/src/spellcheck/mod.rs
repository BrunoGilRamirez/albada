//! Local Windows spellcheck provider and language discovery.
//!
//! Language discovery distinguishes an available empty dictionary set from a
//! provider failure: `Ok(Vec::new())` is a successful probe with no installed
//! languages, while an error means the provider could not be queried.

use crate::error::AppError;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordRange {
    pub word: String,
    pub start: usize,
    pub end: usize,
}

/// Finds words in authored Markdown prose and reports textarea UTF-16 ranges.
/// Parser-transformed text is skipped when its source range is ambiguous.
pub fn prose_words(source: &str) -> Vec<WordRange> {
    let mut ranges = Vec::new();
    let mut utf16_prefix = vec![0usize; source.len() + 1];
    let mut units = 0usize;
    for (byte, character) in source.char_indices() {
        utf16_prefix[byte] = units;
        units += character.len_utf16();
        for slot in utf16_prefix
            .iter_mut()
            .take(byte + character.len_utf8())
            .skip(byte + 1)
        {
            *slot = units;
        }
    }
    utf16_prefix[source.len()] = units;

    let mut in_code_block = false;
    let mut in_inline_html = false;
    for (event, range) in Parser::new(source).into_offset_iter() {
        match &event {
            Event::Start(Tag::CodeBlock(_)) => {
                in_code_block = true;
                continue;
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                continue;
            }
            _ if in_code_block => continue,
            Event::InlineHtml(html) => {
                let markup = html.trim();
                if markup.starts_with("</") {
                    in_inline_html = false;
                } else if markup.starts_with('<')
                    && !markup.ends_with("/>")
                    && !markup.starts_with("<!--")
                {
                    in_inline_html = true;
                }
                continue;
            }
            _ if in_inline_html => continue,
            _ => {}
        }
        let Event::Text(text) = event else { continue };
        let Some(original) = source.get(range.clone()) else {
            continue;
        };
        if original != text.as_ref() {
            continue;
        }
        for (start, end) in tokenize_prose(original) {
            let byte_start = range.start + start;
            let byte_end = range.start + end;
            let Some(word) = source.get(byte_start..byte_end) else {
                continue;
            };
            ranges.push(WordRange {
                word: word.to_owned(),
                start: utf16_prefix[byte_start],
                end: utf16_prefix[byte_end],
            });
        }
    }
    ranges.sort_by_key(|word| word.start);
    ranges
}

/// Applies mixed-language acceptance to pre-scanned source ranges. The exact
/// token text is cached for the duration of this request only.
pub fn check_words(
    words: Vec<WordRange>,
    languages: &[String],
    mut accepts: impl FnMut(&str, &str) -> Result<bool, AppError>,
) -> Result<Vec<WordRange>, AppError> {
    let mut cache = HashMap::<String, bool>::new();
    let mut findings = Vec::new();
    for word in words {
        let accepted = if let Some(accepted) = cache.get(&word.word) {
            *accepted
        } else {
            let mut accepted = false;
            for language in languages {
                if accepts(language, &word.word)? {
                    accepted = true;
                    break;
                }
            }
            cache.insert(word.word.clone(), accepted);
            accepted
        };
        if !accepted {
            findings.push(word);
        }
    }
    Ok(findings)
}

fn tokenize_prose(text: &str) -> Vec<(usize, usize)> {
    let mut words = Vec::new();
    let mut start = None;
    let mut previous = None;
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];
        let lower = rest.to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("www.")
        {
            if let Some(word_start) = start.take() {
                words.push((word_start, index));
            }
            while index < text.len() {
                let character = text[index..]
                    .chars()
                    .next()
                    .expect("valid character boundary");
                if character.is_whitespace() || matches!(character, '<' | '>' | ')' | ']') {
                    break;
                }
                index += character.len_utf8();
            }
            previous = None;
            continue;
        }
        let character = rest.chars().next().expect("valid character boundary");
        if is_word_character(character) {
            start.get_or_insert(index);
            previous = Some(character);
        } else if is_apostrophe(character) {
            let next_is_word = text[index + character.len_utf8()..]
                .chars()
                .next()
                .is_some_and(is_word_character);
            if start.is_some() && previous.is_some_and(is_word_character) && next_is_word {
                previous = Some(character);
            } else if let Some(word_start) = start.take() {
                words.push((word_start, index));
                previous = None;
            }
        } else if let Some(word_start) = start.take() {
            let token = &text[word_start..index];
            if !looks_like_url(token) {
                words.push((word_start, index));
            }
            previous = None;
        }
        index += character.len_utf8();
    }
    if let Some(word_start) = start {
        let token = &text[word_start..];
        if !looks_like_url(token) {
            words.push((word_start, text.len()));
        }
    }
    words
}

fn is_word_character(character: char) -> bool {
    character.is_alphabetic()
        || matches!(character as u32, 0x0300..=0x036f | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x20d0..=0x20ff | 0xfe20..=0xfe2f)
}

fn is_apostrophe(character: char) -> bool {
    matches!(character, '\'' | '’')
}

fn looks_like_url(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.")
}

/// Source for the exact canonical tags exposed by an installed dictionary
/// provider.
pub trait LanguageSource {
    fn supported_languages(&self) -> Result<Vec<String>, AppError>;
}

/// Returns provider tags sorted case-insensitively and deduplicated while
/// retaining the first canonical spelling reported by the provider.
pub fn discover_languages(source: &impl LanguageSource) -> Result<Vec<String>, AppError> {
    let mut languages = source.supported_languages()?;
    languages.retain(|language| !language.trim().is_empty());
    languages.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then_with(|| left.cmp(right))
    });
    languages.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    Ok(languages)
}

/// Queries the native provider on Windows. Other platforms return an explicit
/// unavailable error; an empty successful list remains a distinct result.
pub fn supported_languages() -> Result<Vec<String>, AppError> {
    #[cfg(windows)]
    {
        discover_languages(&windows::WindowsSpellcheckProvider)
    }

    #[cfg(not(windows))]
    {
        Err(AppError::io(
            "Windows spellcheck is only available on Windows.",
        ))
    }
}

#[cfg(windows)]
pub mod windows;

#[cfg(test)]
mod tests {
    use super::{check_words, discover_languages, prose_words, LanguageSource};
    use crate::error::{AppError, ErrorCode};

    struct FakeLanguageSource(Result<Vec<String>, AppError>);

    impl LanguageSource for FakeLanguageSource {
        fn supported_languages(&self) -> Result<Vec<String>, AppError> {
            self.0.clone()
        }
    }

    #[test]
    fn sorts_case_insensitively_and_deduplicates_without_changing_provider_spelling() {
        let source = FakeLanguageSource(Ok(vec![
            "fr-FR".into(),
            "EN-us".into(),
            "es-ES".into(),
            "en-US".into(),
            "de-DE".into(),
            "  ".into(),
        ]));

        assert_eq!(
            discover_languages(&source).expect("available language list"),
            ["de-DE", "EN-us", "es-ES", "fr-FR"]
        );
    }

    #[test]
    fn empty_available_dictionary_set_is_successful() {
        let source = FakeLanguageSource(Ok(Vec::new()));
        assert!(discover_languages(&source)
            .expect("empty available language set")
            .is_empty());
    }

    #[test]
    fn provider_failure_is_distinct_from_an_empty_set() {
        let source = FakeLanguageSource(Err(AppError::io("synthetic provider failure")));
        let error = discover_languages(&source).expect_err("provider failure");
        assert_eq!(error.code, ErrorCode::Io);
    }

    #[test]
    fn markdown_prose_ranges_skip_code_and_link_destinations() {
        let source = "# Hello mundo\n\n`errror` [typpo](https://example.invalid/typpo)\n\n```\nwrongword\n```\n\nStraße errror";
        let words = prose_words(source);
        let tokens = words
            .iter()
            .map(|item| item.word.as_str())
            .collect::<Vec<_>>();
        assert_eq!(tokens, ["Hello", "mundo", "typpo", "Straße", "errror"]);
        for item in words {
            assert!(item.end > item.start);
            assert_eq!(item.word.encode_utf16().count(), item.end - item.start);
        }
    }

    #[test]
    fn markdown_ranges_are_utf16_after_emoji_and_keep_apostrophes() {
        let words = prose_words("😀 hola errror l’amour");
        assert_eq!(words[1].word, "errror");
        assert_eq!((words[1].start, words[1].end), (8, 14));
        assert_eq!(words[2].word, "l’amour");
    }

    #[test]
    fn markdown_prose_skips_bare_urls_and_inline_html() {
        let words = prose_words("See https://example.invalid/typpo and <span>wrongword</span>.");
        assert_eq!(
            words
                .iter()
                .map(|item| item.word.as_str())
                .collect::<Vec<_>>(),
            ["See", "and"]
        );
    }

    #[test]
    fn mixed_dictionary_checks_cache_tokens_and_preserve_source_ranges() {
        let words = prose_words("hola world errror errror");
        let languages = ["es-ES".to_owned(), "en-US".to_owned()];
        let mut calls = Vec::new();
        let findings = check_words(words, &languages, |language, word| {
            calls.push((language.to_owned(), word.to_owned()));
            Ok(matches!(
                (language, word),
                ("es-ES", "hola") | ("en-US", "world")
            ))
        })
        .expect("fake dictionary checks");
        assert_eq!(
            findings
                .iter()
                .map(|word| word.word.as_str())
                .collect::<Vec<_>>(),
            ["errror", "errror"]
        );
        assert_eq!(
            findings.iter().map(|word| word.start).collect::<Vec<_>>(),
            [11, 18]
        );
        assert_eq!(
            calls,
            [
                ("es-ES".into(), "hola".into()),
                ("es-ES".into(), "world".into()),
                ("en-US".into(), "world".into()),
                ("es-ES".into(), "errror".into()),
                ("en-US".into(), "errror".into())
            ]
        );
    }

    #[test]
    fn checker_failure_is_unavailable_not_a_spelling_finding() {
        let words = prose_words("errror");
        let error = check_words(words, &["en-US".to_owned()], |_, _| {
            Err(AppError::io("synthetic checker failure"))
        })
        .expect_err("provider failure must be returned");
        assert_eq!(error.code, ErrorCode::Io);
    }
}
