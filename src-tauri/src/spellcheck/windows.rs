//! Windows spellcheck COM adapter.
//!
//! Every public function is called from a blocking worker. COM initialization,
//! interfaces, enumerators and checkers remain on that worker thread, and each
//! successful `CoInitializeEx` is balanced there by `CoUninitialize`.

use std::ffi::c_void;

use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IEnumString,
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};

use crate::error::AppError;
use crate::spellcheck::LanguageSource;

pub struct WindowsSpellcheckProvider;

impl LanguageSource for WindowsSpellcheckProvider {
    fn supported_languages(&self) -> Result<Vec<String>, AppError> {
        with_factory(enumerate_languages)
    }
}

/// Adds a word to the user's native dictionary using an exact provider tag.
pub fn add_word(word: &str, language: &str) -> Result<(), AppError> {
    with_factory(|factory| {
        let language = HSTRING::from(language);
        let language_ptr = PCWSTR(language.as_ptr());
        let supported = unsafe { factory.IsSupported(language_ptr) }
            .map_err(|_| provider_error("check-language"))?;
        if !supported.as_bool() {
            return Err(AppError::validation(
                "The selected Windows spellcheck language is unavailable.",
            ));
        }

        let checker = unsafe { factory.CreateSpellChecker(language_ptr) }
            .map_err(|_| provider_error("create-checker"))?;
        let word = HSTRING::from(word);
        unsafe { checker.Add(&word) }.map_err(|_| provider_error("add-word"))
    })
}

pub fn suggest_spellings(word: &str, language: &str) -> Result<Vec<String>, AppError> {
    with_factory(|factory| {
        let language = HSTRING::from(language);
        let language_ptr = PCWSTR(language.as_ptr());
        let supported = unsafe { factory.IsSupported(language_ptr) }
            .map_err(|_| provider_error("check-language"))?;
        if !supported.as_bool() {
            return Err(AppError::validation(
                "The selected Windows spellcheck language is unavailable.",
            ));
        }
        let checker = unsafe { factory.CreateSpellChecker(language_ptr) }
            .map_err(|_| provider_error("create-checker"))?;
        let word = HSTRING::from(word);
        let enumerator =
            unsafe { checker.Suggest(&word) }.map_err(|_| provider_error("suggest-word"))?;
        Ok(collect_enum_strings(&enumerator)?
            .into_iter()
            .take(8)
            .collect())
    })
}

/// Checks Markdown prose with one checker per exact language tag on this COM
/// worker. A word is reported only when every selected dictionary rejects it.
pub fn check_markdown(text: &str, languages: &[String]) -> Result<Vec<super::WordRange>, AppError> {
    let words = super::prose_words(text);
    if words.is_empty() {
        return Ok(Vec::new());
    }
    with_factory(|factory| {
        let mut checkers = Vec::with_capacity(languages.len());
        for language in languages {
            let language = HSTRING::from(language.as_str());
            let supported = unsafe { factory.IsSupported(PCWSTR(language.as_ptr())) }
                .map_err(|_| provider_error("check-language"))?;
            if !supported.as_bool() {
                return Err(AppError::validation(
                    "A selected Windows spellcheck language is unavailable.",
                ));
            }
            let checker = unsafe { factory.CreateSpellChecker(PCWSTR(language.as_ptr())) }
                .map_err(|_| provider_error("create-checker"))?;
            checkers.push(checker);
        }

        super::check_words(words, languages, |language, word| {
            let index = languages
                .iter()
                .position(|candidate| candidate == language)
                .ok_or_else(|| provider_error("resolve-language"))?;
            has_spelling_error(&checkers[index], word).map(|has_error| !has_error)
        })
    })
}

fn has_spelling_error(checker: &ISpellChecker, word: &str) -> Result<bool, AppError> {
    let word = HSTRING::from(word);
    let enumerator = unsafe { checker.Check(&word) }.map_err(|_| provider_error("check-word"))?;
    let mut error = None;
    let status = unsafe { enumerator.Next(&mut error) };
    if status.is_err() {
        return Err(provider_error("read-check-result"));
    }
    Ok(error.is_some())
}

fn with_factory<T>(
    operation: impl FnOnce(&ISpellCheckerFactory) -> Result<T, AppError>,
) -> Result<T, AppError> {
    let apartment = ComApartment::initialize()?;
    let factory = unsafe { CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) }
        .map_err(|_| provider_error("create-factory"))?;
    let result = operation(&factory);
    drop(factory);
    drop(apartment);
    result
}

fn enumerate_languages(factory: &ISpellCheckerFactory) -> Result<Vec<String>, AppError> {
    let enumerator = unsafe { factory.SupportedLanguages() }
        .map_err(|_| provider_error("enumerate-languages"))?;
    collect_enum_strings(&enumerator)
}

fn collect_enum_strings(enumerator: &IEnumString) -> Result<Vec<String>, AppError> {
    let mut values = Vec::new();
    loop {
        let mut buffer = [PWSTR::null()];
        let mut fetched = 0u32;
        let status = unsafe { enumerator.Next(&mut buffer, Some(&mut fetched)) };
        let allocated = buffer[0];

        if status.is_err() {
            free_com_string(allocated);
            return Err(provider_error("read-language-tag"));
        }
        if fetched == 0 {
            free_com_string(allocated);
            break;
        }
        if allocated.is_null() {
            return Err(provider_error("read-language-tag"));
        }

        let copied = unsafe { PCWSTR(allocated.0).to_string() };
        free_com_string(allocated);
        values.push(copied.map_err(|_| provider_error("copy-language-tag"))?);
    }
    Ok(values)
}

fn free_com_string(value: PWSTR) {
    if !value.is_null() {
        unsafe { CoTaskMemFree(Some(value.0.cast::<c_void>())) };
    }
}

struct ComApartment;

impl ComApartment {
    fn initialize() -> Result<Self, AppError> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
            .ok()
            .map_err(|_| provider_error("initialize-com"))?;
        Ok(Self)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn provider_error(operation: &'static str) -> AppError {
    log::error!("Windows spellcheck provider operation failed: {operation}");
    AppError::io("Windows spellcheck is unavailable.")
}
