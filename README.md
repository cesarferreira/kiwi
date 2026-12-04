<div align="center">
  <h1>kiwi 🥝</h1>

  <p><strong>Run portable macOS key mappings</strong></p>

  <p>
    <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
    <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
    <img alt="Edition" src="https://img.shields.io/badge/edition-2024-blue">
    <a href="https://crates.io/crates/kiwi-keymapper"><img alt="crates.io" src="https://img.shields.io/crates/v/kiwi-keymapper.svg"></a>
  </p>

  <p>
    <img alt="kiwi configuration example" src="screenshot.png" width="800">
  </p>

  <p>
    <a href="#install">Install</a>
    &nbsp;·&nbsp;
    <a href="#quickstart">Quickstart</a>
    &nbsp;·&nbsp;
    <a href="#configuration">Configuration</a>
    &nbsp;·&nbsp;
    <a href="#commands">Commands</a>
  </p>

</div>

---

`kiwi` replaces the common Karabiner-Elements + launcher combination with one
small native daemon. It can turn Caps Lock into Hyper when held and Escape when
tapped, launch applications, open URLs, run shell commands, and emit other
keyboard shortcuts.

- One declarative TOML configuration
- Global shortcuts available in every application
- Caps Lock → Hyper/Escape dual-role key
- App, URL, command, key-sequence, window-cycling, and desktop-switching actions
- Optional Hyper + two-finger trackpad swipe bindings
- Double-tap a modifier, such as right Command, to trigger an action
- Hyper + `?` shows every Hyper binding in an on-screen cheatsheet
- Generic and side-specific modifiers
- Automatic config reloads, including symlinked dotfiles
- No Karabiner-Elements or Raycast dependency

<a id="install"></a>
## Install

```sh
# Homebrew
brew install cesarferreira/tap/kiwi

# Or cargo-binstall
cargo binstall kiwi-keymapper

# Required after either installation method
kiwi install
```

Homebrew, cargo-binstall, and GitHub releases ship an unsigned binary. `kiwi
install` signs the installed copy locally, creates the LaunchAgent, and starts
it. It prefers **your** Apple identity and falls back to an ad-hoc signature
when none is available. Run it again after every upgrade or reinstall, because
the new binary needs to be signed and the LaunchAgent needs to point at its new
path.

This local signature keeps macOS Accessibility permissions more stable; it is
not Apple notarization and does not make Kiwi a Developer ID-signed
distribution.

An ad-hoc signature is valid for running Kiwi, but it does not identify the
developer and Gatekeeper does not treat it as a trusted distribution
signature. If macOS blocks the downloaded binary before `kiwi install` can
sign it locally, remove the quarantine attribute and try again:

```sh
xattr -d com.apple.quarantine "$(command -v kiwi)"
kiwi install
```

Only remove quarantine after confirming that `command -v kiwi` points to the
Kiwi binary you intended to install.

A paid Apple Developer Program membership is not required. A free **Apple
Development** certificate is enough — add your Apple ID in Xcode
(**Settings → Accounts**) and create an Apple Development certificate if
`security` does not list one yet.

A stable signature matters because macOS Accessibility permission is tied to
the identity of the executable. `kiwi install` prefers a **Developer ID
Application** identity if you already have one, then an **Apple Development**
identity. Check that macOS can see one:

```sh
security find-identity -p codesigning -v
```

With the ad-hoc fallback, Kiwi can still run normally. However, its identity is
based on the binary's hash, which changes between releases, so macOS may
require you to remove and re-add the Accessibility entry after each upgrade or
reinstall.

<a id="quickstart"></a>
## Quickstart

Open Accessibility settings, add the installed `kiwi` binary, and enable it:

```sh
kiwi permissions
```

Then create a config and start the daemon:

```sh
kiwi init
kiwi restart
kiwi doctor
```

The default configuration is `~/.config/kiwi/config.toml`:

