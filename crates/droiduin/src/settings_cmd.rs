//! `droiduin settings`: what another program's settings page needs, without the hub's window.
//! Andromeda's Settings shows the installed apps and every choice about them with it. Added in
//! Andromeda's copy; `docs/settings-page.md` is the contract.
//!
//! - `settings` prints one JSON object: the installed apps with each one's choices, the
//!   choices for every app, and the extra parts;
//! - `settings set [--app <package>] <key> <value>` changes one choice, or says why not;
//! - `settings reset [--app <package>]` goes back to how it was at first.
//!
//! The choices live where the hub keeps them (`settings::Permissions`, `settings::Store`), and
//! a running app sees a change at once, as it sees the hub's.

use std::{fs, path::Path};

use prefix::{Prefix, last_exit::LastExit, packages};
use serde_json::{Map, Value, json};
use settings::{
    AppPermissions, BackgroundActivity, Folder, Grant, Group, KeyLayout, Mapping, NewRequests,
    NightMode, PLACES, Permissions, Place, SizeMode, Store, dns, heap, languages,
};
use system::index::Index;

use crate::{Result, USAGE, desktop, manifest};

/// The version of the JSON object: it grows with new keys, and changes only when one is taken
/// away or means something else.
const FORMAT: u32 = 1;

const INTERNET: &str = "android.permission.INTERNET";

/// Changes to the two files a command makes, applied together.
struct Edit<'a> {
    prefix: &'a Prefix,
}

pub fn run(args: &[String]) -> Result<()> {
    let prefix = Prefix::from_env()?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let edit = Edit { prefix: &prefix };
    match args[..] {
        [] => {
            println!("{}", describe(&prefix)?);
            Ok(())
        }
        ["set", "--app", package, key, value] => {
            installed(&prefix, package)?;
            edit.app(package, key, value)
        }
        ["set", key, value] => edit.every(key, value),
        ["reset", "--app", package] => {
            installed(&prefix, package)?;
            edit.reset_app(package)
        }
        ["reset"] => edit.reset(),
        _ => Err(USAGE.into()),
    }
}

/// `droiduin clear-cache <package>`: deletes what the app keeps only to be faster (Android's
/// "Clear cache"), after ending the app.
pub fn clear_cache(args: &[String]) -> Result<()> {
    let [package] = args else {
        return Err(USAGE.into());
    };
    let prefix = Prefix::from_env()?;
    installed(&prefix, package)?;
    crate::stop::force_stop(&prefix, package)?;
    for name in CACHES {
        let dir = prefix.data_dir(package).join(name);
        // Never through a link the app left there.
        if fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            prefix::remove_dir_all(&dir)?;
        }
    }
    println!("Cleared cache of {package}");
    Ok(())
}

/// The folders of an app's data that Android may empty at any time.
const CACHES: [&str; 2] = ["cache", "code_cache"];

fn installed(prefix: &Prefix, package: &str) -> Result<()> {
    if !manifest::is_valid_package(package) {
        return Err(format!("invalid package name {package:?}").into());
    }
    if !packages::read(&prefix.packages_list())?
        .iter()
        .any(|p| p.name == package)
    {
        return Err(format!("{package}: not installed").into());
    }
    Ok(())
}

// What is.

fn describe(prefix: &Prefix) -> Result<Value> {
    let permissions = Permissions::load(&settings::permissions_path(&prefix.root))?;
    let store = Store::load(&settings::store_path(&prefix.root))?;
    let data_home = desktop::data_home()?;
    let listed = packages::read(&prefix.packages_list())?;
    let mut apps = Vec::new();
    let mut password_apps = Vec::new();
    for p in &listed {
        if prefix::preinstalled::is(&p.name, p.installer.as_deref()) {
            continue;
        }
        let index = Index::read(&prefix.app_dir(&p.name));
        for service in index.autofill_services() {
            password_apps.push(json!({
                "id": format!("{}/{}", p.name, service.name),
                "name": p.label,
            }));
        }
        let entry = data_home
            .join("applications")
            .join(prefix::mimeapps::desktop_id(&p.name));
        // Without a launcher activity it is an add-on of another app, or part of one of ours.
        if entry.is_file() {
            apps.push(app(prefix, &permissions, &index, p));
        }
    }
    apps.sort_by_cached_key(|a| a["name"].as_str().unwrap_or_default().to_lowercase());
    let mut every = every(&permissions, &store);
    every["password_apps"] = password_apps.into();
    Ok(json!({
        "format": FORMAT,
        "version": crate::VERSION,
        "apps": apps,
        "every_app": every,
        "parts": crate::component::parts(prefix),
    }))
}

