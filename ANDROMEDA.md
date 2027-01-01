# Andromeda's changes to Droiduin

This repository is a changed copy of [Droiduin](https://github.com/allenguarnes/droiduin) by [Allen Guarnes](https://github.com/allenguarnes), made for the [Andromeda desktop](https://github.com/Andromeda-Desktop/desktop). It is not the official Droiduin.

- **Based on:** Droiduin v0.4.3 (`cf5ad423`). The branch `upstream` holds the original as it is, with its whole history; `git diff upstream main` shows every change.
- **License:** the Apache License 2.0, as the original. `LICENSE`, `NOTICE`, the copyright and origin lines in the files and the credits are kept. Files we changed say so in their first lines.
- **Names:** the command, the package and the folders are still called `droiduin`, so apps and settings keep working with either. What people see (the app menu entry, the window's title, the icon) is our own.

## What we changed

| Change | Why | Where |
|---|---|---|
| Apps start on Linux 6.18 whatever processor they run on | A new kernel numbers a mount namespace by the processor that made it, so starts failed at random with "mount /tmp/view: Invalid argument" | `crates/droiduin/src/sandbox/mounts.rs` |
| Apps start where the computer has IPv6 off | The network sandbox asked for an IPv6 socket and gave up without one | `crates/droiduin/src/sandbox/net/mod.rs` |
| Android's own, whole ICU for `android.icu` | About a thousand functions for languages, dates and sorting were missing and stopped Auxio, StreetComplete and parts of Joplin | `framework/icu/`, `framework/build.sh`; the hand-written `framework/src/android/icu` is gone |
| Settings a new phone already holds have their values | Next Player closed on reading the screen brightness | `framework/src/android/provider/Settings.java` |
| The file window opens among the user's files | It opened in a hidden folder of the app; now in Documents, Pictures, Music, Videos or Downloads, by what the app asks for | `crates/droiduin/src/file_chooser.rs`, `sandbox/mod.rs` |
| A window keeps its size when its title bar appears | It lost the bar's height at every launch on Sway | `crates/droiduin/src/display/sizing.rs`, `mod.rs` |
| The window states its size without Droiduin's title bar too | A dialog's shadow made the desktop's frame wider than the app | `crates/droiduin/src/display/mod.rs` |
| How another window installs an app file, written down | Andromeda has one install window for every kind of file | [docs/install-window.md](docs/install-window.md) |
| Another program's settings page can show and change every choice | Andromeda's Settings has the page for Android apps | `crates/droiduin/src/settings_cmd.rs`, [docs/settings-page.md](docs/settings-page.md) |
| The extra parts are added without the Hub's window | The same page adds them; the Hub uses the same code | `crates/parts` (moved out of `crates/hub`), `crates/droiduin/src/component.rs` |
| The size menu says which sizes lock the window | Phone, Tablet and the others looked like a one-time resize | `crates/droiduin/src/display/caption/menu/size.rs` |
| Apps install where the home folder is reached through a link | Every install failed there, as on Fedora's image-based systems | `crates/droiduin/src/pinned_shortcuts.rs`, `mpris.rs` |
| An app can keep its own window size choice, and be asked again | The page has both for one app | `crates/settings/src/permissions.rs` |
| A video or song opened from the phone's media list is the file itself | Apps got its small picture instead, so Next Player ended every video at once and Auxio found no songs | `framework/src/droiduin/app/MediaProvider.java` |
| Speech that replaces older speech is reported in order | An app could hear that the new one started before the old ones stopped | `crates/speech/src/queue.rs` |
| `aapt2` comes from Google's Maven repository (Apache-2.0) | No Android SDK license to accept for a build | `packaging/deps.sh` |
| Our own icon and names on the app menu entry, window and packages | Droiduin's name and logo stay the original's | `assets/`, `crates/hub`, `packaging/` |

## Added to what it ships

- **ICU 75** (Unicode License v3), as Android ships it. Its license is in `NOTICE`, in the packages' `THIRD-PARTY-NOTICES`, and beside its data.

## Taking a new version of the original

```sh
git fetch https://github.com/allenguarnes/droiduin --tags
git push origin v0.5.0^{commit}:upstream   # the original, unchanged
git switch -c update main && git merge v0.5.0
```

Don't push the original's `v*` tags here: they start its release build.
