//! The extra parts Droiduin can add, apart from any window: the web engine ([`web`]), microG
//! ([`google`]), ARM translation ([`arm`]) and Kokoro's voices ([`voices`]). Each module finds,
//! downloads, checks and installs its own; Droiduin Hub's Components page calls them, and
//! `droiduin component add` does through [`add`], for another program's window.
//!
//! Added in Andromeda's copy, from what the hub had: only the code that needs no window moved.

pub mod arm;
pub mod google;
pub mod http;
pub mod voices;
pub mod web;

use std::{
    cell::RefCell,
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};

use prefix::{Prefix, components::Component};

/// A part, named by what it is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Chromium (CEF), for apps that show web pages.
    Web,
    /// microG, for apps that wait for Google.
    Google,
    /// ARM translation, for apps made only for phones.
    PhoneOnly,
    /// Kokoro's voices, for apps that read aloud.
    Voices,
}

impl Part {
    pub const ALL: [Part; 4] = [Part::Web, Part::Google, Part::PhoneOnly, Part::Voices];

    /// The name on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Part::Web => "web",
            Part::Google => "google",
            Part::PhoneOnly => "phone-only",
            Part::Voices => "voices",
        }
    }

    pub fn from_key(key: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|p| p.key() == key)
    }

    /// Where it is under the prefix.
    pub fn component(self, prefix: &Prefix) -> Component {
        match self {
            Part::Web => prefix.cef(),
            Part::Google => google::install::component(prefix),
            Part::PhoneOnly => prefix.arm64_bridge(),
            Part::Voices => speech::kokoro::component::component(&prefix.root),
        }
    }

    /// How much [`add`] downloads, where that is known before it starts.
    pub fn download_size(self) -> Option<u64> {
        match self {
            Part::Web => None,
            Part::Google => Some(google::install::download_size()),
            Part::PhoneOnly => arm::download::published().map(|p| p.size),
            Part::Voices => Some(speech::kokoro::component::download_size()),
        }
    }
}

/// What [`add`] is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Asking which version is the newest one.
    Looking,
    Downloading {
        done: u64,
        total: u64,
    },
    /// Unpacking, checking or installing what came.
    Installing,
    /// Building it on this computer: a build from source has no download of ARM translation.
    Building,
}

/// The programs [`add`] runs.
pub struct Programs<'a> {
    /// `droiduin` with these arguments; `Err` is why it failed.
    pub droiduin: &'a mut google::install::Cli<'a>,
    /// The `droiduin-webview` helper, which checks a web engine before it is used.
    pub webview: Option<&'a Path>,
}

/// Downloads, checks and installs the newest version of `part` this Droiduin can use; an
/// installed one is updated. Nothing changes when it fails.
pub fn add(
    prefix: &Prefix,
    part: Part,
    programs: Programs,
    report: &mut dyn FnMut(Step),
) -> Result<(), String> {
    let cancel = Arc::new(AtomicBool::new(false));
    match part {
        Part::Web => {
            let helper = programs
                .webview
                .ok_or("droiduin-webview is not installed next to droiduin")?;
            report(Step::Looking);
            let report = RefCell::new(report);
            web::update(&prefix.cef(), helper, web::Job::Install, &|news| {
                use web::install::Progress;
                let step = match news {
                    web::News::Found(_) => return,
                    web::News::Progress(p) => match p {
                        Progress::Index => Step::Looking,
                        Progress::Downloading { done, total } => Step::Downloading { done, total },
                        Progress::Extracting | Progress::Checking => Step::Installing,
                    },
                };
                (report.borrow_mut())(step);
            })?;
        }
        Part::Google => google::install::install(
            prefix,
            &cancel,
            &mut |p| {
                report(match p {
                    google::install::Progress::Downloading { done, total } => {
                        Step::Downloading { done, total }
                    }
                    google::install::Progress::Installing(_) => Step::Installing,
                });
            },
            &mut http::open,
            programs.droiduin,
        )?,
        Part::PhoneOnly => match arm::download::published() {
            Some(published) => {
                let total = published.size;
                let mut on = |done| report(Step::Downloading { done, total });
                arm::download::install(
                    &prefix.arm64_bridge(),
                    &published,
                    &cancel,
                    &mut on,
                    &mut http::open,
                )?;
            }
            None => {
                report(Step::Building);
                (programs.droiduin)(&["component", "build", "arm64-bridge"])?;
            }
        },
        Part::Voices => {
            let component = Part::Voices.component(prefix);
            voices::install::install(&component, cancel, &mut |p| {
                report(Step::Downloading {
                    done: p.done,
                    total: p.total,
                });
            })?;
        }
    }
    Ok(())
}

/// Takes `part` out again, with what it installed.
pub fn remove(
    prefix: &Prefix,
    part: Part,
    droiduin: &mut google::install::Cli,
) -> Result<(), String> {
    let component = part.component(prefix);
    match part {
        Part::Google => google::install::uninstall(prefix, &component, droiduin),
        _ => component.remove_all().map_err(|e| e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_named_and_found_by_their_key() {
        for part in Part::ALL {
            assert_eq!(Part::from_key(part.key()), Some(part));
        }
        assert_eq!(Part::from_key("webview"), None);
    }
}
