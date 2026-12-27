//! Spell check, done by the system's own checker: `NSSpellChecker` on macOS
//! and the Windows spell checking API. Both use the dictionaries and the
//! learned words the person already has, so nothing is bundled or downloaded.
//! Where there is no system checker (Linux) the command is unavailable.

use crate::app::*;
use crate::edit_tools::{replace_one, Found};
use crate::theme;
use eframe::egui::{self, RichText};
use glide_core::ElementKind;
use std::collections::BTreeSet;
use std::ops::Range;

/// Whether this system can check spelling.
pub fn available() -> bool {
    sys::AVAILABLE
}

/// A word the checker does not know.
#[derive(Clone, Debug)]
struct Issue {
    found: Found,
    word: String,
    guesses: Vec<String>,
    place: String,
}

/// The spelling window's state.
#[derive(Default)]
pub struct Spelling {
    pub open: bool,
    /// Words to leave alone for the rest of this session.
    ignored: BTreeSet<String>,
    issue: Option<Issue>,
    replacement: String,
    fixed: usize,
}

/// Turns a range counted in UTF-16 units, as both systems report it, into bytes of `text`.
#[allow(dead_code)]
fn byte_range(text: &str, start16: usize, len16: usize) -> Option<Range<usize>> {
    let (mut at16, mut start, mut end) = (0usize, None, None);
    for (i, c) in text.char_indices() {
        if at16 == start16 {
            start = Some(i);
        }
        if at16 == start16 + len16 {
            end = Some(i);
        }
        at16 += c.len_utf16();
    }
    if at16 == start16 {
        start = Some(text.len());
    }
    if at16 == start16 + len16 {
        end = Some(text.len());
    }
    Some(start?..end?)
}

/// For `GLIDEDECK_MENU_SELFTEST`: what the system checker makes of a sentence with two mistakes.
#[allow(dead_code)]
pub fn self_test() -> String {
    let text = "This sentense has a speling mistake, naïve café. שלום עולם";
    let words: Vec<&str> = misspelled(text).into_iter().map(|r| &text[r]).collect();
    let (primary, all) = languages();
    format!("available {}, language {primary} of {}, rejects {words:?}, suggests {:?}", available(), all.len(), words.first().map(|w| guesses(w)))
}

/// The writing system a word is in. A dictionary only judges words in its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Latin,
    Hebrew,
    Arabic,
    Cyrillic,
    Greek,
    Hangul,
    Devanagari,
    Other,
}

fn script_of_char(c: char) -> Option<Script> {
    if !c.is_alphabetic() {
        return None;
    }
    Some(match c as u32 {
        0x0000..=0x024F | 0x1E00..=0x1EFF => Script::Latin,
        0x0370..=0x03FF | 0x1F00..=0x1FFF => Script::Greek,
        0x0400..=0x052F => Script::Cyrillic,
        0x0590..=0x05FF | 0xFB1D..=0xFB4F => Script::Hebrew,
        0x0600..=0x06FF | 0x0750..=0x077F => Script::Arabic,
        0x0900..=0x097F => Script::Devanagari,
        0x1100..=0x11FF | 0xAC00..=0xD7AF => Script::Hangul,
        _ => Script::Other,
    })
}

fn script_of_word(word: &str) -> Script {
    word.chars().find_map(script_of_char).unwrap_or(Script::Latin)
}

/// The script of a language code such as `en_GB`, `he` or `ru-RU`.
fn script_of_language(code: &str) -> Script {
    match code.split(['_', '-']).next().unwrap_or("").to_ascii_lowercase().as_str() {
        "he" | "yi" => Script::Hebrew,
        "ar" | "ars" | "fa" | "ur" => Script::Arabic,
        "ru" | "uk" | "bg" | "sr" | "mk" | "be" => Script::Cyrillic,
        "el" => Script::Greek,
        "ko" => Script::Hangul,
        "hi" | "mr" | "ne" => Script::Devanagari,
        "pa" | "te" | "ta" | "bn" | "gu" | "kn" | "ml" | "th" | "ja" | "zh" | "ka" | "hy" => Script::Other,
        _ => Script::Latin,
    }
}

