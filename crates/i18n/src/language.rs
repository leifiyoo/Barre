/// A language Barre speaks. All are written from left to right: the layout of
/// the app cannot be mirrored yet, so Arabic and Hebrew are not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    German,
    Spanish,
    French,
    Italian,
    Portuguese,
    Dutch,
    Polish,
    Swedish,
    Turkish,
    Russian,
    Ukrainian,
    Hindi,
    Indonesian,
    Japanese,
    Korean,
    ChineseSimplified,
    ChineseTraditional,
}

use Language::*;

impl Language {
    /// In the order of the list the user picks from.
    pub const ALL: [Language; 18] = [
        English,
        German,
        Spanish,
        French,
        Italian,
        Portuguese,
        Dutch,
        Polish,
        Swedish,
        Turkish,
        Russian,
        Ukrainian,
        Hindi,
        Indonesian,
        Japanese,
        Korean,
        ChineseSimplified,
        ChineseTraditional,
    ];

    /// How the settings store it.
    pub fn code(self) -> &'static str {
        match self {
            English => "en",
            German => "de",
            Spanish => "es",
            French => "fr",
            Italian => "it",
            Portuguese => "pt",
            Dutch => "nl",
            Polish => "pl",
            Swedish => "sv",
            Turkish => "tr",
            Russian => "ru",
            Ukrainian => "uk",
            Hindi => "hi",
            Indonesian => "id",
            Japanese => "ja",
            Korean => "ko",
            ChineseSimplified => "zh-Hans",
            ChineseTraditional => "zh-Hant",
        }
    }

    /// Its name for those who speak it, so that they find it in any language.
    pub fn name(self) -> &'static str {
        match self {
            English => "English",
            German => "Deutsch",
            Spanish => "Español",
            French => "Français",
            Italian => "Italiano",
            Portuguese => "Português",
            Dutch => "Nederlands",
            Polish => "Polski",
            Swedish => "Svenska",
            Turkish => "Türkçe",
            Russian => "Русский",
            Ukrainian => "Українська",
            Hindi => "हिन्दी",
            Indonesian => "Bahasa Indonesia",
            Japanese => "日本語",
            Korean => "한국어",
            ChineseSimplified => "简体中文",
            ChineseTraditional => "繁體中文",
        }
    }

    /// The language of a locale as systems name it, such as `de-AT`,
    /// `pt_BR.UTF-8` or `zh-TW`.
    pub fn of_locale(locale: &str) -> Option<Language> {
        let lower = locale.to_ascii_lowercase();
        let mut parts = lower.split(['-', '_', '.', '@']);
        let first = parts.next()?;
        if first == "zh" {
            // An explicit script wins over the region. A user in Taiwan
            // can still choose Simplified Chinese.
            let mut regional = ChineseSimplified;
            for part in parts {
                match part {
                    "hant" => return Some(ChineseTraditional),
                    "hans" => return Some(ChineseSimplified),
                    "tw" | "hk" | "mo" => regional = ChineseTraditional,
                    _ => {}
                }
            }
            return Some(regional);
        }
        // Old names that some systems still use.
        let first = match first {
            "in" => "id",
            other => other,
        };
        Self::ALL.into_iter().find(|one| one.code() == first)
    }

    /// The one the system is set to, or English.
    pub fn of_system() -> Language {
        sys_locale::get_locales()
            .find_map(|locale| Language::of_locale(&locale))
            .unwrap_or(English)
    }

    /// Which of the forms of a counted word goes with `count`, after the rules
    /// of CLDR for whole numbers.
    pub(crate) fn plural(self, count: u64) -> usize {
        let (ten, hundred) = (count % 10, count % 100);
        let few = (2..=4).contains(&ten) && !(12..=14).contains(&hundred);
        match self {
            Indonesian | Japanese | Korean | ChineseSimplified | ChineseTraditional => 0,
            French | Portuguese | Hindi => usize::from(count > 1),
            Polish if count == 1 => 0,
            Polish if few => 1,
            Polish => 2,
            Russian | Ukrainian if ten == 1 && hundred != 11 => 0,
            Russian | Ukrainian if few => 1,
            Russian | Ukrainian => 2,
            _ => usize::from(count != 1),
        }
    }
}