fn app(prefix: &Prefix, all: &Permissions, index: &Index, p: &packages::Package) -> Value {
    let own = all.apps.get(&p.name).cloned().unwrap_or_default();
    let data = prefix.data_dir(&p.name);
    let cache: u64 = CACHES
        .iter()
        .map(|c| prefix::disk_usage(&data.join(c)))
        .sum();
    let declared = if own.declared.is_empty() {
        Group::declared_by(index.uses.iter().map(String::as_str))
    } else {
        own.declared.clone()
    };
    let target = index.target_sdk;
    let may: Vec<Value> = declared
        .iter()
        .map(|&g| {
            let answer = all
                .grant(&p.name, g)
                .or_else(|| g.unasked_grant(all.new_requests_for(&p.name, g), target));
            json!({
                "key": g.key(),
                "value": answer_key(g, answer),
                "choices": choices(g),
            })
        })
        .collect();
    let ram = heap::ram_mb();
    let tags = own
        .locale_config
        .clone()
        .unwrap_or_else(|| languages::supported(&prefix.app_dir(&p.name)));
    let current = own.locales.first().map(String::as_str);
    let mut out = json!({
        "package": p.name,
        "name": p.label,
        "version": p.version_name,
        "app_id": desktop::app_id(&p.name),
        "running": prefix.running(&p.name) && !prefix.ending(&p.name),
        "app_bytes": prefix::disk_usage(&prefix.app_dir(&p.name)),
        "data_bytes": prefix::disk_usage(&data).saturating_sub(cache),
        "cache_bytes": cache,
        "may_use": may,
        "window": own.window.unwrap_or(all.window_defaults.mode).key(),
        "keep_size": all.window_defaults_for(&p.name).remember,
        "size": own.density_factor,
        "keep_running": !all.background_restricted(&p.name, p.installer.as_deref()),
        "language": current,
        "languages": languages::choices(&tags, current)
            .iter()
            .map(|t| json!({"tag": t, "name": languages::name(t)}))
            .collect::<Vec<_>>(),
        "look": own.night_mode.map(NightMode::key),
        "open_links": all.link_handling(&p.name).0,
        "finger_mouse": own.touch_input,
        "keys": own.key_mapping,
        "keys_bound": own.key_layout.as_ref().map_or(0, KeyLayout::count),
        "memory": all.max_heap(&p.name),
        "memory_choices": heap::choices(ram).collect::<Vec<_>>(),
        "trouble": trouble(prefix, &p.name),
    });
    if index.uses.iter().any(|u| u == INTERNET) {
        out["internet"] = all.network_allowed(&p.name).into();
    }
    out
}

/// How the app's last run ended, when that was in a crash: why, when, and the lines of its
/// record that tell about it, if one was kept.
fn trouble(prefix: &Prefix, package: &str) -> Value {
    let path = prefix.last_exit(package);
    let Ok(Some(exit)) = LastExit::read(&path) else {
        return Value::Null;
    };
    if !exit.crashed() {
        return Value::Null;
    }
    let when = fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let log = exit
        .logged
        .then(|| prefix.log_file(package))
        .filter(|f| f.is_file());
    json!({
        "why": exit.summary(),
        "started": prefix::last_exit::not_started(&exit.summary()).is_none(),
        "time": when,
        "log": log,
    })
}

/// The answers a page offers for a group, in the order it shows them.
fn choices(group: Group) -> Vec<&'static str> {
    let answers = group.choices();
    let mut out = Vec::new();
    if answers.contains(&Grant::Allow) {
        out.push("allow");
    }
    if answers.contains(&Grant::Private) && group != Group::Notifications {
        out.push("stand-in");
    }
    out.extend(["ask", "no"]);
    out
}