/// The system's main spelling language and every language it has a dictionary for.
fn languages() -> (String, Vec<String>) {
    thread_local! {
        static LANGUAGES: (String, Vec<String>) = sys::languages();
    }
    LANGUAGES.with(|l| l.clone())
}

/// The dictionary to judge words of `script` with: the person's main language
/// when it is written that way, or else the first installed one that is.
fn language_for(script: Script) -> Option<String> {
    if script == Script::Other {
        return None;
    }
    let (primary, all) = languages();
    if script_of_language(&primary) == script {
        return Some(primary);
    }
    all.into_iter().find(|l| script_of_language(l) == script)
}

/// Misspelled words of `text`, in order. A presentation can mix languages, so
/// each writing system in the text is checked with a dictionary of its own.
fn misspelled(text: &str) -> Vec<Range<usize>> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let mut scripts: Vec<Script> = Vec::new();
    for s in text.chars().filter_map(script_of_char) {
        if !scripts.contains(&s) {
            scripts.push(s);
        }
    }
    let mut out: Vec<Range<usize>> = Vec::new();
    for script in scripts {
        let Some(language) = language_for(script) else { continue };
        for (start, len) in sys::misspelled(text, &language) {
            if let Some(r) = byte_range(text, start, len)
                && !r.is_empty()
                && script_of_word(&text[r.clone()]) == script
            {
                out.push(r);
            }
        }
    }
    out.sort_by_key(|r| r.start);
    out.dedup();
    out
}

fn guesses(word: &str) -> Vec<String> {
    language_for(script_of_word(word)).map(|l| sys::guesses(word, &l)).unwrap_or_default()
}

/// The first word in the document the checker rejects and the person has not ignored.
fn next_issue(doc: &glide_core::Document, ignored: &BTreeSet<String>) -> Option<Issue> {
    let pick = |text: &str| misspelled(text).into_iter().find(|r| !ignored.contains(&text[r.clone()]));
    for el in &doc.elements {
        if let ElementKind::Text(t) = &el.kind
            && let Some(range) = pick(&t.content)
        {
            let word = t.content[range.clone()].to_owned();
            let place = if el.name.is_empty() { "In a text box".to_owned() } else { format!("In “{}”", el.name) };
            return Some(Issue { guesses: guesses(&word), found: Found::Text { id: el.id.clone(), range }, word, place });
        }
    }
    for (step, s) in doc.path.iter().enumerate() {
        if let Some(range) = pick(&s.notes) {
            let word = s.notes[range.clone()].to_owned();
            return Some(Issue { guesses: guesses(&word), found: Found::Notes { step, range }, word, place: format!("In the speaker notes of slide {}", step + 1) });
        }
    }
    None
}

fn advance(app: &mut GlideDeckApp) {
    app.spelling.issue = next_issue(&app.doc, &app.spelling.ignored);
    app.spelling.replacement = app.spelling.issue.as_ref().and_then(|i| i.guesses.first().cloned()).unwrap_or_default();
    if let Some(issue) = app.spelling.issue.clone() {
        app.reveal(&issue.found);
    }
}

/// Starts a check from the top of the document.
pub fn start(app: &mut GlideDeckApp, ctx: &egui::Context) {
    if !available() {
        app.notify(ctx, "Spell check uses the system's checker, which this system doesn't have");
        return;
    }
    app.spelling.open = true;
    app.spelling.fixed = 0;
    advance(app);
}

