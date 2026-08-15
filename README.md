<p align="center"><img src="docs/icon.png" width="120" alt="VaroTypeThai"></p>

# VaroTypeThai

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6?logo=windows)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-000000?logo=rust)
![License: MIT](https://img.shields.io/badge/license-MIT-green)
![Offline](https://img.shields.io/badge/privacy-100%25%20offline-brightgreen)
![Open source](https://img.shields.io/badge/not%20a-keylogger-success)

Auto-detect and fix text typed in the **wrong keyboard layout** (Thai ↔ English)
on Windows. Forget to press the language-switch key before typing? VaroTypeThai spots
it and rewrites the word for you — no more `l;ylfu` when you meant `สวัสดี`.

- **Offline & private** — everything runs locally, nothing leaves your machine.
- **Open source (MIT)** — inspect it, improve it, add your own layouts.
- **Lightweight** — a small native tray utility written in Rust (~0.4 MB, no runtime).
- **Free forever** — an open-source utility by the **varoriya** project.

> Status: working MVP. See [plan.md](plan.md) for the full roadmap.

## Download & install

1. Grab `typethai.exe` from the [Releases](../../releases) page (or build it below).
2. Run it — a tray icon appears. That's it.
3. Right-click the tray icon to enable/disable or exit.
4. (Optional) Put a shortcut in `shell:startup` to launch it at login.

## How it works

1. A low-level keyboard hook watches what you type (per word, not per keystroke).
2. When you finish a word, the engine scores it: is it valid Thai / valid English?
3. If it looks like the wrong layout, TypeThai deletes the word, retypes the
   corrected text via Unicode input, and optionally switches the OS layout so the
   next word is correct too.

The core is a **reversible Kedmanee ↔ QWERTY map** plus a **Thai-validity + English
word-list scorer** — English typed on the Thai layer almost always produces
impossible Thai sequences, which is a strong, cheap signal.

## Build & run

Requires the Rust toolchain (`rustup`) with the MSVC build tools.

```powershell
cargo test    # verify the mapping + detection logic
cargo run     # start the tray utility (debug build shows a console)
cargo build --release
```

The release binary hides the console and lives in `target/release/typethai.exe`.

## Configuration

A config file is created on first run at `%APPDATA%\TypeThai\config.toml`:

```toml
enabled = true         # master on/off
min_word_len = 2       # ignore very short words
eager_correct = true   # fix mid-word after N chars (Thai rarely uses spaces)
eager_len = 5          # how many chars trigger eager correction
switch_layout = true   # also switch the OS layout after a fix
debug_log = false      # append decisions to %APPDATA%\TypeThai\log.txt
app_blacklist = ["cmd", "powershell", "windowsterminal"]
```

### Hotkey

- **Ctrl + Alt + Z** — undo the most recent correction (use it right away when
  TypeThai guesses wrong).

## Why it's safe (not a keylogger)

A tool that watches your typing deserves scrutiny. VaroTypeThai earns trust by being
**fully open source** so anyone can verify these claims in the code:

- **No network access** — it never opens a socket; nothing is uploaded, ever.
- **In-memory only** — keystrokes live in a small buffer and are discarded; the
  optional `debug_log` is off by default and stays on your disk.
- **Local processing** — detection uses a bundled word list and rules, no cloud.
- **You are in control** — disable per-app via `app_blacklist`, or toggle it off
  from the tray at any time.

## Safety notes

- Add apps (games, terminals, password fields) to `app_blacklist` to stay passive.
- Wrong guess? Press **Ctrl+Alt+Z** to undo, or toggle TypeThai off from the tray.

## Contributing

Contributions welcome — the mapping and word lists are data-driven and easy to
extend. See [plan.md](plan.md) for the roadmap and open an issue to discuss ideas.

## Support the project

VaroTypeThai is free and always will be. If it saves you time, you can support
development via [GitHub Sponsors](../../../sponsors) or by starring the repo —
it helps others discover it. Built and maintained as part of the **varoriya**
project.

## License

MIT — see [LICENSE](LICENSE). Free to use, modify, and redistribute.

### Third-party data

The English word list in [src/data/en_words.txt](src/data/en_words.txt) merges a
small hand-curated set with the ~10k most common English words from
[first20hours/google-10000-english](https://github.com/first20hours/google-10000-english).
Only the bare word list (facts, not the frequency data) is used.