/// An answer by its name here; `None` is asking.
fn answer_key(group: Group, answer: Option<Grant>) -> &'static str {
    match answer {
        Some(Grant::Allow) => "allow",
        Some(Grant::Private) if group == Group::Notifications => "allow",
        Some(Grant::Private) => "stand-in",
        Some(Grant::Deny | Grant::DenyFixed) => "no",
        None => "ask",
    }
}

fn every(p: &Permissions, store: &Store) -> Value {
    let folders: Map<String, Value> = Folder::ALL
        .iter()
        .map(|f| {
            let shared = p.folder(*f) != Mapping::Unmapped;
            (f.key().to_owned(), shared.into())
        })
        .collect();
    let mut back = p.window_defaults.back;
    let swipe = back
        .fields()
        .iter()
        .any(|(k, on)| *k == "back_swipe" && **on);
    json!({
        "first_answer": match p.new_requests {
            NewRequests::Ask => "ask",
            NewRequests::AllowPrivately => "stand-in",
            NewRequests::Deny => "no",
        },
        "place": p.stand_in.name,
        "places": PLACES.map(|(name, ..)| name),
        "keep_size": p.window_defaults.remember,
        "keep_running": !p.default_background_restricted,
        "folders": folders,
        "back_swipe": swipe,
        "password_app": store.autofill_service().map(|(p, c)| format!("{p}/{c}")),
        "blocked": p.dns.blocked.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "full_logs": settings::full_logs_on(store.full_logs_until(), now()),
    })
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// What changes.

/// Why a value was not taken.
fn refuse<T>(key: &str, value: &str) -> Result<T> {
    Err(format!("{key}: {value:?} is not one of its values").into())
}

fn yes_no(key: &str, value: &str) -> Result<bool> {
    match value {
        "yes" => Ok(true),
        "no" => Ok(false),
        _ => refuse(key, value),
    }
}

/// `default` as no own choice, else what `parse` makes of `value`.
fn own<T>(key: &str, value: &str, parse: impl Fn(&str) -> Option<T>) -> Result<Option<T>> {
    match value {
        "default" => Ok(None),
        _ => match parse(value) {
            Some(v) => Ok(Some(v)),
            None => refuse(key, value),
        },
    }
}

impl Edit<'_> {
    fn permissions(&self, change: impl FnOnce(&mut Permissions)) -> Result<()> {
        settings::update_permissions(&settings::permissions_path(&self.prefix.root), change)?;
        Ok(())
    }

    fn store(&self, change: impl FnOnce(&mut Store)) -> Result<()> {
        let path = settings::store_path(&self.prefix.root);
        let mut store = Store::load(&path)?;
        change(&mut store);
        store.save(&path)?;
        Ok(())
    }

    fn app(&self, package: &str, key: &str, value: &str) -> Result<()> {
        if let Some(group) = Group::from_key(key) {
            return self.answer(package, group, value);
        }
        let mut change: Box<dyn FnMut(&mut AppPermissions)> = match key {
            "window" => {
                let mode = own(key, value, SizeMode::from_key)?;
                Box::new(move |a| a.window = mode)
            }
            "keep_size" => {
                let on = yes_no(key, value)?;
                Box::new(move |a| a.window_remember = Some(on))
            }
            "size" => {
                let factor = own(key, value, |v| {
                    settings::window::density_factor(v).filter(|f| (0.5..=3.0).contains(f))
                })?;
                Box::new(move |a| a.density_factor = factor)
            }
            "internet" => {
                let on = yes_no(key, value)?;
                Box::new(move |a| a.network_off = !on)
            }
            "keep_running" => {
                let choice = match yes_no(key, value)? {
                    true => BackgroundActivity::Allow,
                    false => BackgroundActivity::Restrict,
                };
                Box::new(move |a| a.background = Some(choice))
            }
            "language" => {
                let tags = own(key, value, settings::parse_locale_tags)?.unwrap_or_default();
                Box::new(move |a| a.locales.clone_from(&tags))
            }
            "look" => {
                let mode = own(key, value, NightMode::from_key)?;
                Box::new(move |a| a.night_mode = mode)
            }
            "finger_mouse" => {
                let on = yes_no(key, value)?;
                Box::new(move |a| a.touch_input = on)
            }
            "keys" => {
                let on = yes_no(key, value)?;
                Box::new(move |a| a.key_mapping = on)
            }
            "keys_edit" => {
                let at = now() * 1000;
                Box::new(move |a| a.key_edit = at)
            }
            "open_links" => {
                let on = yes_no(key, value)?;
                Box::new(move |a| a.links_off = !on)
            }
            "memory" => {
                let mb: u32 = value.parse().or_else(|_| refuse(key, value))?;
                if !heap::choices(heap::ram_mb()).any(|c| c == mb) {
                    return refuse(key, value);
                }
                return self.permissions(|p| p.set_max_heap(package, mb));
            }
            _ => return Err(format!("{key:?} is no choice an app has").into()),
        };
        self.permissions(|p| change(p.apps.entry(package.to_owned()).or_default()))
    }

    /// Answers `group` for `package` as the user would in the app's own question.
    fn answer(&self, package: &str, group: Group, value: &str) -> Result<()> {
        if !choices(group).contains(&value) {
            return refuse(group.key(), value);
        }
        self.permissions(|p| {
            let grant = match value {
                "allow" => Grant::Allow,
                "stand-in" => Grant::Private,
                "no" => Grant::DenyFixed,
                _ => return p.ask_again(package, group),
            };
            p.set_grant(package, group, Some(grant));
            let app = p.apps.entry(package.to_owned()).or_default();
            app.ask.retain(|g| *g != group);
        })
    }

    fn every(&self, key: &str, value: &str) -> Result<()> {
        if let Some(folder) = key.strip_prefix("folder.").and_then(Folder::from_key) {
            let mapping = match yes_no(key, value)? {
                true => Mapping::Default,
                false => Mapping::Unmapped,
            };
            return self.permissions(|p| p.set_folder(folder, mapping));
        }
        match key {
            "first_answer" => {
                let answer = match value {
                    "ask" => NewRequests::Ask,
                    "stand-in" => NewRequests::AllowPrivately,
                    "no" => NewRequests::Deny,
                    _ => return refuse(key, value),
                };
                self.permissions(|p| p.new_requests = answer)
            }
            "place" => {
                let Some(&(name, latitude, longitude)) =
                    PLACES.iter().find(|(name, ..)| *name == value)
                else {
                    return refuse(key, value);
                };
                self.permissions(|p| {
                    p.stand_in = Place {
                        name: name.to_owned(),
                        latitude,
                        longitude,
                    }
                })
            }
            "keep_size" => {
                let on = yes_no(key, value)?;
                self.permissions(|p| p.window_defaults.remember = on)
            }
            "keep_running" => {
                let on = yes_no(key, value)?;
                self.permissions(|p| p.default_background_restricted = !on)
            }
            "back_swipe" => {
                let on = yes_no(key, value)?;
                self.permissions(|p| p.window_defaults.back.swipe = on)
            }
            "blocked" => {
                let mut rules = Vec::new();
                for name in value.split_whitespace() {
                    match dns::DomainRule::parse(name) {
                        Some(rule) if !rules.contains(&rule) => rules.push(rule),
                        Some(_) => {}
                        None => return Err(format!("{name:?} is no address of a site").into()),
                    }
                }
                self.permissions(|p| p.dns.blocked = rules)
            }
            "password_app" => {
                let chosen = own(key, value, |v| {
                    v.split_once('/').map(|(p, c)| (p.to_owned(), c.to_owned()))
                })?;
                if let Some((package, class)) = &chosen {
                    installed(self.prefix, package)?;
                    if !Index::read(&self.prefix.app_dir(package))
                        .autofill_services()
                        .any(|s| s.name == *class)
                    {
                        return Err(format!("{package} fills in no passwords").into());
                    }
                }
                self.store(|s| {
                    s.set_autofill_service(chosen.as_ref().map(|(p, c)| (&p[..], &c[..])));
                })
            }
            "full_logs" => {
                let until = yes_no(key, value)?.then(|| now() + settings::FULL_LOGS_FOR);
                self.store(|s| s.set_full_logs_until(until))
            }
            _ => Err(format!("{key:?} is no choice for every app").into()),
        }
    }

    /// The app's own choices go, its answers to what it may use among them; what belongs to its
    /// data (files it was given, languages it told of) and what the runner keeps stay.
    fn reset_app(&self, package: &str) -> Result<()> {
        self.permissions(|p| {
            if let Some(app) = p.apps.get_mut(package) {
                let before = std::mem::take(app);
                *app = AppPermissions {
                    declared: before.declared,
                    documents: before.documents,
                    locale_config: before.locale_config,
                    key_layout: before.key_layout,
                    moving: before.moving,
                    ..AppPermissions::default()
                };
            }
        })?;
        forget_size(self.prefix, package)
    }

    /// The choices for every app; what each app has of its own stays.
    fn reset(&self) -> Result<()> {
        self.permissions(|p| {
            let new = Permissions::default();
            p.new_requests = new.new_requests;
            p.stand_in = new.stand_in;
            p.window_defaults = new.window_defaults;
            p.default_background_restricted = new.default_background_restricted;
            p.folders = new.folders;
            p.dns.blocked = new.dns.blocked;
        })?;
        self.store(|s| {
            s.set_autofill_service(None);
            s.set_full_logs_until(None);
        })
    }
}