pub fn spelling_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    if !app.spelling.open {
        return;
    }
    let p = theme::palette(ctx);
    let mut open = true;
    #[derive(PartialEq)]
    enum Do {
        Nothing,
        Change,
        Ignore,
        Learn,
        Close,
    }
    let mut todo = Do::Nothing;
    let issue = app.spelling.issue.clone();
    egui::Window::new(RichText::new("Spelling").font(theme::semibold(theme::TITLE)))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-330.0, 64.0))
        .show(ctx, |ui| {
            ui.set_width(320.0);
            let Some(issue) = &issue else {
                let done = match app.spelling.fixed {
                    0 => "No spelling mistakes found.".to_owned(),
                    1 => "That was the last one. 1 word changed.".to_owned(),
                    n => format!("That was the last one. {n} words changed."),
                };
                ui.label(done);
                ui.add_space(8.0);
                if ui.button("Close").clicked() {
                    todo = Do::Close;
                }
                return;
            };
            ui.label(RichText::new("Not in the dictionary").size(theme::SMALL).color(p.text_muted));
            ui.label(RichText::new(&issue.word).font(theme::semibold(theme::TITLE)));
            ui.label(RichText::new(&issue.place).size(theme::SMALL).color(p.text_muted));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Change to").color(p.text_muted));
                ui.add(egui::TextEdit::singleline(&mut app.spelling.replacement).desired_width(210.0));
            });
            if issue.guesses.is_empty() {
                ui.label(RichText::new("No suggestions").size(theme::SMALL).color(p.text_muted));
            } else {
                ui.horizontal_wrapped(|ui| {
                    for g in issue.guesses.iter().take(8) {
                        if ui.selectable_label(*g == app.spelling.replacement, g).clicked() {
                            app.spelling.replacement = g.clone();
                        }
                    }
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let can = !app.spelling.replacement.is_empty() && app.spelling.replacement != issue.word;
                if ui.add_enabled(can, egui::Button::new(RichText::new("Change").color(p.on_accent)).fill(p.accent)).clicked() {
                    todo = Do::Change;
                }
                if ui.button("Ignore").on_hover_text("Leave this word alone until GlideDeck is closed").clicked() {
                    todo = Do::Ignore;
                }
                if ui.button("Add to dictionary").on_hover_text("The system remembers it, in every app").clicked() {
                    todo = Do::Learn;
                }
            });
        });
    let Some(issue) = issue else {
        if !open || todo == Do::Close {
            app.spelling.open = false;
        }
        return;
    };
    match todo {
        Do::Change => {
            let with = app.spelling.replacement.clone();
            replace_one(&mut app.doc, &issue.found, &with);
            app.spelling.fixed += 1;
            advance(app);
        }
        Do::Ignore => {
            app.spelling.ignored.insert(issue.word);
            advance(app);
        }
        Do::Learn => {
            sys::learn(&issue.word);
            // Also ignored here, in case the system is slow to take it in.
            app.spelling.ignored.insert(issue.word);
            advance(app);
        }
        Do::Close => app.spelling.open = false,
        Do::Nothing => {}
    }
    if !open {
        app.spelling.open = false;
    }
}

