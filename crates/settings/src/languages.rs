// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! Languages as a menu of an app's own language offers them: those the app supports
//! ([`supported`]), sorted ([`choices`]) and named in themselves ([`name`]). The hub's app
//! page and `droiduin settings` show them.

use std::{fs, path::Path};

use crate::parse_locale_tags;

/// The languages the app at `app_dir` supports, from its `locales` file (none without one).
pub fn supported(app_dir: &Path) -> Vec<String> {
    fs::read_to_string(app_dir.join("locales"))
        .map(|text| {
            text.lines()
                .filter(|l| parse_locale_tags(l).is_some_and(|t| t.len() == 1))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The menu's languages, sorted by name: `supported` without pseudo-locales, plus `current`
/// when the app chose one outside them.
pub fn choices(supported: &[String], current: Option<&str>) -> Vec<String> {
    let mut tags: Vec<String> = supported
        .iter()
        .filter(|t| !matches!(t.as_str(), "en-XA" | "en-XC" | "ar-XB"))
        .cloned()
        .collect();
    if let Some(c) = current
        && !tags.iter().any(|t| t == c)
    {
        tags.push(c.to_owned());
    }
    tags.sort_by_cached_key(|t| (name(t).to_lowercase(), t.clone()));
    tags.dedup();
    tags
}

/// `tag`'s language in itself, with the rest of the tag (script, region) in parentheses:
/// `de` "Deutsch", `pt-BR` "Português (BR)"; the tag itself for a language not listed.
pub fn name(tag: &str) -> String {
    let (language, rest) = tag.split_once('-').unwrap_or((tag, ""));
    let Some(&(_, endonym)) = ENDONYMS
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(language))
    else {
        return tag.to_owned();
    };
    if rest.is_empty() {
        endonym.to_owned()
    } else {
        format!("{endonym} ({rest})")
    }
}

/// Languages by ISO 639 code, named in themselves: the languages Android and AndroidX ship
/// translations for, with the legacy codes Android's resources still use (`in`, `iw`, `ji`).
const ENDONYMS: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("am", "አማርኛ"),
    ("ar", "العربية"),
    ("as", "অসমীয়া"),
    ("ast", "Asturianu"),
    ("az", "Azərbaycan"),
    ("be", "Беларуская"),
    ("bg", "Български"),
    ("bn", "বাংলা"),
    ("bo", "བོད་སྐད་"),
    ("br", "Brezhoneg"),
    ("bs", "Bosanski"),
    ("ca", "Català"),
    ("ckb", "کوردیی ناوەندی"),
    ("cs", "Čeština"),
    ("cy", "Cymraeg"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("el", "Ελληνικά"),
    ("en", "English"),
    ("eo", "Esperanto"),
    ("es", "Español"),
    ("et", "Eesti"),
    ("eu", "Euskara"),
    ("fa", "فارسی"),
    ("fi", "Suomi"),
    ("fil", "Filipino"),
    ("fr", "Français"),
    ("fy", "Frysk"),
    ("ga", "Gaeilge"),
    ("gd", "Gàidhlig"),
    ("gl", "Galego"),
    ("gu", "ગુજરાતી"),
    ("ha", "Hausa"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("hr", "Hrvatski"),
    ("hu", "Magyar"),
    ("hy", "Հայերեն"),
    ("ia", "Interlingua"),
    ("id", "Indonesia"),
    ("in", "Indonesia"),
    ("is", "Íslenska"),
    ("it", "Italiano"),
    ("iw", "עברית"),
    ("ja", "日本語"),
    ("ji", "ייִדיש"),
    ("jv", "Jawa"),
    ("ka", "ქართული"),
    ("kab", "Taqbaylit"),
    ("kk", "Қазақ"),
    ("km", "ខ្មែរ"),
    ("kn", "ಕನ್ನಡ"),
    ("ko", "한국어"),
    ("ku", "Kurdî"),
    ("ky", "Кыргызча"),
    ("la", "Latina"),
    ("lb", "Lëtzebuergesch"),
    ("lo", "ລາວ"),
    ("lt", "Lietuvių"),
    ("lv", "Latviešu"),
    ("mk", "Македонски"),
    ("ml", "മലയാളം"),
    ("mn", "Монгол"),
    ("mr", "मराठी"),
    ("ms", "Melayu"),
    ("mt", "Malti"),
    ("my", "မြန်မာ"),
    ("nb", "Norsk bokmål"),
    ("ne", "नेपाली"),
    ("nl", "Nederlands"),
    ("nn", "Norsk nynorsk"),
    ("no", "Norsk"),
    ("oc", "Occitan"),
    ("or", "ଓଡ଼ିଆ"),
    ("pa", "ਪੰਜਾਬੀ"),
    ("pl", "Polski"),
    ("ps", "پښتو"),
    ("pt", "Português"),
    ("ro", "Română"),
    ("ru", "Русский"),
    ("rw", "Kinyarwanda"),
    ("sat", "ᱥᱟᱱᱛᱟᱲᱤ"),
    ("sc", "Sardu"),
    ("sd", "سنڌي"),
    ("si", "සිංහල"),
    ("sk", "Slovenčina"),
    ("sl", "Slovenščina"),
    ("so", "Soomaali"),
    ("sq", "Shqip"),
    ("sr", "Српски"),
    ("sv", "Svenska"),
    ("sw", "Kiswahili"),
    ("ta", "தமிழ்"),
    ("te", "తెలుగు"),
    ("tg", "Тоҷикӣ"),
    ("th", "ไทย"),
    ("tk", "Türkmen"),
    ("tl", "Filipino"),
    ("tr", "Türkçe"),
    ("tt", "Татар"),
    ("ug", "ئۇيغۇرچە"),
    ("uk", "Українська"),
    ("ur", "اردو"),
    ("uz", "Oʻzbek"),
    ("vi", "Tiếng Việt"),
    ("yi", "ייִדיש"),
    ("yue", "粵語"),
    ("zh", "中文"),
    ("zu", "isiZulu"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_languages_in_themselves() {
        assert_eq!(name("de"), "Deutsch");
        assert_eq!(name("pt-BR"), "Português (BR)");
        assert_eq!(name("zh-Hant-TW"), "中文 (Hant-TW)");
        assert_eq!(name("xx-YY"), "xx-YY");
        let mut codes: Vec<_> = ENDONYMS.iter().map(|(c, _)| *c).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), ENDONYMS.len(), "a code is listed twice");
    }

    #[test]
    fn choices_sort_by_name_and_keep_the_current_one() {
        let supported = ["fr", "de", "en-XA", "ja", "en"].map(String::from);
        assert_eq!(choices(&supported, None), ["de", "en", "fr", "ja"]);
        assert_eq!(choices(&supported, Some("de")), ["de", "en", "fr", "ja"]);
        assert_eq!(
            choices(&supported, Some("es")),
            ["de", "en", "es", "fr", "ja"]
        );
    }

    #[test]
    fn reads_the_supported_file() {
        let dir = std::env::temp_dir().join(format!("settings-languages-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert!(supported(&dir).is_empty());
        fs::write(dir.join("locales"), "de\nen\nbad tag\nfr,it\nsr-Latn\n").unwrap();
        assert_eq!(supported(&dir), ["de", "en", "sr-Latn"]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