fn forget_size(prefix: &Prefix, package: &str) -> Result<()> {
    remove_file(&prefix.window_size(package))
}

fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A prefix of its own, removed at the end.
    struct Home(std::path::PathBuf);

    impl Home {
        fn new(name: &str) -> (Home, Prefix) {
            let dir = std::env::temp_dir().join(format!("droiduin-{name}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            let prefix = Prefix { root: dir.clone() };
            (Home(dir), prefix)
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn permissions(prefix: &Prefix) -> Permissions {
        Permissions::load(&settings::permissions_path(&prefix.root)).unwrap()
    }

    #[test]
    fn every_answer_offered_is_taken_and_read_back() {
        let (_home, prefix) = Home::new("answers");
        let edit = Edit { prefix: &prefix };
        for group in Group::ALL {
            for value in choices(group) {
                edit.app("org.x", group.key(), value).unwrap();
                let all = permissions(&prefix);
                let answer = all.grant("org.x", group);
                let said = answer_key(group, answer);
                assert_eq!(said, value, "{group:?}");
            }
            assert!(edit.app("org.x", group.key(), "maybe").is_err());
        }
    }

    #[test]
    fn an_apps_choice_is_its_own_and_goes_with_a_reset() {
        let (_home, prefix) = Home::new("own");
        let edit = Edit { prefix: &prefix };
        edit.app("org.x", "keep_size", "no").unwrap();
        edit.app("org.x", "window", "ratio:9:16").unwrap();
        edit.app("org.x", "size", "1.25").unwrap();
        let all = permissions(&prefix);
        assert!(!all.window_defaults_for("org.x").remember);
        assert!(all.window_defaults_for("org.y").remember);
        assert!(edit.app("org.x", "size", "40").is_err());
        assert!(edit.app("org.x", "window", "round").is_err());
        assert!(edit.app("org.x", "colour", "red").is_err());
        edit.reset_app("org.x").unwrap();
        assert!(permissions(&prefix).window_defaults_for("org.x").remember);
    }

    #[test]
    fn the_choices_for_every_app_are_read_back_and_reset() {
        let (_home, prefix) = Home::new("every");
        let edit = Edit { prefix: &prefix };
        for (key, value) in [
            ("first_answer", "stand-in"),
            ("place", "Kathmandu"),
            ("keep_running", "no"),
            ("folder.music", "no"),
            ("blocked", "ads.example.com ads.example.com *.tracker.test"),
        ] {
            edit.every(key, value).unwrap();
        }
        let read = || every(&permissions(&prefix), &Store::default());
        let now = read();
        assert_eq!(now["first_answer"], "stand-in");
        assert_eq!(now["place"], "Kathmandu");
        assert_eq!(now["keep_running"], false);
        assert_eq!(now["folders"]["music"], false);
        assert_eq!(now["folders"]["pictures"], true);
        assert_eq!(now["blocked"], json!(["ads.example.com", "*.tracker.test"]));
        assert!(edit.every("place", "Nowhere").is_err());
        assert!(edit.every("blocked", "not a site!").is_err());
        edit.reset().unwrap();
        assert_eq!(read(), every(&Permissions::default(), &Store::default()));
    }
}
