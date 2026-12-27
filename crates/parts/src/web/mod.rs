// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! The web engine: finding the newest CEF build ([`index`]), downloading and checking it
//! ([`install`]), and doing both when it is due ([`update`]).

pub mod index;
pub mod install;

use std::path::Path;

use prefix::components::Component;

use self::{
    index::Build,
    install::{Progress, UpdateState},
};

/// What an [`update`] is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// Look for a newer build; install it if automatic updates are on and one is installed.
    Check,
    /// Install (or update to) the newest build.
    Install,
}

/// What an [`update`] has to tell while it runs.
pub enum News {
    Progress(Progress),
    /// The newer build the index has; `None` when there is none, or it is installed now.
    Found(Option<Build>),
}

/// Asks the index for the newest build this Droiduin can use, and does `job` with it. The
/// message is what came of it.
pub fn update(
    cef: &Component,
    helper: &Path,
    job: Job,
    tell: &dyn Fn(News),
) -> Result<String, String> {
    let mut state = UpdateState::load(cef);
    let url = index::url();
    let api = install::helper_api_version(helper)?;
    let build = install::newest(&url, api)?;
    state.checked = install::now();
    state.latest = Some(build.version.clone());
    let current = cef.current();
    let newer = install::is_newer(&build, current.as_deref());
    tell(News::Found(newer.then(|| build.clone())));
    let wanted = match job {
        Job::Install => true,
        Job::Check => {
            newer
                && state.auto
                && current.is_some()
                && state.failed.as_deref() != Some(&build.version)
        }
    };
    if !wanted || !newer {
        _ = state.save(cef);
        return Ok(match newer {
            true => format!("Version {} is available", build.version),
            false => "Up to date".to_owned(),
        });
    }
    eprintln!("components: installing CEF {}", build.version);
    let check = install::helper_check(helper);
    let installed = install::install(cef, &build, &url, &check, &|p| tell(News::Progress(p)));
    state.failed = installed.is_err().then(|| build.version.clone());
    _ = state.save(cef);
    installed?;
    tell(News::Found(None));
    Ok(format!("Installed {}", build.version))
}
