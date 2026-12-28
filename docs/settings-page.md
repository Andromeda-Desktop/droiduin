# Settings shown by another program

Added in Andromeda's copy. Andromeda's Settings has a page for Android apps, so nobody needs Droiduin Hub's own window for them. The page reads one JSON object and changes one choice at a time, with the commands below. The choices live where the Hub keeps them, so both may be used side by side, and a running app sees a change at once.

## 1. What is there?

```sh
droiduin settings
```

Changes nothing. Prints one JSON object. Ignore a key you don't know; `format` changes only when a key goes away or means something else.

| Key | What it holds |
|---|---|
| `format`, `version` | `1`, and Droiduin's version |
| `apps` | the installed apps with a window, by name |
| `every_app` | the choices for every app |
| `parts` | the extra parts: `key`, `added`, `download_bytes` (`null` when it isn't known) |

Each of `apps`:

| Key | What it holds | `set` takes |
|---|---|---|
| `package`, `name`, `version`, `app_id`, `running` | what it is; `app_id` is its windows' and its app menu entry's | |
| `app_bytes`, `data_bytes`, `cache_bytes` | the app, its own files, and what it keeps only to be faster | |
| `may_use` | what it may ask for: `key` (`camera`, `microphone`, `location`…), `value`, and the `choices` for it | the group's key, with one of its choices: `allow`, `stand-in`, `ask`, `no` |
| `window` | `auto` (as the app asks), `resizable` (any size), `ratio:<w>:<h>` or `size:<w>x<h>` | the same, or `default` |
| `keep_size` | it opens at the size it had | `yes`, `no` |
| `size` | how large text and buttons are, `1.0` like the desktop; `null` as the app has it | 0.5 to 3.0, or `default` |
| `internet` | absent when the app never asks for it | `yes`, `no` |
| `keep_running` | after its window closes | `yes`, `no` |
| `language`, `languages` | a language tag or `null` for the desktop's, and the app's own with their names | a tag, or `default` |
| `look` | `light`, `dark`, or `null` like the desktop | `light`, `dark`, `default` |
| `open_links` | links to its site open in it | `yes`, `no` |
| `finger_mouse` | the mouse works like a finger | `yes`, `no` |
| `keys`, `keys_bound` | keys for touch games are on, and how many are set | `yes`, `no`; `keys_edit` with any value opens the editor in the running app |
| `memory`, `memory_choices` | MB it may use | one of the choices |
| `trouble` | `null`, or how its last run went wrong: `why`, `started`, `time` (Unix seconds), `log` (a file) | |

`every_app`:

| Key | What it holds | `set` takes |
|---|---|---|
| `first_answer` | when an app wants something for the first time | `ask`, `stand-in`, `no` |
| `place`, `places` | the place a stand-in location gives | one of the places |
| `keep_size`, `keep_running`, `back_swipe` | for apps with no choice of their own; a swipe to the right goes back | `yes`, `no` |
| `folders` | which of the user's folders apps may see | `folder.<key>` with `yes`, `no` |
| `password_app`, `password_apps` | the app that fills in passwords | its `id`, or `default` for none |
| `blocked` | sites no app reaches | the whole list, with spaces between |
| `full_logs` | records everything for a while, to find a problem | `yes`, `no` |

## 2. Change something

```sh
droiduin settings set [--app <package>] <key> <value>
droiduin settings reset [--app <package>]
droiduin clear-cache <package>
droiduin clear-data <package>
droiduin uninstall [--keep-data] <package>
droiduin component add|drop web|google|phone-only|voices
```

Each exits with 0, or with 1 and the reason on stderr as `droiduin: <why>`. Nothing asks: `clear-data` and `uninstall` delete an app's files, so ask first. `component add` downloads for a while and prints a line per step.

`component update` looks for a newer web engine, at most once a day. The Hub does that when it opens, so a page that replaces the Hub's calls it.

`droiduin doctor --json` lists what may be wrong on this computer, and `doctor --fix` repairs what it can.