```toml
[hyper]
key = "caps_lock"
tap = "escape"
modifiers = ["command", "control", "option", "shift"]

[ui]
feedback = "errors"
cheatsheet = true

[bindings]
# Launch or focus an app.
"hyper+t" = { app = "Ghostty" }

# Summon it, or hide it when it is already frontmost.
"hyper+s" = { app = "Slack", behavior = "toggle" }

# Open a URL or an application deep link.
"hyper+b" = { url = "https://github.com" }

# Run a command through /bin/zsh -lc.
"hyper+r" = { command = "/Users/me/.local/bin/open-project" }

# Emit another keyboard shortcut.
"hyper+a" = { keys = "control+a" }

# Jump to desktop 2 (needs Mission Control shortcuts enabled).
"hyper+2" = { space = 2 }

# Run actions in order. This opens YouTube and focuses its search field.
"hyper+y" = { sequence = [
  { url = "https://www.youtube.com" },
  { wait_ms = 300 },
  { keys = "slash" },
] }

# Side-specific modifiers work outside the Hyper layer.
"left_option+h" = { keys = "left" }

# Double-tap right Command to open Raycast.
"double+right_command" = { app = "Raycast" }

# Keep a binding in the file without activating it.
"hyper+x" = { command = "say disabled", enabled = false }
```

Run `kiwi validate` after editing. Unknown fields, invalid names, duplicate
normalized chords, and bindings with more or fewer than one action are rejected.

### Sequences

Use `sequence` when a shortcut needs more than one action. Each step must be
exactly one of `app`, `url`, `command`, `keys`, `window`, or `wait_ms`; sequences cannot
be nested. `wait_ms` accepts `0` through `5000` and pauses before the following
step. Execution stops if a step fails.

For example, this opens YouTube and uses its `/` shortcut to focus search:

```toml
"hyper+y" = { sequence = [
  { url = "https://www.youtube.com" },
  { wait_ms = 300 },
  { keys = "slash" },
] }
```

<a id="configuration"></a>
## Configuration

### `[hyper]`

Optional. Defines a dual-role key.

| Field | Meaning | Default |
|---|---|---|
| `key` | Physical key used as Hyper | `"caps_lock"` |
| `tap` | Key emitted when Hyper is pressed and released alone | `"escape"` |
| `modifiers` | Modifiers held while Hyper is down | `["command", "control", "option", "shift"]` |

When `caps_lock` is the Hyper key, `kiwi` owns a macOS `hidutil` mapping from
Caps Lock to F18, so F18 is reserved and should not be bound separately.

### `[ui]`

Optional. Controls action notifications and the Hyper cheatsheet overlay.

| Field | Values | Default |
|---|---|---|
| `feedback` | `"off"`, `"errors"`, or `"all"` | `"errors"` |
| `style` | `"notification"` | `"notification"` |
| `cheatsheet` | `true` or `false` (show the cheatsheet when Hyper is held) | `true` |
| `cheatsheet_delay_ms` | `0` through `5000` | `1000` |

`errors` reports failed actions, `all` also reports successful ones, and `off`
disables feedback. Full command stderr stays in the Kiwi log. Notifications use
macOS `display notification`, so depending on the macOS version they may be
attributed to `osascript` and may need enabling in **System Settings →
Notifications**.

With `cheatsheet = true`, holding Hyper past `cheatsheet_delay_ms` shows a panel
listing every enabled Hyper binding. `kiwi validate` then rejects more than 64
enabled Hyper bindings so the overlay can show all of them; larger maps stay
valid with the cheatsheet off.

Press **Hyper + `?`** (the `/` key) to open the cheatsheet at once, without
waiting for the delay. It stays open while you hold Hyper and closes when you
release it. The `/` key press is not sent to the focused app. If you bind
`hyper+slash` yourself, your binding runs instead. Hyper + `?` also works with
`cheatsheet = false`, so you can turn off the hold popup and open the cheatsheet
only on demand. In that case it shows at most the first 64 Hyper bindings.

### `[bindings]`

Each entry maps a chord to an inline table with exactly one of `app`, `url`,
`command`, `keys`, `space`, `window`, or `sequence`. `enabled` is optional and defaults to `true`.

#### Trackpad gestures and `window`

Add these opt-in entries inside your existing `[bindings]` table:

```toml
"hyper+swipe_right" = { window = "next" }
"hyper+swipe_left" = { window = "previous" }
# Optional vertical gestures (requires snap on your command PATH):
"hyper+swipe_up" = { command = "snap full" }
"hyper+swipe_down" = { command = "snap almost" }
# Optional keyboard equivalents, sharing the same cycling session:
"hyper+tab" = { window = "next" }
"hyper+shift+tab" = { window = "previous" }
```

Hold Hyper before starting a two-finger swipe. `swipe_left`, `swipe_right`,
`swipe_up`, and `swipe_down` describe physical finger motion, independently of
macOS **Natural scrolling**. Each gesture can run any supported action. The
vertical examples fill the display's usable area or leave a desktop inset;
`snap almost` does not restore the previous window size. All gestures are opt-in,
and up/down are unassigned in the generated config so ordinary vertical scrolling
stays available while Hyper is held unless you configure those directions.

