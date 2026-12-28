// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! An app's language in the hub: its page's Language section, a menu of "System default" and
//! the languages the app supports, as Android 13's per-app language setting offers them.
//!
//! The supported languages are those it set at run time (`LocaleManager.setOverrideLocaleConfig`,
//! kept in `permissions.toml`), else `data/app/<pkg>/locales`, which `droiduin install` and
//! `run` write from the app's `localeConfig` or its resources. The choice is the app's
//! `locales` in `permissions.toml`, which the app writes too (`setApplicationLocales`); a
//! running app sees the change through its settings watch and recreates its activities in
//! the new language. Languages are named in themselves ("Deutsch"), as Android's picker does.

use gpui::{App, Entity, ParentElement as _, SharedString};

use settings::languages::{choices, name};

use crate::{
    prefs::Prefs,
    ui::{self, Card, Row},
};

/// The Language section of `package`'s page; `supported` from
/// [`settings::languages::supported`].
pub fn section(prefs: &Entity<Prefs>, package: &str, supported: &[String], cx: &App) -> gpui::Div {
    let perms = prefs.read(cx).permissions();
    let current = perms.locales(package).first().cloned();
    let tags = choices(
        perms.locale_config(package).unwrap_or(supported),
        current.as_deref(),
    );
    let mut labels = vec![SharedString::from("System default")];
    labels.extend(tags.iter().map(|t| SharedString::from(name(t))));
    let selected = current
        .as_ref()
        .and_then(|c| tags.iter().position(|t| t == c))
        .map_or(0, |i| i + 1);
    let description = match &current {
        Some(_) => format!(
            "The app shows {}, then the system's languages.",
            labels[selected]
        ),
        None => "The app follows the system's languages.".to_owned(),
    };
    let (prefs, owned) = (prefs.clone(), package.to_owned());
    let menu = ui::menu_button(
        SharedString::from(format!("language-{package}")),
        "App language",
        labels,
        selected,
        move |i, _, cx| {
            let locales: Vec<String> = i
                .checked_sub(1)
                .map(|i| tags[i].clone())
                .into_iter()
                .collect();
            eprintln!("hub: {owned} locales = {}", locales.join(","));
            prefs.update(cx, |p, cx| {
                p.edit_permissions(cx, |ps| {
                    ps.apps.entry(owned.clone()).or_default().locales = locales
                })
            });
        },
    );
    ui::section(
        "Language",
        "The language the app shows, if it differs from the system's.",
        cx,
    )
    .child(
        Card::new().child(
            Row::new("App language")
                .description(description)
                .control(menu),
        ),
    )
}
