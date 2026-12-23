# Contributing

Thank you for helping with Rustium Downloader. Bug reports, ideas, translations and code are all welcome.

## Issues

- Something broken: open a [bug report](https://github.com/rustium-app/downloader/issues/new?template=bug.yml) with your Windows or Mac version and the steps that show it.
- Something you would like: open an [idea](https://github.com/rustium-app/downloader/issues/new?template=idea.yml).
- A security problem: please email instead, as [SECURITY.md](SECURITY.md) explains.

For a larger change, open an issue first, so we can agree on the approach before you spend time on it.

## Building

You need Rust 1.100.1:

```
rustup toolchain install 1.100.1 --component clippy
cargo +1.100.1 build -p rustium-downloader
cargo +1.100.1 run -p rustium-downloader
```

On a Mac, Xcode is needed too: the interface is drawn with Metal.

## Before you open a pull request

Both of these must pass, as they do in CI on Windows and macOS:

```
cargo +1.100.1 clippy --workspace --all-targets --locked -- -D warnings
cargo +1.100.1 test --workspace --locked
```

On a Mac, the multi-network tests need a second loopback address first:

```
sudo ifconfig lo0 alias 127.0.0.2 up
```

Keep each pull request to one change, and say in its description what it changes and how you checked it.

## Where things are

| Folder | What it holds |
|---|---|
| `crates/app` | The desktop app (GPUI): windows, dashboard, settings, translations in `locales/` |
| `crates/engine` | The download engine: several connections and networks per file, torrents, resume, updates |
| `crates/cast` | Playing downloads on a TV or phone: player pages and a DLNA media server |
| `crates/handoff` | How the app hears from the browser extension, Explorer, Finder and second launches |
| `crates/phonelink` | Sending links from a paired phone on the same Wi-Fi |
| `extension` | The browser extension for Chromium browsers and Firefox |
| `packaging` | Windows installer and Mac app bundle scripts |
| `vendor` | Patched copies of other projects' crates, each with a note on what changed |

## Translations

Every word the app shows is in `crates/app/locales/<code>/main.ftl`. English (`en`) is the source; each language has the same message ids. When you translate:

- keep every `{ $value }` exactly as it is,
- keep each line about as long as the English,
- use no em or en dashes.

The tests check each catalog against the English one.

## Licence

Rustium Downloader is under the [Apache License 2.0](LICENSE). By sending a pull request you agree that your contribution is under the same licence.

The names "Rustium" and "Rustium Downloader" and the logos are not covered by that licence: see [TRADEMARKS.md](TRADEMARKS.md).