A swipe must travel at least 30 scroll points on its intended axis and dominate
motion on the other axis by more than 2:1. Each swipe fires once; momentum never
fires another action. Ordinary scrolling without Hyper, unbound directions,
diagonal motion, and phase-less mouse wheels do not trigger actions. A captured
gesture and its momentum are consumed, including its tail after releasing Hyper.
Using a gesture prevents the Hyper tap action.

`window = "next"` / `"previous"` cycles individual on-screen windows on the
focused window's display (the pointer's display if no window is focused),
including multiple windows from one app. A window belongs to the display
containing its center. Hidden/minimized windows, other Spaces, desktop elements,
and windows above or below the normal window layer are excluded. Windows are
activated and raised without changing their position or size.

The initial front-to-back order and display stay fixed while Hyper is held, so
raising windows cannot make repeated swipes bounce between two candidates.
Cycling wraps at either end, skips windows that close or become unavailable,
and includes newly opened windows on the next Hyper hold. Window actions bound
outside Hyper start a fresh cycle each time. Gesture chords must include `hyper`;
extra modifiers work as with keyboard bindings. Gestures can use any existing
action, but cannot be emitted by `keys` or used as the physical Hyper key/tap.

Run `kiwi validate`, then `kiwi restart` after upgrading the binary. These bindings
appear in `kiwi list` and the Hyper cheatsheet. `kiwi listen` observes recognized
gestures without executing actions; when using Caps Lock, the daemon must already
have installed its Caps Lock → F18 mapping, as for listening to keyboard chords.

Accessibility permission is required for the kiwi executable; native `window`
actions do not need the System Events Automation grant used by `app` behaviors.
No window screenshots or titles are read. Candidate identity uses macOS's private
`_AXUIElementGetWindow` bridge, resolved at runtime; if a future macOS removes it,
window cycling reports an error. Apps that do not expose accessible window handles
are skipped. Quartz exposes phased continuous scrolling rather than finger count,
so other pointing devices that emit the same phased events may also match. macOS
or third-party tools can reserve gestures before kiwi receives them.

To check on hardware: hold Hyper and swipe repeatedly in both directions with
three windows (including two from one app), then release/rehold Hyper; verify
wraparound, stable order, and unchanged window bounds. Repeat on a second display,
with Natural scrolling both on and off, after closing a candidate, and with a
minimized window or a window on another Space. Confirm ordinary scrolling and
momentum never switch windows.

#### Double-tap modifiers

Press and release one modifier key twice quickly to run an action:

```toml
"double+right_command" = { app = "Raycast" }
"double+right_shift" = { window = "next" }
```

A double-tap counts only when all of these are true:

- Each press lasts at most 250 ms.
- The second press starts within 300 ms of the first release.
- No other key, modifier, scroll, or Hyper is used in between.
- Both taps use the same physical key.

The action runs when the second tap is released. A third quick tap starts a new
double-tap. Kiwi never holds back or swallows the modifier events, so shortcuts
such as ⌘C and typing behave exactly as before. A generic modifier such as
`double+command` matches either side. A side-specific binding such as
`double+right_command` takes precedence for its own side. Tapping left and then
right Command does not count.

`double+` takes exactly one modifier and cannot be `hyper`. Double-taps can use
any action, but a `keys` action cannot emit one. They appear in `kiwi list` and
`kiwi listen`, but not in the Hyper cheatsheet. Kiwi does not watch mouse
clicks, so two quick ⌘-clicks with very short presses can also count as a
double-tap.

#### `app`

```toml
[bindings]
"hyper+t" = { app = "Ghostty" }
"hyper+return" = { app = "Ghostty", behavior = "toggle" }
"hyper+h" = { app = "Slack", behavior = "hide" }
"hyper+grave" = { app = "/Applications/Ghostty.app", behavior = "cycle" }
"hyper+n" = { app = "Safari", behavior = "new_window" }
"hyper+g" = { app = "com.mitchellh.ghostty" }
```

| Behavior | Meaning |
|---|---|
| `launch` | Launch or focus the app (default) |
| `toggle` | Launch when not running, activate when backgrounded, hide when frontmost |
| `hide` | Hide a running app without quitting it |
| `cycle` | Raise the next window of the running app, then activate it |
| `new_window` | Ask macOS for a new app instance/window |