#[cfg(all(target_os = "macos", not(test)))]
mod sys {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSArray, NSRange, NSString};

    pub const AVAILABLE: bool = true;

    fn checker() -> Option<Retained<AnyObject>> {
        let class = AnyClass::get(c"NSSpellChecker")?;
        // SAFETY: a class method with no arguments that returns the shared object.
        unsafe { msg_send![class, sharedSpellChecker] }
    }

    pub fn languages() -> (String, Vec<String>) {
        let Some(sc) = checker() else { return (String::new(), Vec::new()) };
        // SAFETY: -[NSSpellChecker language] and -[NSSpellChecker availableLanguages], both getters.
        unsafe {
            let primary: Option<Retained<NSString>> = msg_send![&*sc, language];
            let all: Option<Retained<NSArray<NSString>>> = msg_send![&*sc, availableLanguages];
            (primary.map(|l| l.to_string()).unwrap_or_default(), all.map(|a| a.iter().map(|l| l.to_string()).collect()).unwrap_or_default())
        }
    }

    /// Misspelled words as (start, length) in UTF-16 units.
    pub fn misspelled(text: &str, language: &str) -> Vec<(usize, usize)> {
        let Some(sc) = checker() else { return Vec::new() };
        let s = NSString::from_str(text);
        let language = NSString::from_str(language);
        let total = s.length();
        let mut out = Vec::new();
        let mut at = 0usize;
        while at < total {
            // SAFETY: the selector and argument types are those of
            // -[NSSpellChecker checkSpellingOfString:startingAt:language:wrap:inSpellDocumentWithTag:wordCount:].
            let r: NSRange = unsafe {
                msg_send![&*sc, checkSpellingOfString: &*s, startingAt: at as isize, language: Some(&*language), wrap: false, inSpellDocumentWithTag: 0isize, wordCount: std::ptr::null_mut::<isize>()]
            };
            if r.length == 0 || r.location >= total {
                break;
            }
            out.push((r.location, r.length));
            at = r.location + r.length;
        }
        out
    }

    pub fn guesses(word: &str, language: &str) -> Vec<String> {
        let Some(sc) = checker() else { return Vec::new() };
        let s = NSString::from_str(word);
        let language = NSString::from_str(language);
        let range = NSRange { location: 0, length: s.length() };
        // SAFETY: -[NSSpellChecker guessesForWordRange:inString:language:inSpellDocumentWithTag:].
        let found: Option<Retained<NSArray<NSString>>> = unsafe { msg_send![&*sc, guessesForWordRange: range, inString: &*s, language: Some(&*language), inSpellDocumentWithTag: 0isize] };
        found.map(|a| a.iter().map(|g| g.to_string()).collect()).unwrap_or_default()
    }

    pub fn learn(word: &str) {
        let Some(sc) = checker() else { return };
        let s = NSString::from_str(word);
        // SAFETY: -[NSSpellChecker learnWord:].
        let _: () = unsafe { msg_send![&*sc, learnWord: &*s] };
    }
}

#[cfg(all(windows, not(test)))]
mod sys {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use windows::core::{HSTRING, PWSTR};
    use windows::Win32::Foundation::S_OK;
    use windows::Win32::Globalization::{GetUserDefaultLocaleName, ISpellChecker, ISpellCheckerFactory, ISpellingError, SpellCheckerFactory};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IEnumString, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};

    pub const AVAILABLE: bool = true;

    thread_local! {
        static FACTORY: Option<ISpellCheckerFactory> = {
            // SAFETY: plain COM calls on this thread; the result is checked.
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()
            }
        };
        /// One checker per language, made when first needed.
        static CHECKERS: RefCell<HashMap<String, Option<ISpellChecker>>> = RefCell::new(HashMap::new());
    }

    /// Copies out and frees the strings of a COM string list.
    unsafe fn strings(list: &IEnumString, most: usize) -> Vec<String> {
        let mut out = Vec::new();
        while out.len() < most {
            let mut item = [PWSTR::null()];
            let mut got = 0u32;
            // SAFETY: `item` has room for the one string asked for.
            if unsafe { list.Next(&mut item, Some(&mut got)) } != S_OK || got == 0 || item[0].is_null() {
                break;
            }
            // SAFETY: the string is valid until freed, which happens once, right after copying.
            unsafe {
                if let Ok(s) = item[0].to_string() {
                    out.push(s);
                }
                CoTaskMemFree(Some(item[0].0 as *const _));
            }
        }
        out
    }

    pub fn languages() -> (String, Vec<String>) {
        FACTORY.with(|f| {
            let Some(f) = f else { return (String::new(), Vec::new()) };
            // SAFETY: COM calls with checked results.
            let all = unsafe { f.SupportedLanguages().map(|l| strings(&l, 500)).unwrap_or_default() };
            let mut buf = [0u16; 85];
            // SAFETY: the buffer is as long as Windows says a locale name can be.
            let n = unsafe { GetUserDefaultLocaleName(&mut buf) };
            let user = if n > 1 { String::from_utf16_lossy(&buf[..n as usize - 1]) } else { String::new() };
            let has = |l: &str| all.iter().any(|a| a.eq_ignore_ascii_case(l));
            // The person's own language, or its plain form, or English.
            let short = user.split('-').next().unwrap_or("").to_owned();
            let primary = if has(&user) {
                user
            } else if let Some(l) = all.iter().find(|a| a.split('-').next().is_some_and(|p| p.eq_ignore_ascii_case(&short))) {
                l.clone()
            } else if has("en-US") {
                "en-US".to_owned()
            } else {
                all.first().cloned().unwrap_or_default()
            };
            (primary, all)
        })
    }

    fn with_checker<R>(language: &str, f: impl FnOnce(&ISpellChecker) -> R) -> Option<R> {
        CHECKERS.with(|c| {
            let mut map = c.borrow_mut();
            let checker = map.entry(language.to_owned()).or_insert_with(|| {
                // SAFETY: a COM call with a checked result.
                FACTORY.with(|factory| factory.as_ref().and_then(|factory| unsafe { factory.CreateSpellChecker(&HSTRING::from(language)).ok() }))
            });
            checker.as_ref().map(f)
        })
    }

    /// Misspelled words as (start, length) in UTF-16 units.
    pub fn misspelled(text: &str, language: &str) -> Vec<(usize, usize)> {
        with_checker(language, |c| {
            let mut out = Vec::new();
            // SAFETY: COM calls with checked results.
            unsafe {
                let Ok(errors) = c.Check(&HSTRING::from(text)) else { return out };
                loop {
                    let mut e: Option<ISpellingError> = None;
                    if errors.Next(&mut e) != S_OK {
                        break;
                    }
                    let Some(e) = e else { break };
                    if let (Ok(start), Ok(len)) = (e.StartIndex(), e.Length()) {
                        out.push((start as usize, len as usize));
                    }
                }
            }
            out
        })
        .unwrap_or_default()
    }

    pub fn guesses(word: &str, language: &str) -> Vec<String> {
        // SAFETY: COM calls with checked results.
        with_checker(language, |c| unsafe { c.Suggest(&HSTRING::from(word)).map(|l| strings(&l, 12)).unwrap_or_default() }).unwrap_or_default()
    }

    pub fn learn(word: &str) {
        let (primary, _) = languages();
        with_checker(&primary, |c| {
            // SAFETY: a COM call; failing to learn a word is harmless.
            let _ = unsafe { c.Add(&HSTRING::from(word)) };
        });
    }
}

