# Mister Download Manager for macOS

[简体中文](README.zh-CN.md) · [Download for Apple Silicon](https://github.com/wxyanwu/misterdownloadmanager/releases/latest) · [Changelog](CHANGELOG.md)

A macOS-focused fork of Mister Download Manager with a redesigned Mac interface, expanded Simplified Chinese localisation, and a separately signed update channel. It handles direct downloads, browser handoffs, BitTorrent, and scheduled queues.

![Mister Download Manager 0.5.4 on macOS, with a toolbar, category sidebar, and sample downloads in Simplified Chinese](docs/images/macos-fork/main.webp)

## What this fork changes

- **macOS layout.** A compact main toolbar, a category sidebar, and grouped controls in Settings. The Connection, Proxy, Torrent Settings, and Scheduler windows have been reorganised.
- **Simplified Chinese.** Revised translations for the main window, menus, settings, and download dialogs. Choose your language in **View → Language**.
- **Download fixes.** Version 0.5.4 includes six upstream fixes for macOS responsiveness, slow-disk downloads, MediaFire, and browser form downloads. See the [0.5.4 release notes](https://github.com/wxyanwu/misterdownloadmanager/releases/tag/0.5.4).

## Install and update

1. Get the `macos-arm64-experimental.dmg` from [this fork’s latest release](https://github.com/wxyanwu/misterdownloadmanager/releases/latest). The published build targets Apple Silicon.
2. Open the DMG and drag **Mister Download Manager** into **Applications**.
3. For an existing installation of this fork, choose **Help → Check for updates** and then **Update now**. The macOS updater checks this fork’s releases and verifies the download against its signed checksum manifest.

The 0.5.3 → 0.5.4 in-app upgrade was tested on an Apple Silicon Mac with existing download history and settings. The app bundle uses ad hoc signing. The updater verifies a separate OpenPGP signature.

## macOS screenshots

The screenshots show version 0.5.4 with a separate profile and sample downloads.

| Connection settings | Proxy settings |
| --- | --- |
| ![Connection settings grouped by concurrent connections, limits, DNS and site rules](docs/images/macos-fork/connection.webp) | ![Proxy settings grouped by proxy mode, diagnostics and network adapter](docs/images/macos-fork/proxy.webp) |
| **Torrent settings** | **Scheduler** |
| ![Torrent settings with tabs for seeding, network and trackers](docs/images/macos-fork/torrents.webp) | ![Scheduler with a queue sidebar and separate start and stop settings](docs/images/macos-fork/scheduler.webp) |

## Documentation and source

- [Simplified Chinese guide](README.zh-CN.md)
- [Upstream project overview](UPSTREAM.md)
- [Upstream user documentation](docs/README.md) · [Browser integration](docs/browser-integration.md) · [Queues and scheduling](docs/queues-and-scheduler.md)
- [macOS build script](tools/installer/build-macos.sh)

## Licence and credits

This fork builds on [Ahmed Nefzaoui’s Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager). Thanks to the upstream maintainers and contributors.

Copyright (c) 2026 Ahmed Nefzaoui. Mister Download Manager is free software under the
[GNU General Public License, version 3](LICENSE) or (at your option) any later version.

Built on [egui](https://github.com/emilk/egui) through
[storytold's forks](https://github.com/storytold/egui) and
[storytold/craft-libs](https://github.com/storytold/craft-libs) (MIT OR Apache-2.0),
[librqbit](https://github.com/ikatson/rqbit) (Apache-2.0),
[zip](https://github.com/zip-rs/zip2) (MIT), and [yt-dlp](https://github.com/yt-dlp/yt-dlp)
(Unlicense, run as a separate program; as are 7-Zip for 7z and RAR archives, and
[HatchZip](https://github.com/xevrion/hatchzip) (MIT OR Apache-2.0) when installed). Flags from
[flag-icons](https://github.com/lipis/flag-icons) (MIT); pictures drawn with
[rough.js](https://roughjs.com/) (MIT) in [Patrick Hand](https://fonts.google.com/specimen/Patrick+Hand)
(SIL OFL) and [Vega-Lite](https://vega.github.io/vega-lite/) (BSD-3). Bundled icons and artwork
keep their own licences, listed in [ATTRIBUTION.md](ATTRIBUTION.md).

<details>
<summary>Upstream contributors</summary>

<!-- contributors:start (python tools/contributors.py readme) -->
<p>
<a href="https://github.com/AzureKnigh7" title="AzureKnigh7"><img src="art/contributors/azureknigh7.png" width="48" height="48" alt="AzureKnigh7"></a>
<a href="https://github.com/specailm5" title="specailm5"><img src="art/contributors/specailm5.png" width="48" height="48" alt="specailm5"></a>
<a href="https://github.com/osunday" title="osunday"><img src="art/contributors/osunday.png" width="48" height="48" alt="osunday"></a>
<a href="https://github.com/SwiftyPop" title="SwiftyPop"><img src="art/contributors/swiftypop.png" width="48" height="48" alt="SwiftyPop"></a>
<a href="https://github.com/mfat" title="mfat"><img src="art/contributors/mfat.png" width="48" height="48" alt="mfat"></a>
<a href="https://github.com/praveenkumar2K06" title="praveenkumar2K06"><img src="art/contributors/praveenkumar2k06.png" width="48" height="48" alt="praveenkumar2K06"></a>
<a href="https://github.com/shreeramncity" title="shreeramncity"><img src="art/contributors/shreeramncity.png" width="48" height="48" alt="shreeramncity"></a>
<a href="https://github.com/AwesomeIronman" title="AwesomeIronman"><img src="art/contributors/awesomeironman.png" width="48" height="48" alt="AwesomeIronman"></a>
<a href="https://github.com/Maldo-0750" title="Maldo-0750"><img src="art/contributors/maldo-0750.png" width="48" height="48" alt="Maldo-0750"></a>
<a href="https://github.com/Twig6943" title="Twig6943"><img src="art/contributors/twig6943.png" width="48" height="48" alt="Twig6943"></a>
<a href="https://github.com/ADIxxDEV" title="ADIxxDEV"><img src="art/contributors/adixxdev.png" width="48" height="48" alt="ADIxxDEV"></a>
<a href="https://github.com/crse" title="crse"><img src="art/contributors/crse.png" width="48" height="48" alt="crse"></a>
<a href="https://github.com/dhrubo11" title="dhrubo11"><img src="art/contributors/dhrubo11.png" width="48" height="48" alt="dhrubo11"></a>
<a href="https://github.com/Drigva" title="Drigva"><img src="art/contributors/drigva.png" width="48" height="48" alt="Drigva"></a>
<a href="https://github.com/EnderDobra" title="EnderDobra"><img src="art/contributors/enderdobra.png" width="48" height="48" alt="EnderDobra"></a>
<a href="https://github.com/farjanatech" title="farjanatech"><img src="art/contributors/farjanatech.png" width="48" height="48" alt="farjanatech"></a>
<a href="https://github.com/gowzee" title="gowzee"><img src="art/contributors/gowzee.png" width="48" height="48" alt="gowzee"></a>
<a href="https://github.com/husnainahmedrana" title="husnainahmedrana"><img src="art/contributors/husnainahmedrana.png" width="48" height="48" alt="husnainahmedrana"></a>
<a href="https://github.com/justnxhom" title="justnxhom"><img src="art/contributors/justnxhom.png" width="48" height="48" alt="justnxhom"></a>
<a href="https://github.com/mayankmohan1992" title="mayankmohan1992"><img src="art/contributors/mayankmohan1992.png" width="48" height="48" alt="mayankmohan1992"></a>
<a href="https://github.com/Mpsp4321" title="Mpsp4321"><img src="art/contributors/mpsp4321.png" width="48" height="48" alt="Mpsp4321"></a>
<a href="https://github.com/sadatdaniel" title="sadatdaniel"><img src="art/contributors/sadatdaniel.png" width="48" height="48" alt="sadatdaniel"></a>
<a href="https://github.com/SHURmanizer" title="SHURmanizer"><img src="art/contributors/shurmanizer.png" width="48" height="48" alt="SHURmanizer"></a>
<a href="https://github.com/Uyaii" title="Uyaii"><img src="art/contributors/uyaii.png" width="48" height="48" alt="Uyaii"></a>
<a href="https://github.com/Volcanify" title="Volcanify"><img src="art/contributors/volcanify.png" width="48" height="48" alt="Volcanify"></a>
<a href="https://github.com/Zekidt" title="Zekidt"><img src="art/contributors/zekidt.png" width="48" height="48" alt="Zekidt"></a>
<a href="https://github.com/Stark-0505" title="Stark-0505"><img src="art/contributors/stark-0505.png" width="48" height="48" alt="Stark-0505"></a>
<a href="https://github.com/dr-strange15" title="dr-strange15"><img src="art/contributors/dr-strange15.png" width="48" height="48" alt="dr-strange15"></a>
</p>
<!-- contributors:end -->

</details>