App names, absolute `.app` paths, and bundle identifiers such as
`com.apple.Safari` are all supported. `toggle`, `hide`, and `cycle` never launch
the target while resolving it, and they need an Automation grant — see
[Troubleshooting](#troubleshooting).

#### `url`

Opens a URL with its registered macOS handler.

```toml
[bindings]
"hyper+g" = { url = "https://github.com" }
"hyper+c" = { url = "raycast://extensions/raycast/system/open-camera" }
"hyper+m" = { url = "mailto:hello@example.com" }
```

#### `command`

Runs a command asynchronously with `/bin/zsh -lc`. LaunchAgents receive a
minimal `PATH` (`/usr/bin:/bin:/usr/sbin:/sbin`), so use absolute paths or set
`PATH` inside the command. Commands run with your user privileges, so treat the
config as executable code.

```toml
[bindings]
"hyper+n" = { command = "/Users/me/.local/bin/new-note" }
"hyper+v" = { command = "pbpaste | /usr/bin/sed 's/^/→ /' | pbcopy" }
```

#### `keys`

Emits another key or chord. It may contain the regular modifiers below, but not
the virtual `hyper` modifier.

```toml
[bindings]
"hyper+a" = { keys = "control+a" }
"left_option+h" = { keys = "left" }
```

#### `space`

Switches macOS desktops (Spaces). `space = 1` … `space = 9` jumps to that
desktop; `"next"` and `"previous"` move one desktop right or left.

```toml
[bindings]
"hyper+1" = { space = 1 }
"hyper+2" = { space = 2 }
"hyper+right" = { space = "next" }
"hyper+left" = { space = "previous" }
```

macOS has no public API for changing Spaces, so kiwi presses Mission Control's
own shortcuts: `control+1`…`control+9` and `control+left`/`control+right`.
Before using it:

1. Create the desktops in Mission Control. Numbered shortcuts only exist for
   desktops that exist.
2. In System Settings → Keyboard → Keyboard Shortcuts → Mission Control, enable
   **Switch to Desktop N** (and **Move left/right a space**) and keep their
   default `control` shortcuts.
3. In System Settings → Desktop & Dock, turn off **Automatically rearrange
   Spaces based on most recent use** so desktop numbers stay stable.

If nothing happens, check that the shortcut works when you press it by hand.
Moving a window to another desktop is not supported.

## Chord syntax

A chord is zero or more modifiers followed by one key, separated by `+`:

```text
hyper+t
command+shift+p
left_option+h
f12
double+right_command
```

`double+<modifier>` is a [double-tap](#double-tap-modifiers) of one modifier
key, not a chord.

Names are case-insensitive, `-` is normalized to `_`, and modifier order does
not matter, so `Command+Shift+P` and `shift+command+p` are the same chord and
cannot both be configured. A generic modifier such as `option` matches either
physical key, and a side-specific binding such as `left_option+h` takes
precedence over a generic `option+h`.

### Supported modifiers

| Name | Aliases |
|---|---|
| `hyper` | — |
| `command` | `cmd` |
| `control` | `ctrl` |
| `option` | `alt` |
| `shift` | — |
| `fn` | `function` |
| `left_command` / `right_command` | `left_cmd` / `right_cmd` |
| `left_control` / `right_control` | `left_ctrl` / `right_ctrl` |
| `left_option` / `right_option` | `left_alt` / `right_alt` |
| `left_shift` / `right_shift` | — |

### Supported keys

| Group | Names |
|---|---|
| Letters | `a` through `z` |
| Numbers | `0` through `9` |
| Function keys | `f1` through `f20` |
| Common keys | `caps_lock`, `escape`, `enter`, `tab`, `space`, `delete`, `forward_delete` |
| Navigation | `left`, `right`, `up`, `down`, `home`, `end`, `page_up`, `page_down` |
| Punctuation | `minus`, `equal`, `left_bracket`, `right_bracket`, `backslash`, `semicolon`, `quote`, `comma`, `period`, `slash`, `grave` |

Aliases: `esc` → `escape`, `return` → `enter`, `backspace` → `delete`, and
`left_arrow` / `right_arrow` / `up_arrow` / `down_arrow` → `left` / `right` /
`up` / `down`.

Key names use ANSI keyboard positions, so letter shortcuts stay tied to their
physical key when a different macOS input layout is active.

<a id="commands"></a>
## Commands

| Command | Purpose |
|---|---|
| `kiwi init` | Create the default config if it does not exist (`--force` to replace) |
| `kiwi validate` | Parse and validate the selected config |
| `kiwi list` | Print enabled shortcuts as a table |
| `kiwi list --conflicts` | Report shortcuts that collide with common app defaults |
| `kiwi listen` | Show resolved shortcuts live without executing actions |
| `kiwi run` | Run the daemon in the foreground |
| `kiwi install` | Validate, sign, install, and start the LaunchAgent |
| `kiwi start` / `stop` / `restart` | Control the installed LaunchAgent |
| `kiwi uninstall` | Remove the LaunchAgent and owned HID mapping |
| `kiwi status` | Print a LaunchAgent status summary |
| `kiwi doctor` | Check config, signing, Accessibility, and LaunchAgent health and show repair steps |
| `kiwi permissions` | Open macOS Accessibility settings |
| `kiwi config-path` | Print the active config path |

Global options: `--config <PATH>` selects a non-default configuration, and
`--format text|json` selects the output format for `list`, `listen`, and
`status` (`listen` emits NDJSON).

`kiwi listen` is read-only and safe to run alongside the daemon:

```text
hyper+t  matched  app  Ghostty (toggle)
hyper+p  matched  command  /Users/me/.local/bin/open-project
hyper+z  unmatched
```

## Dotfiles and automatic reloads

Keep the canonical file in your dotfiles and symlink it into place:

```sh
mkdir -p ~/.config/kiwi
ln -s ~/dotfiles/kiwi/config.toml ~/.config/kiwi/config.toml
kiwi validate
```

A custom path works too, and the LaunchAgent remembers it:

```sh
kiwi --config ~/dotfiles/kiwi/config.toml install
```

The daemon watches the selected config — symlinks included — and reloads valid
edits automatically at an idle key boundary, so an edit cannot split a held
chord. Invalid edits are logged and the last valid configuration keeps running.
Only a `[hyper].key` change requires `kiwi restart`.

<a id="troubleshooting"></a>
## Troubleshooting

**Caps Lock acts like normal Caps Lock.** Run `kiwi restart && kiwi doctor`, then
check `hidutil property --get UserKeyMapping` for a Caps Lock → F18 mapping. If
`doctor` reports an Accessibility problem, remove any stale `kiwi` entry, add the
binary again, enable it, and restart.

**`doctor` warns that the binary is ad-hoc signed.** Kiwi can run this way, but
macOS may lose the Accessibility grant after reinstalling. Add an Apple
Development or Developer ID certificate if you want a stable signing identity.

**`doctor` reports a stopped LaunchAgent.** If the latest agent log entry
shows an Accessibility denial, `doctor` prints the executable path and the
steps to re-add it in System Settings. For other failures, follow the log
path it prints. The status labels are colored in interactive terminals.
Set `NO_COLOR=1` to disable the colors.

**A command works in Terminal but not from a binding.** The LaunchAgent has a
minimal `PATH`. Use an absolute path, or set `PATH` inside the command.

**A `hide`, `cycle`, or `toggle` binding does nothing.** These drive `System
Events` through `osascript`, which needs an Automation grant separate from
Accessibility. Enable `System Events` in **System Settings → Privacy & Security →
Automation** under the sending process. `kiwi doctor` cannot see that grant, so it
can report a healthy install while these stay blocked. Failures are logged:

```sh
tail -n 20 ~/Library/Logs/kiwi.log
```

**Two shortcuts are reported as duplicates.** Chord names are normalized, so
modifier order, aliases, case, and `-` versus `_` do not create distinct
shortcuts. Keep one form.

**Another HID mapping is already installed.** `kiwi` refuses to overwrite a
`UserKeyMapping` it does not own. Remove the software that created it, then run
`kiwi restart`.

<a id="performance"></a>
## Performance

`kiwi` stays asleep between keyboard events and keeps the event-tap callback
small. A release build measured on a 14-core Apple M4 Pro with macOS 26.6.2,
Rust 1.98.0, and ten configured bindings produced:

| Metric | Result |
|---|---:|
| Release binary | 1.01 MiB |
| Idle daemon | <0.1% sampled CPU, 3.3 MiB physical footprint |
| CLI startup and config validation | ~4.0 ms |
| Config parse and compile | ~5.5 µs |
| Ordinary key down/up cycle | ~20 ns |
| Mapped Hyper shortcut cycle | ~68 ns |
| Unmapped Hyper shortcut cycle | ~61 ns |

## License

[MIT](LICENSE)
