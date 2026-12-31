//! Sprog (engelsk som standard, dansk som tilvalg). Kopi af KANi Permissions' `mod/src/i18n.rs`.
//!
//! Hver tekst står med begge sprog på samme sted: `tr!("English {x}", "Dansk {x}")`, så ingen tekst kan mangle et
//! sprog. Sproget er tråd-lokalt og sættes, hvor en handling for en bestemt spiller begynder (et hook, en kommando,
//! en skærm); uden spiller gælder standarden.
//!
//! Aftale med de andre KANi-mods (uden fælles kode): spillerens valg er entity-tagget `kani_lang.en_us` eller
//! `kani_lang.da_dk` på spilleren; kommandoen `/kani language <english/dansk>` sætter det, og det mod, der får
//! kommandoen først, udfører den.

use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
    Da,
}

pub const TAG_PREFIX: &str = "kani_lang.";

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en_us",
            Lang::Da => "da_dk",
        }
    }

    /// `en_us`/`da_dk` (koden), eller hvad en spiller skriver: `english`, `en`, `dansk`, `danish`, `da`.
    pub fn parse(s: &str) -> Option<Lang> {
        match s.to_ascii_lowercase().as_str() {
            "en_us" | "en" | "english" | "engelsk" => Some(Lang::En),
            "da_dk" | "da" | "dansk" | "danish" => Some(Lang::Da),
            _ => None,
        }
    }

    pub fn tag(self) -> String {
        format!("{TAG_PREFIX}{}", self.code())
    }

    /// Sproget i en spillers tags (det første gyldige).
    pub fn from_tags(tags: &[String]) -> Option<Lang> {
        tags.iter().filter_map(|t| t.strip_prefix(TAG_PREFIX)).find_map(Lang::parse)
    }
}

thread_local! {
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::En) };
}

pub fn current() -> Lang {
    CURRENT.with(Cell::get)
}

pub fn da() -> bool {
    current() == Lang::Da
}

/// Sæt sproget for resten af denne handling (fx når klienten får en model).
pub fn set(l: Lang) {
    CURRENT.with(|c| c.set(l));
}

/// Kør `f` med sproget `l` og sæt det gamle tilbage bagefter.
pub fn with<R>(l: Lang, f: impl FnOnce() -> R) -> R {
    let old = current();
    set(l);
    let r = f();
    set(old);
    r
}

/// En tekst på det aktuelle sprog: `tr!("English", "Dansk")` eller med argumenter som `format!`.
#[macro_export]
macro_rules! tr {
    ($en:literal, $da:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::da() { format!($da $(, $arg)*) } else { format!($en $(, $arg)*) }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_are_named_and_tagged() {
        assert_eq!(Lang::parse("Dansk"), Some(Lang::Da));
        assert_eq!(Lang::parse("english"), Some(Lang::En));
        assert_eq!(Lang::parse("klingon"), None);
        assert_eq!(Lang::Da.tag(), "kani_lang.da_dk");
        let tags = vec!["foo".to_owned(), "kani_lang.da_dk".to_owned()];
        assert_eq!(Lang::from_tags(&tags), Some(Lang::Da));
        assert_eq!(Lang::from_tags(&[]), None);
        let n = 3;
        assert_eq!(with(Lang::Da, || tr!("{n} doors", "{n} døre")), "3 døre");
        assert_eq!(with(Lang::En, || tr!("{} doors", "{} døre", n)), "3 doors");
    }

}