#[cfg(any(test, not(any(target_os = "macos", windows))))]
mod sys {
    pub const AVAILABLE: bool = false;

    pub fn languages() -> (String, Vec<String>) {
        (String::new(), Vec::new())
    }

    pub fn misspelled(_text: &str, _language: &str) -> Vec<(usize, usize)> {
        Vec::new()
    }

    pub fn guesses(_word: &str, _language: &str) -> Vec<String> {
        Vec::new()
    }

    pub fn learn(_word: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_ranges_become_byte_ranges() {
        // "é" is one UTF-16 unit and two bytes; "😀" is two units and four bytes.
        let text = "é😀 wrd";
        assert_eq!(byte_range(text, 4, 3).map(|r| &text[r]), Some("wrd"));
        assert_eq!(byte_range(text, 0, 1).map(|r| &text[r]), Some("é"));
        assert_eq!(byte_range(text, 1, 2).map(|r| &text[r]), Some("😀"));
        assert_eq!(byte_range(text, 2, 1), None, "the middle of a surrogate pair is no place to cut");
        assert_eq!(byte_range(text, 40, 2), None);
    }

    #[test]
    fn words_are_judged_by_a_dictionary_of_their_own_script() {
        assert_eq!(script_of_word("café"), Script::Latin);
        assert_eq!(script_of_word("שלום"), Script::Hebrew);
        assert_eq!(script_of_word("«привет»"), Script::Cyrillic);
        assert_eq!(script_of_language("en_GB"), Script::Latin);
        assert_eq!(script_of_language("he"), Script::Hebrew);
        assert_eq!(script_of_language("ru-RU"), Script::Cyrillic);
        assert_eq!(script_of_language("pt_BR"), Script::Latin);
    }
}
