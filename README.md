<div align="center">

<img src="assets/icon-512.png" width="128" height="128" alt="Naqsha app icon: an eight-pointed star drawn as a connector between nodes">

# Naqsha

**Diagramming and architecture for macOS, Windows, Linux, the browser and your Office documents: flowcharts, cloud and solution architecture, CI/CD pipelines, Node-RED flows, moving and isometric diagrams, step-by-step stories and video, Visio and draw.io files. In 17 languages, Arabic and right-to-left included.**

*naqsha* (نقشه): a plan, a map, a blueprint.

[Download](../../releases/latest) · [Open in browser](https://nixpx.com/naqsha/app) · [Build from source](#build-from-source) · [Features](#features) · [What's new](#new-in-012) · [Languages](#languages) · [File formats](#open-and-save-any-format) · [Roadmap](#roadmap)

![macOS 11+](https://img.shields.io/badge/macOS-11%2B-0F0F1A?logo=apple&logoColor=white)
![Windows 10+](https://img.shields.io/badge/Windows-10%2B-0F0F1A?logo=windows&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-.deb%20·%20.rpm-0F0F1A?logo=linux&logoColor=white)
![MIT License](https://img.shields.io/badge/license-MIT-6C4DFF)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-19C3DD?logo=rust&logoColor=white)
![17 languages](https://img.shields.io/badge/languages-17%20·%20RTL-19C3DD)
![Opens .vsdx and .drawio](https://img.shields.io/badge/opens-.vsdx%20·%20.drawio%20·%20.svg-6C4DFF)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
  <img src="docs/images/hero-light.png" alt="Naqsha showing a multi-page solution architecture pack: an overview page whose sections are live previews of the context, container, deployment, key-flow and decision pages" width="100%">
</picture>

</div>

---

## Why Naqsha

- **A real desktop app.** It's GPU-rendered and starts instantly, on macOS, Windows and Linux. On the Mac it has a native menu bar and opens files from Finder. It works offline. Your diagrams are plain files on your disk, not rows in someone else's cloud.
- **It speaks Visio and draw.io.** Open a `.vsdx` from a colleague, edit it, and send back a `.vsdx`. The same goes for `.drawio`, with pages, layers, containers, shape data and connector routes kept.
- **Built for architects and DevOps engineers.** It comes with C4, cloud and enterprise-integration stencils, and with templates for solution architecture packs, GitOps and environment promotion. It also imports GitHub Actions, GitLab CI, Azure Pipelines, Bitbucket Pipelines and Jenkins definitions straight into diagrams.
- **In your language.** The whole app speaks 17 languages, and Arabic, Persian and Urdu get a mirrored, right-to-left layout. Diagrams mix Arabic, Hindi, Thai, Chinese, Japanese and Latin text, on screen and in exports.
- **Large systems stay readable.** Any shape can open its own page (a sub-diagram) and shows a live preview of it, so an overview stays clean while the detail is one click away.
- **Diagrams that explain themselves.** Messages and files travel along the lines, a story builds the picture up step by step, and the whole thing exports as a video. Show it flat, isometric, or as a glowing blueprint.

## New in 0.12

- **Moving items on connectors.** A line can carry real shapes, not just dots: an envelope, a document, a `JSON` tag, a parcel, any shape in the library, one after another. Set the gap between them or how many are on the line. [More below](#things-that-travel-along-the-line).
- **Blueprint.** A drafting-table look for the whole app (View › Blueprint) and a Blueprint theme for pages (Design › Themes).
- **Copy Style and Paste Style** (⌥⌘C / ⌥⌘V), and a Format Painter that works on connectors too, moving items included.
- **Smoother connectors.** Drop an end anywhere on a shape's edge and it stays there; lines between boxes stay straight as you move them; more connection points on every shape.
- **A getting-started tour** on first launch, and any time from Help › Getting Started.

New in 0.11: **isometric diagrams** (View › Isometric) and scrolling page tabs. See [Releases](../../releases) for every version.

## Features

<table>
<tr>
<td width="50%" valign="top">

**Drawing**
- 180 shapes in 10 searchable stencil groups: basic, flowchart, network, UML and data, containers and swimlanes, cloud infrastructure, cloud zones, enterprise integration, CI/CD and DevOps, architecture artifacts (C4, ADRs, risks, requirements)
- Your own SVG icon folders as stencils, e.g. a cloud vendor's official icon pack
- Right-angle, straight and curved connectors with glue, AutoConnect, line jumps and routing around shapes
- Connection points on every side, and ends that pin anywhere along an edge or slide to keep a line straight
- Drag any connector segment to reroute it by hand
- Auto Arrange: layered top-down or left-to-right, grid, containers and swimlanes

</td>
<td width="50%" valign="top">

**Organising**
- Multiple pages, layers, groups, containers and swimlanes
- Sub-diagrams with live previews, breadcrumbs and Back (⌘↑)
- Shape data (key/value fields) on any shape or connector
- Themes, quick styles, Copy Style / Paste Style, Format Painter, and light, dark and Blueprint looks. Text stays readable on any fill.
- Multiple windows, one per diagram
- Crash recovery and an unsaved-changes prompt
- A getting-started tour (Help › Getting Started)

</td>
</tr>
</table>

### Start from a template

<img src="docs/images/gallery.png" alt="The New Diagram gallery with categories and live template previews" width="100%">

19 built-in templates. You can also save your own diagrams as templates (File › Save as Template).

| Category | Templates |
|---|---|
| Solution architecture | Solution Architecture Pack (overview with 5 linked pages) · C4 System Context · C4 Containers · Decisions, Risks & Requirements · Enterprise Integration |
| Cloud & infrastructure | Three-Tier Web App · Microservices & Events · Data Platform · Network & Security Zones |
| CI/CD & DevOps | CI/CD Pipeline · GitOps Delivery · Environment Promotion · Infrastructure as Code |
| Software design | Sequence Diagram · Data Model (ER) · How a Request Travels (isometric, with a story) |
| Flowchart | Basic Flowchart · Cross-Functional (swimlanes) · Blank |

### Turn a pipeline file into a diagram

<img src="docs/images/pipeline.png" alt="A GitHub Actions workflow imported as a diagram: trigger, then jobs in stage columns, with environments labelled" width="100%">

Open or drop a CI/CD definition and Naqsha draws it:
- The trigger comes first, then jobs in stage columns, ordered by `needs`, `dependsOn` or `stage`.
- Matrix builds, environments and manual approvals are labelled on the jobs.
- Each job opens a page of its steps, with `run:` scripts shown as code.

| Supported definitions |
|---|
| GitHub Actions (`.github/workflows/*.yml`) · GitLab CI (`.gitlab-ci.yml`) · Azure Pipelines (`azure-pipelines.yml`) · Bitbucket Pipelines (`bitbucket-pipelines.yml`) · Jenkins (`Jenkinsfile`, declarative) |

### Diagrams that move

Make product flow along a line, data run along a link, a pump spin or an alarm blink. Animations play in the editor (View › Play), export as an animated GIF for slides and email, and stay animated in SVG for web pages.

<img src="docs/images/production-line.gif" alt="A beverage bottling line in Naqsha: product flows along the conveyors and the bottleneck machine glows" width="100%">

### Things that travel along the line

<img src="docs/images/moving-items.gif" alt="An order flow in Naqsha: a POST /order tag travels from the app to the API gateway, an order tag and a lock to the Orders service, documents to the database, an OrderPlaced event to the event bus and envelopes to the email service" width="100%">

Choose **Moving dots** for a connector, then under **Animation › Moving items** turn the dot into any shape: an envelope, a document, a database, a `JSON` tag. Add more and they leave in turn. Give each a label, size, fill and outline, and set the **spacing** as a gap or as a number on the line. Or draw any shapes, select them with the connector and choose **Send along the connector**. Copy Style and the Format Painter carry it all to other connectors.

### Tell it as a story

Give a page a **story** (View › Story): steps in which shapes appear, connectors draw themselves, items travel, numbers count up and alarms go off, each with a caption. Present it full screen (View › Present) with the arrow keys or a clicker, or export it as an **MP4 video**, tall for TikTok, Reels and Shorts or wide for YouTube and LinkedIn.

### Isometric

<img src="docs/images/isometric.png" alt="A microservices architecture shown isometric: services and databases stand as blocks on a tilted plate, with the gateway, clients and event bus around it" width="100%">

**View › Isometric** stands a page up in 2.5D: shapes become blocks, icons stand on tiles with their names in pills, containers become plates. You keep editing the flat page; Present and the image, PDF and video exports use the isometric picture.

### Blueprint

<img src="docs/images/blueprint.png" alt="Naqsha in the Blueprint appearance: navy panels and cyan accents, with a CI/CD pipeline drawn as glowing cyan outlines on a dark grid" width="100%">

**View › Blueprint** gives the whole app a drafting-table look. **Design › Themes › Blueprint** gives a page the same look, so it carries into exports.

### Node-RED

- **Draw your flows.** Open a `flows.json`, or paste a flow copied from Node-RED. Every tab becomes a page, subflows open from the nodes that use them, and groups, link wires and configuration nodes come along. Useful for documenting what runs on the edge.
- **Live drawings.** The [`node-red-contrib-naqsha`](https://www.npmjs.com/package/node-red-contrib-naqsha) add-on ([source](nodered/)) shows a Naqsha drawing as a live view from your flows: levels and flows on the instruments, pumps running or stopped, alarms in red. Monitoring only; nothing is sent back. Install it from Node-RED's *Manage palette* (search for `naqsha`) or with `npm install node-red-contrib-naqsha`.

<img src="docs/images/nodered-live.png" alt="A pump station P&ID served live by Node-RED, with pressure, flow and level values on the instruments and the duty pump's discharge line flowing" width="100%">

### Inside Word, Excel, PowerPoint and ONLYOFFICE

Insert a diagram into a document and keep it editable: the file holds the picture and the diagram, so it opens in Naqsha again whenever it changes. See [`office/`](office/) for the Microsoft Office add-in and [`onlyoffice/`](onlyoffice/) for the ONLYOFFICE plugin, which you can install from **Plugins › Plugin Manager** in ONLYOFFICE.

## Languages

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/languages-dark.png">
  <img src="docs/images/languages-light.png" alt="The same order flowchart in Arabic, Hindi, Japanese, Chinese and Thai, exported from Naqsha as PNG" width="100%">
</picture>

Naqsha's interface is available in 17 languages:

| | | | |
|---|---|---|---|
| English | العربية (Arabic) | Français | Español |
| Português | हिन्दी (Hindi) | فارسی (Persian) | اردو (Urdu) |
| Bahasa Melayu | Bahasa Indonesia | ไทย (Thai) | Tiếng Việt |
| 简体中文 | 繁體中文 | 日本語 | Filipino |
| Kiswahili | | | |

- **Choosing a language.** Naqsha starts in your system's language. To pick another, use the globe button in the title bar. In the browser version you can also add `?lang=` to the address, for example [nixpx.com/naqsha/app?lang=ar](https://nixpx.com/naqsha/app?lang=ar).
- **Right to left.** In Arabic, Persian and Urdu the window is mirrored: shapes on the right, the format pane on the left, and the ribbon, tabs and status bar running right to left.
- **Text in diagrams.** Shape text in any of these scripts is joined, ordered and wrapped correctly. That includes Arabic letters joined with mixed Latin tags and numbers, Hindi conjuncts, Thai, and Chinese and Japanese. SVG, PNG and PDF exports contain real, selectable text in the same fonts as the canvas.
- **Fonts included.** Noto Sans Devanagari, Thai and Arabic, and a 4 MB everyday-character cut of Noto Sans CJK, so nothing depends on the fonts installed on the computer. The browser version downloads the Chinese/Japanese font only when a drawing first needs it.

What's still English: text the app generates inside drawings (legends, title blocks, line-balance charts, Excel schedules), and the sample content of templates. Thai lines break between characters rather than between words, and Urdu uses the Naskh style, not Nastaliq.

**Help translate.** Translations live in [`locales/`](locales), one JSON file per language, keyed by the English text. If a phrase reads wrong in your language, especially an engineering term, please open an issue or a pull request. `python3 tools/i18n.py missing fr` lists what a language still lacks.

## Open and save any format

| Format | Open | Save | What's kept |
|---|:---:|:---:|---|
| Naqsha `.nqs` | ✓ | ✓ | Everything. Plain JSON, so it diffs well in git. Older `.schx` files open too. |
| Microsoft Visio `.vsdx` | ✓ | ✓ | Masters, styles, groups, rotation and flip, text blocks, layers, shape data, glued connectors, pictures, page links |
| draw.io / diagrams.net `.drawio` | ✓ | ✓ | Pages, layers, containers, HTML labels, label positions, data, waypoints, page links. Both compressed and plain files. |
| SVG | ✓ | ✓ | Paths become editable shapes, text becomes text, embedded images become pictures |
| PNG · PDF | — | ✓ | Vector PDF. Sub-diagram previews are included. |

Legacy binary Visio files (`.vsd`) aren't supported; re-save them as `.vsdx` in Visio.

## Install

Get the latest version from **[Releases](../../releases/latest)**:

| System | Download | Notes |
|---|---|---|
| macOS 11+ (Apple Silicon and Intel) | `Naqsha-…-macos-universal.dmg` | Open it and drag **Naqsha** to Applications |
| Windows 10 / 11 (x64) | `Naqsha-…-windows-x64-setup.exe` | Installs for your user, no admin needed. Also a portable `.zip`. |
| Ubuntu / Debian | `naqsha_…_amd64.deb` | `sudo apt install ./naqsha_*_amd64.deb` |
| Red Hat / Fedora / Rocky / Alma | `naqsha-…x86_64.rpm` | `sudo dnf install ./naqsha-*.x86_64.rpm` |
| Other Linux (x86_64) | `naqsha-…-linux-x86_64.tar.gz` | Unpack and run `./naqsha` |
| Any modern browser | **[nixpx.com/naqsha/app](https://nixpx.com/naqsha/app)** | Nothing to install. Save downloads a `.nqs`; unsaved work is kept in the browser. |

The Linux build runs on Ubuntu 20.04+, Debian 11+, RHEL 8+ and recent Fedora, on X11 or Wayland. File dialogs use the desktop portal (`xdg-desktop-portal`), which GNOME and KDE already have.

The macOS and Windows builds aren't code-signed yet. On a Mac, right-click Naqsha › Open the first time. On Windows, choose More info › Run anyway if SmartScreen warns you.

### Build from source
Install Rust from [rustup.rs](https://rustup.rs), then:

```bash
cargo build --release                     # any OS: target/release/naqsha(.exe)
./build-mac.sh --install                  # macOS: Naqsha.app + .dmg (universal), installed into /Applications
./build-web.sh                            # browser: dist/web (+ dist/naqsha-web.zip), static files for any web server
```
The browser build needs `rustup target add wasm32-unknown-unknown` and `cargo install wasm-bindgen-cli` at the version in `Cargo.lock`; `wasm-opt` (binaryen) makes it smaller. Serve `dist/web` as static files from any path. It needs no backend.
On macOS, add `--native` for a faster build for your Mac only. To distribute the Mac app, set `SIGN_IDENTITY="Developer ID Application: …"` and notarize.

Pushing a `v*` tag runs `.github/workflows/release.yml`, which builds every package above and publishes them as a GitHub Release.

## Keyboard shortcuts

Shown with Mac keys. On Windows and Linux, ⌘ is Ctrl, ⌥ is Alt and ⇧ is Shift; the app shows the right names for your system.

| Action | Keys | Action | Keys |
|---|---|---|---|
| New (template gallery) | ⌘N | Auto Arrange | ⇧⌘L |
| Open / Save | ⌘O / ⌘S | Light / dark | ⇧⌘D |
| Pointer · Connector · Text · Pan | V · C · T · H | Open sub-diagram / Back | ⌘↓ / ⌘↑ |
| Duplicate | ⌘D or ⌥-drag | Group / Ungroup | ⌘G / ⇧⌘G |
| Edit text | Double-click, or just type | Front / Back | ⇧⌘] / ⇧⌘[ |
| Fit page / 100% | ⌘1 / ⌘0 | Lock | ⌘L |
| Copy Style / Paste Style | ⌥⌘C / ⌥⌘V | Previous / next page | ⌥⌘← / ⌥⌘→ |
| Cancel a drag, close a menu | Esc | All shortcuts | ⌘/ |

## Command line

```bash
naqsha --export in.vsdx out.drawio          # convert between .nqs, .vsdx, .drawio
naqsha --export in.nqs out.pdf 2 --dark      # page 2 as PDF / PNG / SVG, optionally --dark or --blueprint
naqsha --export .github/workflows/ci.yml ci.png
naqsha --export line.nqs line.gif            # one loop of the page's animations as a GIF
naqsha --arrange lr in.drawio out.nqs        # auto-arrange: tb | lr | grid
naqsha --templates ./out                     # write every built-in template as .nqs
```

## Naqsha Pro

Naqsha is free and open source. **Naqsha Pro** adds what engineers need to deliver drawings:

- P&ID, water and wastewater, IEC electrical, production line, value stream map and IoT symbols, with automatic tags
- Line Balance (takt, bottleneck, line output) and the VSM lead-time ladder
- Sheets with your title block, drawing sets with a legend and register, multi-sheet PDF, DXF for AutoCAD
- Equipment, instrument and cable schedules for Excel, and a bill of materials from your own product list
- Nineteen ready-made engineering drawings, from treatment plants to bottling lines and IIoT architectures

Pro is part of the official downloads and the browser version, with a 14-day free trial, a subscription or a lifetime licence. See [nixpx.com/naqsha](https://nixpx.com/naqsha#pro).

Pro's code is closed source and isn't in this repository: building from source gives the free edition (`src/pro_stub.rs`). Diagrams made with Pro open and display in every edition.

## Roadmap

- Open files from a URL in the browser version, and your own templates there
- Comments and review mode
- Visio stencil files (`.vssx`) as shape libraries
- Data-linked shapes (CSV / JSON)

Ideas and bug reports are welcome in [Issues](../../issues).

## Contributing

```bash
cargo test --release      # formats, routing, layout, sub-diagrams, pipelines, templates, languages
cargo run --release       # run the app
```

<details>
<summary>Project layout</summary>

```
src/main.rs        startup, CLI, per-window frame
src/shell.rs       multiple windows
src/app.rs         application state, documents, undo, files
src/model.rs       document model (pages, shapes, connectors), serde JSON
src/canvas.rs      canvas interaction: select, move, resize, connect, edit routes
src/render.rs      drawing shapes and connectors; readable text colours
src/geom.rs        transforms, connection points, connector routing
src/route.rs       obstacle-avoiding routing, route clean-up, line jumps
src/layout.rs      Auto Arrange
src/subpage.rs     sub-diagrams and navigation
src/templates.rs   built-in templates
src/library.rs     stencils and shape geometry
src/userlib.rs     SVG stencil folders
src/ui.rs          ribbon, panels, format pane, dialogs, shortcuts
src/export.rs      SVG / PNG / PDF export
src/anim.rs        animations: flow, moving dots and items, glow, pulse…
src/story.rs       stories: steps, captions, presenting; video.rs makes the MP4
src/iso.rs         the isometric picture
src/guide.rs       the getting-started tour
src/formats/       vsdx.rs · drawio.rs · svgin.rs · pipeline.rs
src/macos.rs       native menu bar, Finder integration
src/platform.rs    per-OS glue: shortcut names, data folders
src/files.rs       file dialogs and saving; the browser's file picker, downloads and tabs
src/i18n.rs        interface languages, the language picker, mirrored layout
src/rtl.rs         Arabic shaping and right-to-left ordering
src/scripts.rs     fonts for Devanagari, Thai, Chinese and Japanese
locales/           translations, one JSON file per language
vendor/usvg/       usvg with a fix for Indic text in exports
assets/            icon.svg (source), Naqsha.icns
linux/  windows/   desktop entry, file types, installer
web/               the browser page (index.html) and its fonts
examples/          sample.nqs, make_icon.rs, render_svg.rs
```
</details>

## Formerly Schemix

Naqsha was called Schemix during early development. Older `.schx` files open as normal. Your settings, recent files and saved templates move over automatically the first time Naqsha starts.

## License

[MIT](LICENSE) © 2026 Nixpx LLC. Naqsha Pro (the private `pro/` module) is proprietary.

<div align="center"><sub>Made by <a href="https://nixpx.com">Nixpx</a></sub></div>
