<!-- Kit notes, invisible on GitHub. Keep the TV lines only after the TV test on a real TV.
     Keep the two "not signed yet" lines only while the files are unsigned. Add the winget line once winget has accepted it. -->
<p align="center">
  <img src=".github/assets/hero.png" alt="Rustium Downloader: a film playing on a TV, the dashboard on a laptop" width="800">
</p>

Rustium Downloader keeps web downloads and torrents in one list, and plays what you downloaded on your TV.

- Each file comes in over several connections at once. Pause it today and it carries on tomorrow from where it stopped.
- Magnet links and torrent files sit in the same list, and it leaves the swarm when a download is done.
- Press **TV**, tick a video, a song or up to 20 photos, and press **Stream**. Scan the code with your phone, or open the address in your TV's browser. Both need the same Wi-Fi as your computer.
- No accounts, no ads, no telemetry.

<p align="center">
  <img src=".github/assets/app.png" alt="The Rustium Downloader dashboard: speed, connections and time left" width="800">
</p>

## Download

For Windows 11 (64-bit) and Mac: [the latest release](https://github.com/rustium-app/downloader/releases/latest).

- Windows may say "Windows protected your PC", because this release is not signed yet: choose More info, then Run anyway.
- On a Mac, open it once from System Settings > Privacy & Security > Open Anyway, because it is not signed through Apple yet.

<!-- After winget accepts it:  `winget install Rustium.Downloader` -->

## Build it yourself

With Rust 1.100.1 (`rustup toolchain install 1.100.1`):

```
cargo +1.100.1 build --release -p rustium-downloader
```

On a Mac, Xcode is needed too: the interface is drawn with Metal.

## How it is made

Written in Rust with GPUI, the interface toolkit of the Zed editor. It draws its own interface on the graphics card and carries no browser engine. AI coding tools help write the code.

## Licence

Apache License 2.0 (see [LICENSE](LICENSE) and [NOTICE](NOTICE)). The Rustium name and logos are not part of that licence: see [TRADEMARKS.md](TRADEMARKS.md).

Rust is a trademark of the Rust Foundation. Rustium is an independent project and is not affiliated with or endorsed by the Rust Foundation.
