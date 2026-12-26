# Installing from another program's window

Added in Andromeda's copy. Andromeda has one window for installing files (`.deb`, AppImage, and later `.apk`), so app files need no window of their own: that window asks Droiduin what a file is, shows it, and has Droiduin install it. Droiduin Hub's prompt does the same with the same two commands.

## 1. What is this file?

```sh
droiduin inspect [--icon <file>] <app.apk> [<split.apk>...] | <bundle>
```

Installs nothing and changes nothing. It exits with 0 and prints one `key value` line each, in UTF-8; ignore a key you don't know.

| Key | Meaning |
|---|---|
| `package`, `version-name`, `version-code` | what it is |
| `label` | the app's name, to show |
| `launchable` | `yes`; `no` is an add-on with nothing to open |
| `permission` | one line for each permission the app asks for |
| `installed-version-name`, `installed-version-code` | only when it is installed already: this is an update (or, with a lower code, an older version) |
| `refused` | why it can't be installed: show this and offer no Install button |
| `signature unsigned` | nothing proves who made it |
| `signature broken <file>: <why>` | the file was changed after it was signed: installs only with `--as-unsigned` |
| `signers-differ yes` | the installed one is by someone else: installs only with `--replace-signers` |
| `protection` | anti-tamper libraries the app ships, which often stop it here |
| `native-code` | `none`, `x86_64`, or a kind of ARM code that needs translation |
| `icon` | the file named with `--icon`, when the app has a plain picture for an icon. Without this line, show a general app icon; the real one is drawn at install |

A file that can't be read exits with 1 and says why on stderr, as `droiduin: <why>`.

## 2. Install it

```sh
droiduin install [--as-unsigned] [--replace-signers] <app.apk> [<split.apk>...] | <bundle>
```

Asks nothing, needs no password (apps go to the user's own `~/.droiduin`), and takes a few seconds, up to a minute for a large app. It exits with 0, its last line being `Installed <package> <version> (<name>), icon: ...`, or with 1 and the reason on stderr. Installing over an installed app updates it and keeps its data. There is no progress to read: show that it is working.

Only pass `--as-unsigned` or `--replace-signers` after the person chose to go on in spite of the warning.

## 3. Open it, or take it off

- The app is in the app menu as `droiduin-<package>.desktop`; `droiduin run <package>` opens it.
- `droiduin uninstall [--keep-data] <package>` removes it; `droiduin list` shows what is installed.

## Who opens a double-clicked `.apk`

`droiduin-hub.desktop` claims the `.apk`, `.apkm`, `.apks` and `.xapk` types. A desktop with a window of its own names that window for these types in its `mimeapps.list` (`application/vnd.android.package-archive`, `application/x-apkm`, `application/x-apks`, `application/x-xapk`), and the Hub's prompt no longer comes up.
