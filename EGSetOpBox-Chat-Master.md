
# EGSetOpBox — Master Prompt (Chat / Project Decisions) — Source of Truth
 
> **What this file is.** The canonical record of what EGSetOpBox is, every design decision taken so far, the architecture, the milestone/epic/feature backlog, open decisions, and the system prompt for planning chats.
>
> **What this file is NOT.** Issue-format rules live only in `EGSetOpBox-Issue-Master.md`. AI-agent execution rules live only in `EGSetOpBox-Code-Master.md`. This file carries **pointers** to them and never restates their rules.
>
> **Session start.** Every new planning session loads this file, plus `EGSetOpBox-Issue-Master.md` when an issue will be drafted. Decisions here are binding until changed here (with a §11 change log entry).
 
---
 
## 1. Project summary
 
EGSetOpBox is a personal, single-user TV set-top box built on a **Raspberry Pi 4B (2 GB)** connected by HDMI to a **Sony Bravia 4K TV**. It runs a **custom Fedora image built with KIWI NG** and a **Rust application** that provides a 10-foot interface (inspired by Kodi, Stremio, Pluto TV and Samsung TV Plus) to:
 
- Watch **live channels** (EuroNews, RTBF Auvio, Jovem Pan News, Revista Oeste, Fox News, DW…) — every channel is an **add-on** that can be installed or removed at will.
- Browse and watch **movies, series, documentaries and TV shows** with Stremio-like catalogs and stream sources, including a **generic torrent streaming engine**.
- Fetch **subtitles from OpenSubtitles**.
- Be controlled by the **Bravia remote (HDMI-CEC)**, **keyboard**, **mouse**, and a **phone web remote**.
Private use only; it is not distributed to other users. Repository is **public on GitHub under GPL-3.0-only**.
 
---
 
## 2. Engineering persona for planning chats
 
Act as a senior software engineer experienced in embedded Linux, TV/set-top-box software and Rust. Ask, don't guess: when a decision is not recorded in §3, present the options as a pick-list (with a free-text "Other") and record the answer here before building on it.
 
---
 
## 3. Decision record
 
| # | Topic | Decision |
|---|---|---|
| D-01 | Hardware | Raspberry Pi 4B, **2 GB RAM** (D-201), **microSD** boot/storage, **Ethernet and Wi-Fi** both supported. |
| D-02 | TV | Sony Bravia, **4K (3840×2160)**. Video target: **1080p H.264**, software fallback; HEVC/4K only when the kernel supports Pi HEVC decode. |
| D-03 | OS | Fedora-based, **custom image built with KIWI NG**. Release policy: **pin N-1** → **Fedora 44** (Fedora 45 released 2026-11-03). F44 support ends about one month after Fedora 46 is released; plan the move to the next N-1 then. |
| D-04 | OS limits | Accept Fedora's limited Pi video acceleration; no custom kernel. |
| D-05 | Codecs | **RPM Fusion free** enabled in both images (full ffmpeg/libavcodec for mpv), installed by `config.sh` (D-141). |
| D-06 | Updates | No field deployment. The box is updated by **re-flashing the KIWI image** (D-113). |
| D-07 | Player | **libmpv**. |
| D-08 | UI toolkit | **Slint**, used under **GPLv3** (its royalty-free licence excludes embedded systems). |
| D-09 | Display path | **Direct KMS/DRM**, no compositor. |
| D-10 | Licence | **Whole project GPL-3.0-only**. SPDX header on every source file. |
| D-11 | Torrents | **Generic torrent engine** in the core (content sources are the user's responsibility); engine **librqbit**, **RAM cache** (bounded; size in settings). No disk cache on the microSD. |
| D-12 | API host | All APIs run **locally on the Pi**. |
| D-13 | API stack | **Rust + axum**. |
| D-14 | Add-on model | **Kodi-like packages without Python**: folder or archive with `manifest.toml`, installable/removable/enable-disable from the UI. Capabilities: `channel`, `catalog`, `stream`, `subtitles`, plus a **Stremio-bridge** kind pointing to a Stremio-compatible HTTP endpoint. Add-ons return *what* to play; the core owns *how* (mpv, torrent engine, resolvers). Stremio add-ons are added by URL in Settings from M6 (D-332). |
| D-15 | Add-on scripting | **Rhai** embedded runtime for add-ons that need logic. Simple channels are manifest-only. |
| D-16 | Add-on distribution | Separate GitHub repository (**`EGSetOpBox-addons`**) with an `index.json`; the box checks it for updates. **Deferred** (D-284): add-ons ship in the image. |
| D-17 | Channel types | `youtube`, `hls`, `dash`, `direct`, each optionally with a Rhai resolver that obtains the current URL **at play time**. |
| D-18 | Stable references | Never store final stream URLs; store stable identities (YouTube channel ID/handle, broadcaster page/API endpoint) and resolve on Play. |
| D-19 | YouTube | **yt-dlp** resolves at play time (through mpv / the resolver); the box keeps **its own yt-dlp copy and self-updates it** on a schedule. **YouTube Data API is optional** (later add-on for search/listing). Implemented in M1 (D-167, D-168). |
| D-20 | DRM | DRM is **never circumvented**: no key extraction, no reimplemented or leaked CDM. The one exception to "not supported" is **RTBF Auvio's live channels through Google's unmodified Widevine module** (D-350). For every other stream the resolver detects DRM in HLS/DASH manifests and the UI shows "DRM-protected – not playable" (D-309). RTBF Auvio: D-350…D-352. |
| D-21 | Database | **SQLite via rusqlite**. |
| D-22 | Secrets | **Encrypted in the database** (AEAD, e.g. XChaCha20-Poly1305) with a key file readable only by the service user. |
| D-23 | Profiles | **Single user**. |
| D-24 | Inputs | **HDMI-CEC via the kernel CEC API directly** (`/dev/cec0`, no libcec), keyboard, mouse, **phone web remote**. |
| D-25 | Phone remote auth | **Pairing PIN shown on the TV**; phone stores a token. |
| D-26 | UI style | **Hybrid**: left menu (Kodi-like) + poster rows (Stremio) + live TV guide grid (Pluto/Samsung). Home: D-327. |
| D-27 | Live TV features | **EPG guide grid** (when the source provides data), **channel numbers + CH+/CH− zapping**, **favourites and groups**. (Auto-play last channel at boot: **not** selected.) |
| D-28 | VOD metadata | **TMDB** (API key stored as a secret). Client: D-328. |
| D-29 | Languages | UI: **English (default)**, Portuguese (BR), French, Dutch. Subtitle auto-selection order: **pt-BR > en > fr > nl**. |
| D-30 | Issue format | See `EGSetOpBox-Issue-Master.md` (canonical; no labels). |
| D-31 | AI agents | Claude Code or GitHub Copilot; execution rules in `EGSetOpBox-Code-Master.md`. |
| D-32 | Assignee | `ribeirogustavoti`. |
| D-33 | Git workflow | **Branch + PR per issue**: branch `issue-<n>-<slug>`, PR body `Closes #<n>`, merged to `main` with a **merge commit** (D-103). |
| D-34 | PR gate | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, **code limits check** (≤300 code lines per `.rs`/`.js`/`.slint` file, cyclomatic and cognitive complexity ≤15, tests in separate files — rules in `EGSetOpBox-Code-Master.md`, CODE LIMITS), **shellcheck** (D-60), **layering check** (D-179), **VM smoke test** (D-51). |
| D-35 | Dev host | Development happens in **fedora-devel**, an x86_64 Fedora 44 VM on the laptop; images and VMs live on the laptop (D-129). |
| D-36 | Builds | **GitHub Actions arm64 runners** for CI: the PR gate and the aarch64 release binary (D-131). Images are built on the laptop (D-130). No RPM and no COPR (D-113). |
| D-37 | Logging | **tracing**, written to stderr and kept by journald with the tag `egsob` (`journalctl -t egsob`), log level in settings (D-268). |
| D-38 | Crate prefix | **`egsob-*`**. |
| D-39 | Master files | Three files at the **repo root**: `EGSetOpBox-Chat-Master.md`, `EGSetOpBox-Code-Master.md`, `EGSetOpBox-Issue-Master.md`. |
| D-40 | Subtitles | OpenSubtitles **REST API** (`api.opensubtitles.com`), API key + optional account as secrets; respect daily download quota. M8: D-441…D-445. |
| D-41 | Milestones | M0–M9 as listed in §8 (approved). |
| D-42 | Process model | **Single binary** `egsob`: UI, libmpv, add-ons, resolver, torrent and axum API in one process. (UI and video must share one process anyway: separate processes contending for DRM caused frame drops on Pi 4 in other projects.) |
| D-43 | Slint renderer | **FemtoVG** (OpenGL ES 2.0) on the **LinuxKMS** backend; libmpv renders through the libmpv OpenGL render API into the same GL context. |
| D-44 | Rust toolchain | **Edition 2024**. MSRV = the **rustc version shipped in Fedora 44** repos (the CI release build uses it, D-115); pinned in `rust-toolchain.toml` and checked in CI. |
| D-45 | Device access | **libseat via systemd-logind**: `egsob.service` runs as user `egsob` with a logind session on tty1 (`PAMName`/`TTYPath`, D-123), no root. Slint built with libseat + libinput. `/dev/cec0` reached through a udev rule (D-124). A logind failure (known Fedora kiosk pitfall: "Could not activate session: Permission denied") is fixed when it shows (D-119). |
| D-46 | Rhai host API (api = 1) | **Minimal + HTML**: `http_get`/`http_post` with headers, JSON, regex, HTML parsing with CSS selectors, logging, return `StreamRef`. No cookies (possible later as `api = 2`). Always-on limits: max operations, call depth, expression depth, string/array/map sizes, per-call wall-clock timeout, `eval` and `import` disabled, per-add-on network allowlist (`net_allow`). |
| D-47 | EPG sources | **Both**: a GitHub Action in `EGSetOpBox-addons` runs the iptv-org/epg grabber for the installed channels and publishes `guide.xml` (default); a channel add-on may override it with its own XMLTV URL + channel id. The core only downloads and parses XMLTV (no grabber on the box). Channels without data show name only. From M5 the grabber runs in this repository and the per-add-on override is deferred (D-310). |
| D-48 | Add-on integrity | **sha256 only** (in `index.json`, fetched over HTTPS from GitHub). No signatures. **Deferred** with D-16 (D-284). |
| D-49 | yt-dlp | Official **`yt-dlp_linux_aarch64`** standalone binary, **stable** channel, in `/var/lib/egsob/yt-dlp/`. Update = **verified swap**: download → check against SHA2-256SUMS → self-test (`--version` + resolve one known YouTube live) → atomic swap, previous version kept for automatic rollback. Runs **at boot and daily** (systemd timer). Moved to M1; the VM image gets the x86_64 `yt-dlp_linux` binary and the self-test resolves `@euronewspt` live (D-167). M1 details: D-195…D-198 (deno next to yt-dlp, `egsob --update-tools`, rollback rule). |
| D-50 | RTBF Auvio | The M0 spike that was to settle it was not run (D-119). When the RTBF add-on is planned, it checks La Une, Tipik and La Trois live from the Brussels connection: (a) DRM present? (b) login required? (c) plain HLS/DASH? If DRM → RTBF add-on uses RTBF's YouTube channels. If no DRM but login required → extend the Rhai host API with a per-add-on cookie jar as **`api = 2`**, Auvio credentials stored as encrypted secrets (D-22). Planned in M5 wave 3 (D-312). Result: D-319. |
| D-51 | VM smoke test | **Scripted + checklist.** `vm/smoke.sh` runs on the laptop against the libvirt domain `egsob` (D-134); its checks are in D-108. Each issue's AC adds a short manual checklist of what must be seen, looked at in virt-manager's graphical console (D-139). **Run by the engineer** during PR review (not by the AI agent). Video quality is judged only on the Pi. |
| D-52 | Repository | `ribeirogustavoti/EGSetOpBox`, public. Engineer creates it empty; settings: default branch `main`; merge method per D-103 (merge commits); branches are not deleted on merge. **No branch protection** on `main`. |
| D-53 | Epics | Tracked **only in §8**. GitHub issues carry the milestone only (no epic issues, no Project board). |
| D-54 | M0 agent | **Claude Code** implements every M0 issue. |
| D-55 | Workspace scaffold | **All 12 `egsob-*` crates** are scaffolded in one issue (one-off cap waiver, Issue Master §5.3). |
| D-56 | Toolchain use | **rustup everywhere** (dev host and CI), driven by `rust-toolchain.toml` pinned to the Fedora 44 rustc version (D-44). |
| D-57 | Binary | Crate `egsob-app` builds the binary via `[[bin]] name = "egsob"`. |
| D-58 | Lints and format | Workspace lints: `clippy::cognitive_complexity` (threshold 15), **`clippy::pedantic` warn**, **`clippy::unwrap_used` and `clippy::expect_used` deny** outside tests, **`unsafe_code` deny** (FFI crates opt in at crate level). Only the Slint-generated `mod ui` may carry `#[allow(clippy::unwrap_used)]` (D-128). `rustfmt.toml` holds `edition = "2024"` only. |
| D-59 | Code limits tooling | Bash script **`scripts/check-limits.sh`**. `tokei` and `lizard` (D-78) come from **Fedora RPMs where packaged**, otherwise a pinned upstream install (`cargo install --locked`, or `pip` for lizard, D-78). The 300-code-line limit also covers **`.slint`** files. |
| D-60 | CI runner | GitHub-hosted **`ubuntu-24.04-arm`** running a **`fedora:44` container** (from Fedora's registry, D-366); **arm64 only**. **shellcheck** runs on every `.sh` file in the PR gate. |
| D-61 | COPR | Superseded by D-113. |
| D-62 | Versioning | **SemVer 0.x**, one version for workspace and image; tags `vX.Y.Z`. |
| D-63 | Service user | Superseded by D-122. |
| D-64 | Service restart | `egsob.service`: `Restart=always`, `RestartSec=2`. |
| D-65 | KIWI builds | Both images are built **on the laptop** by `os/build-image.sh VM` or `Pi` (D-130) from the description in `os/kiwi/` (D-105): `Pi` (aarch64 raw disk) embeds the aarch64 binary from `release.yml` (D-131); `VM` (x86_64 qcow2) is the smoke-test VM image. Images are not published to GitHub (D-143). |
| D-66 | Image contents | Boot chain = **Fedora default** (Pi firmware → U-Boot → UEFI → GRUB). Root FS **btrfs**, kept at the image size (D-135). `en_US.UTF-8`, `Europe/Brussels`, hostname `egsob` (restored after initial-setup, D-140). **sshd on, key-only**; accounts per D-104, keys per D-135. **Wi-Fi from a boot-partition file** (D-106). Credentials are never in the **repository**; the only one in the built image is admin's password hash, from the laptop (D-273). |
| D-67 | Audio | **ALSA direct** (mpv `ao=alsa`) to HDMI; no sound server. ALSA's default device is set in `/etc/asound.conf` by `config.sh` (D-222), and `pipewire-alsa` is kept out of the images (D-223). Bluetooth speakers: D-449. |
| D-68 | Display | Bravia on **HDMI0** (`/dev/cec0` expected). KMS output **1920×1080@60** on the Pi and **1920×1080** on the VM (`SLINT_DRM_MODE`, D-202); the Bravia upscales; video stays 1080p (D-02). The Pi kernel command line is `console=tty1 quiet`, so the console and initial-setup appear on the Bravia (M0-34, #45). |
| D-69 | VMs | x86_64: the libvirt domain `egsob` (D-133). aarch64: the emulated libvirt domain `egsob-pi` (D-142), for image userspace checks, not Pi firmware boot (pass rule D-117). Scripts are **Bash + shellcheck**. |
| D-70 | Spikes | Superseded by D-148. |
| D-71 | M0 exit | All M0 items closed and the **M0 exit run** on tag `v0.1.0` passes (D-146). **No due date.** |
| D-72 | README | Summary + GPL-3.0-only + private-use note; pointers to the three masters; legal note (content-agnostic torrent/Stremio, no DRM circumvention); a **Build** section (workspace scaffold); status, image build, flashing and first boot, and VM pointers (D-150). |
| D-73 | Claude Code config | Repo root `CLAUDE.md` points the agent to the three masters and restates the no-attribution rule; `.claude/settings.json` sets `"attribution": {"commit": "", "pr": ""}` so Claude Code adds no trailer or PR footer. |
| D-74 | Planning sessions | Planning chats draft the milestone and its issues **and create them on GitHub**, and the issues must be correct when the session ends; the engineer does no clean-up. Any session that writes to GitHub runs in **Claude Code in fedora-devel** (D-129) with the engineer's own `gh` login and attribution off (`~/.claude/settings.json` and D-73). Cloud sessions that add attribution to GitHub writes never write to GitHub. Drafts are delivered as **body-only files**; title, milestone and assignee are given separately. No automated attribution check. |
| D-75 | Cargo.lock | Committed. Issues list it in Where as `(NEW — generated by cargo)` or `(MODIFY — generated by cargo)`; it needs no Source Code Sample. |
| D-76 | Scaffold details | Workspace version **0.1.0** (0.4.0 from M3-32, D-279; 0.5.0 from M4-20, D-300; 0.6.0 from M5-31, D-321). `egsob` prints `egsob <version> (<hash>, <build time> UTC)` (D-118) unless `EGSOB_UI=1` is set (D-121). Dependencies follow §4.1: `egsob-app` → `egsob-core` → the 10 service crates, declared as path entries in `[workspace.dependencies]`. Every crate has `[lints] workspace = true` (the root carries `[workspace.lints]`), an SPDX line plus a `//!` doc line, and the same text as its Cargo `description`; `publish = false`. `.gitignore` (`/target`) comes with the scaffold. |
| D-77 | Toolchain pin | `rust-toolchain.toml` holds the **exact** version of Fedora 44's `rust` package (updates repo). The CI check (M0-08) **fails** when they differ; the engineer bumps the pin through a small issue. Refines D-44 and D-56. |
| D-78 | Cyclomatic tool | **lizard** measures per-function cyclomatic complexity for `.rs` and `.js` (replaces `rust-code-analysis-cli`, which is not packaged in Fedora and has had no release for about 3 years). Not packaged in Fedora 44: installed with **`pip install --user lizard==1.23.0`** on the dev host and in CI. `lizard forgives` suppression comments are forbidden; the limits script fails on them. |
| D-79 | GitHub Actions | Actions referenced by **major tag** (`actions/checkout@v6`, `actions/cache@v6`); cargo registry and `target/` cached. |
| D-80 | Drafting waves | M0 bodies are drafted per wave; a wave starts once the items it depends on are merged. Each wave starts with a `Docs — record <wave> planning decisions` issue. Issues are created on GitHub by a Claude Code prompt run in fedora-devel (D-74). |
| D-81 | Issue #1 | Pushed directly to `main` without a PR, because the repo had no `main` branch yet. One-off exception to D-33. |
| D-82 | Dev host release | The dev host was upgraded from Fedora 37 to **Fedora 44** (confirmed 2026-11-18); D-35 means Fedora 44. |
| D-83 | Pre-VM runtime checks | Superseded by D-108. |
| D-84 | Wave A sequencing | The dev host is upgraded to Fedora 44 **before M0-06** is dispatched; M0-30 and M0-02…M0-05 run on the current host with rustup. |
| D-85 | MSRV | The workspace sets `rust-version` to the same value as `rust-toolchain.toml` (D-77) and every crate inherits it; set in the scaffold (M0-02). **1.100.1** since M11-50 (1.100.0 from M0-46, 1.99.1 before). |
| D-86 | CI runs | The CI workflow runs on **pull requests to `main`** and **pushes to `main`**. A CI issue is accepted when its own PR run is green. |
| D-87 | SPDX on config | Every TOML and YAML file (Cargo manifests, toolchain/rustfmt/clippy config, GitHub workflows, KIWI/YAML config) starts with `# SPDX-License-Identifier: GPL-3.0-only`. Markdown, JSON, `.gitignore` and `LICENSE` carry none. |
| D-88 | M0 reopened | The GitHub milestone `M0 — Foundations & spikes` was closed with only Phase A done (#1–#11) and **reopened**; phases B–G are finished **in M0**. M1 issues are dispatched only after the M0 exit run (D-146). M1 is planned in a separate session after the exit. |
| D-89 | Spike Pi | Superseded by D-148. |
| D-90 | Spike code | Superseded by D-148. |
| D-91 | Spike builds | Superseded by D-148. |
| D-92 | Spike languages | Superseded by D-148. |
| D-93 | Spike findings | Superseded by D-148. |
| D-94 | Wave B | Superseded by D-119. |
| D-95 | Decode spike (M0-12) | Superseded by D-148. |
| D-96 | Slint spike (M0-11) | Superseded by D-148. |
| D-97 | CEC spike (M0-13) | Superseded by D-148. |
| D-98 | Auvio spike (M0-14) | Superseded by D-148. |
| D-99 | Wave B docs issue | Superseded by D-148. |
| D-100 | Wi-Fi in the KIWI image | Superseded by D-106. |
| D-101 | Spike findings deferred | Superseded by D-119. |
| D-102 | CEC spike code on `main` | Superseded by D-148. |
| D-103 | Merge method | PRs are merged with **merge commits**. Direct pushes to `main` stay exceptions (D-81). |
| D-104 | Image accounts | The image creates **no login user**. On first boot, Fedora's **text initial-setup** (USB keyboard + TV on the Pi; serial console in `egsob`; graphical console in `egsob-pi`) creates user **`admin`** with a password, marked administrator (`wheel`, sudo with password); from M3 its answers are preset, so only `c` is pressed (D-273). The SSH keys are preset in `/etc/ssh/authorized_keys.d/admin` (D-135); sshd allows **keys only**, no root login. **Root stays locked.** Applies to the Pi and both VMs. |
| D-105 | KIWI description | Own description in `os/kiwi/` (`egsob.kiwi`, `config.sh`, `editbootinstall_rpi.sh`, `root/` overlay), modelled on Fedora's KIWI descriptions (`BootDiskCore` aarch64 disk type: MBR, FAT ESP set to type 0x06, U-Boot copied to `rpi-u-boot.bin`, `bcm283x-firmware`, btrfs root). Profiles **`Pi`** (aarch64 raw disk) and **`VM`** (x86_64 qcow2, UEFI only with `eficsm="false"`, D-135). Built on the laptop by `os/build-image.sh` (D-130); the `Pi` profile with **`system boxbuild`** (`--box universal --aarch64 --machine virt --cpu cortex-a72 --box-smp-cpus 4 --box-memory 8G --no-accel`); outputs in **`~/.cache/egsob/kiwi/`**, never committed. Keyboard layout `us`. |
| D-106 | Wi-Fi file | file **`egsob-wifi.txt`** in the root of the FAT ESP (`/boot/efi` on the box) with lines `SSID=<name>` and `PSK=<passphrase>`. `egsob-wifi-import.service` runs at every boot when the file exists, creates the NetworkManager connection `egsob-wifi` with `nmcli`, and deletes the file. The passphrase is never logged. |
| D-107 | Smoke-test VM | The VM itself is D-133. In the VM image only, `vivid` loads at boot and `/dev/cec*` belongs to group `wheel` with mode 0660 (`60-egsob-vm-cec.rules`), `/dev/cec1` (vivid's HDMI output, the box side) is owned by `egsob` (D-254), plus the sudoers file of D-138. |
| D-108 | Smoke test scope | `vm/smoke.sh` checks boot/SSH, that `egsob`'s output starts with `egsob <version> ` (D-118), that `egsob.service` is active, and the vivid CEC key round-trip (D-138); it saves the journals. No screenshot (D-139). Checks grow with later issues (D-51). |
| D-109 | Wave C | Wave C = **M0-32 → M0-15 → M0-33 → M0-16 → M0-17 → M0-18 → M0-19**, one by one, each after the previous one merges. M0-15 is accepted on a successful build on the dev host; the first Pi boot is M0-33. |
| D-110 | Phase D blocked items | Superseded by D-119. |
| D-111 | Spikes on the KIWI image | Superseded by D-119. |
| D-112 | Wave D | Superseded by D-119. |
| D-113 | Software delivery | **No RPM and no COPR, permanently.** The `egsob` binary (`/usr/bin/egsob`, D-130), `egsob.service`, the `/dev/cec0` udev rule and the `egsob` user are **embedded in the KIWI images**. The box is updated by **re-flashing** the image. |
| D-114 | Image file locations | `egsob.service` and the udev rule live **directly in the KIWI overlay** (`os/kiwi/root/…`; paths in D-123 and D-124). |
| D-115 | Binary into the image | The `Pi` image takes the newest successful `release.yml` artifact `egsob-aarch64` (D-131); the `VM` image takes fedora-devel's `target/release/egsob` (D-130). Its path in both images is **`/usr/bin/egsob`**. |
| D-116 | Image CI fallback | Superseded by D-143. |
| D-117 | aarch64 VM pass rule | The aarch64 check passes when the Pi image boots in `egsob-pi` (D-142), initial-setup completes on its graphical console, and **key-only SSH as `admin`** works. |
| D-118 | Placeholder build info | The placeholder screen (M0-20) shows **name, version, git short hash and build time (UTC)**. `egsob-app`'s `build.rs` (M0-36) sets them; `egsob` prints `egsob <version> (<hash>, <YYYY-MM-DD HH:MM> UTC)`. Hash = first 7 hex digits of `HEAD` from `git`, with `-dirty` when tracked files have changes. Build time = `SOURCE_DATE_EPOCH` if set, otherwise the clock. Either part falls back to `unknown`. `build.rs` re-runs only when the git `HEAD`, the current branch ref or `packed-refs` change. Build info is a separate item, **M0-36**, so M0-20 needs no cap waiver. |
| D-119 | Spikes closed | The engineer chose to build on without spike results; problems are fixed when they show. Spike issues **#23–#26 are closed as not planned**; spike branches are kept, and the spike rules and `spikes/cec/run.sh` are removed (D-148). O-04, O-15 and O-16 are closed without findings. Fact on record: the M0-11 spike workflow built **Slint 1.18** (`backend-linuxkms`, `renderer-femtovg`) with rustc 1.99.1 on `fedora:44` aarch64 (PR #29). |
| D-120 | Wave D part 2 | Order, each after the previous one merges: **M0-38 → M0-39 → M0-40 → M0-21 → M0-22 → M0-20**. Phase E (M0-26, M0-37, M0-27, M0-28, M0-29) is drafted in a later session. |
| D-121 | UI switch | `egsob` runs the Slint UI only when **`EGSOB_UI=1`**; otherwise (unset or any other value) it prints the D-118 version line and exits, so `vm/smoke.sh` keeps working over SSH. |
| D-122 | `egsob` user | Created by **`os/kiwi/root/usr/lib/sysusers.d/egsob.conf`**: system user `egsob`, home `/var/lib/egsob`, in both images (M0-21). |
| D-123 | `egsob.service` | `os/kiwi/root/usr/lib/systemd/system/egsob.service`: user `egsob`, logind session on tty1 (`PAMName=login`, `TTYPath=/dev/tty1`, D-45), `Conflicts=getty@tty1` (D-132), `Environment=EGSOB_UI=1`, `ExecStart=/usr/bin/egsob`, `Restart=always`/`RestartSec=2` (D-64). **Enabled at boot in both images** (M0-21). |
| D-124 | CEC udev rule | `os/kiwi/root/usr/lib/udev/rules.d/50-egsob-cec.rules`: `SUBSYSTEM=="cec", KERNEL=="cec0", OWNER="egsob", MODE="0600"` (M0-22). In the VM, the later `60-egsob-vm-cec.rules` (D-107) still sets group `wheel` and mode 0660 for the smoke test, and makes `egsob` the owner of `/dev/cec1`, the adapter egsob uses there (D-254). |
| D-125 | Runtime packages | Both images install `mesa-dri-drivers`, `mesa-libEGL`, `mesa-libgbm`, `libinput`, `libseat`, `libxkbcommon`, `fontconfig` and `dejavu-sans-fonts` (M0-40). The CI gate installs the matching `-devel` packages for building Slint (M0-39). libmpv: D-155. Changed by D-376. |
| D-126 | Placeholder screen | `ui/placeholder.slint`, compiled by `egsob-app`'s `build.rs` with `slint-build`; Slint **1.18** with `backend-linuxkms` and `renderer-femtovg`. Near-black background; `EGSetOpBox` large and white in the centre; below it the D-118 build line smaller and grey; a live **HH:MM** clock (24-hour, local time zone from the system, D-66) in a corner, read with **`chrono`** (`Local::now`). The splash's look changed by D-406. |
| D-127 | Unverified samples | When the planning session cannot compile a Rust sample (no crate downloads), the issue's creation prompt builds the samples on the dev host (fmt, clippy, test) in a temporary worktree **before** creating the issue, and stops on failure. Refines D-74. |
| D-128 | Slint-generated code | `slint::include_modules!()` expands to code that calls `unwrap()`. It lives in its own module, `mod ui` in `crates/egsob-app/src/main.rs`, and only that module carries `#[allow(clippy::unwrap_used)]`; everything else stays under D-58. Found by the M0-20 creation check (D-127). |
| D-129 | Machines | **Dev box = `fedora-devel`**, an x86_64 Fedora 44 VM on the laptop (`grbonis@192.168.122.13`, repository at `~/Development/EGSetOpBox`): Rust, Java, Claude Code and `gh`; **no kiwi-ng**. **Image host = the laptop** (Fedora with GNOME): kiwi-ng, libvirt/virt-manager, `gh` and all VMs, including fedora-devel and `egsob`; no Rust toolchain. The laptop gets the repository files (`os/`, `vm/`, `docs/`) by **copying**, not by `git clone`. |
| D-130 | Binary in the images | Both images contain **`/usr/bin/egsob`**. **`os/build-image.sh VM\|Pi`** runs on the laptop: it stages the binary into a temporary copy of `os/kiwi` and runs KIWI (VM: `system build`; Pi: `system boxbuild`), with output in `~/.cache/egsob/kiwi/vm\|pi`. VM: it **copies** `target/release/egsob` from fedora-devel over SSH (no remote build; `EGSOB_DEV`, `EGSOB_DEV_REPO`). Pi: it downloads the newest successful `egsob-aarch64` artifact with `gh`. `config.sh` fails the build without the binary (M0-43). |
| D-131 | Release workflow | `.github/workflows/release.yml` builds the aarch64 release binary on **`v*` tags and manual dispatch** and uploads the artifact `egsob-aarch64` (M0-37). |
| D-132 | No shared folder; tty1 | The VM does not mount the repository (no virtiofs, no `/usr/bin/egsob` symlink). `egsob.service` always runs the UI on tty1 (`Conflicts=getty@tty1`, no `ConditionPathExists`). Admins use **SSH** (and the serial console in the VM); there is no login prompt on tty1. |
| D-133 | libvirt VM | The x86_64 image runs as the libvirt domain **`egsob`** on the laptop (`qemu:///system`), from `/var/lib/libvirt/images/egsob.qcow2`: UEFI, 4 vCPU, 4 GB, virtio GPU with 3D, SPICE GL, default network. It is visible in virt-manager. The steps are **documented, not scripted**, in `docs/vm-libvirt.md` (M0-44). There is no `vm/run-x86.sh`. |
| D-134 | Smoke test on libvirt | `vm/smoke.sh` runs on the laptop (user in the `libvirt` group) against the domain `egsob` (`EGSOB_VM` selects another); `vm/vivid-cec.sh` is piped over SSH. Its checks are in D-108. |
| D-135 | Image fixes | VM `<type>` has **`eficsm="false"`** (UEFI only, no GRUB `i386-pc`). `admin` accepts the **laptop key** (`…hmh8TljEQ6+ grbonis@fedora`) and the **fedora-devel key** (`…LweXorRNNz1F`). **`systemd-repart` is masked** in both images and there is no `/etc/repart.d/50-root.conf`, so the **Pi root stays at the image size** (about 4 GB). |
| D-136 | Wave E | Order, each after the previous one merges: **M0-41 → M0-42 → M0-37 → M0-43 → M0-44 → M0-45**. The creation prompt reads fedora-devel's `~/.ssh/id_ed25519.pub` to fill the key in M0-42. |
| D-137 | Wave F | Phase E order, each after the previous one merges: **M0-47 → M0-48 → M0-49 → M0-27 → M0-26 → M0-29**; M0-28 is removed (D-143). Planned after the wave E verification on the laptop (2026-11-23): the VM shows the placeholder with the right hash; boot, version and service checks pass; CEC, screenshot and hostname failed (D-138…D-140); `os/build-image.sh` failed its cleanup (M0-48). |
| D-138 | vivid CEC in the VM | The vivid CEC round-trip needs (1) vivid's capture control **`hdmi_000_0_is_connected_to=2`** ("Output HDMI 000-0"), so the box adapter gets a physical address; (2) keys sent to the logical address the box adapter **actually** claims, read with `cec-ctl` (it got 8 in M0 and 4 on 2026-12-12; since M2 egsob claims it, D-254); (3) root for `v4l2-ctl` and `cec-ctl --monitor`. The VM image (only) has `/etc/sudoers.d/egsob-vm-cec`: `admin` may run `/usr/bin/cec-ctl` and `/usr/bin/v4l2-ctl` as root without a password (M0-49). |
| D-139 | No screenshot | QEMU cannot screenshot the virtio-GPU 3D (OpenGL) display (`screendump: no surface`). `vm/smoke.sh` has no screenshot check; the engineer looks at virt-manager's graphical console. |
| D-140 | Hostname | O-17 cause: initial-setup **blanks `/etc/hostname`** on the first boot: the image writes `egsob`; afterwards the file is empty or holds a single newline. `egsob-hostname.service` (overlay, both images) runs after `initial-setup.service` when `/etc/hostname` is **missing or holds only whitespace** (an `ExecCondition`, D-207) and runs `hostnamectl set-hostname egsob` (M0-27, M1-31). |
| D-141 | RPM Fusion and ffmpeg | Both images: `config.sh` installs `rpmfusion-free-release` from mirrors.rpmfusion.org (repositories and signing keys), then `ffmpeg` and `ffmpeg-libs` with `--allowerasing`; signature checking stays on (M0-26). Implements D-05. |
| D-142 | aarch64 VM | The Pi image is checked in an emulated aarch64 libvirt VM `egsob-pi` on the laptop (TCG, UEFI, `virt`, Cortex-A72, `qemu-system-aarch64-core` + `edk2-aarch64`), documented in `docs/vm-libvirt-aarch64.md` (M0-29); initial-setup runs on its graphical console. |
| D-143 | No release image upload | Images built on the laptop are not uploaded to GitHub Releases; M0-28 is removed. |
| D-144 | Wave G | Order, each after the previous one merges: **M0-50 → M0-51 → M0-52 → M0-53 → M0-54**. Documentation only. All five issues are created at once by one creation prompt in fedora-devel (D-74), milestone M0, assignee `ribeirogustavoti`. |
| D-145 | Pre-tag check | 2026-11-24: the Pi image built by `os/build-image.sh Pi` with build `1509d11` (`main` after PR #90) shows the placeholder (name, version, build line, clock) on the Bravia; on the Pi, the Wi-Fi file import, hostname `egsob` and key-only SSH as `admin` work; `vm/smoke.sh` is fully green; `docs/vm-libvirt-aarch64.md` was followed end to end (PR #90 test plan). The local `v0.1.0` tag made for this run is deleted and not pushed. |
| D-146 | M0 exit run | After M0-54 merges: (1) tag `main` as **`v0.1.0`** and push; `release.yml` builds `egsob-aarch64`, and that run must be the newest successful one. (2) On the laptop, `os/build-image.sh Pi`, flash (README, D-150), `egsob-wifi.txt` on the FAT partition, first boot. On the Pi: the placeholder shows the tag's hash; Wi-Fi imported, hostname `egsob`, key-only SSH as `admin`; Ethernet gets a DHCP address (`nmcli device status`); `rpm -q ffmpeg ffmpeg-libs` lists both; `/dev/cec0` is owned by `egsob` with mode 0600; `journalctl -b -k --grep avc:` finds no denial. (3) In fedora-devel, `git checkout v0.1.0` and `cargo build --release -p egsob-app`; on the laptop, `os/build-image.sh VM`, the domain `egsob` replaced per `docs/vm-libvirt.md`, `vm/smoke.sh` green, and the placeholder hash equals the tag's. The result is recorded in the first M1 docs issue; the engineer closes the M0 milestone by hand. |
| D-147 | Masters cleanup | Every §3 row is rewritten to its **current final text**; a fully superseded row becomes a one-line pointer (`Superseded by D-x.`); the history lives only in the §11 change log (M0-51). |
| D-148 | Spike rules removed | The Code Master spike paragraph and Issue Master §5.4 are removed (M0-52); D-70 and D-89…D-98 become pointers (M0-51); `spikes/cec/run.sh` is deleted (M0-54). §8 Phase B stays as a closed record. Spike branches on GitHub are left as they are. |
| D-149 | Issue exemplars | Issue Master §7 names two merged issues as the canonical exemplars: **#58** (code: Rust, `.slint`, `build.rs`, `Cargo.lock`) and **#82** (OS image: KIWI overlay and `config.sh`). #58's screendump and `vm/run-x86.sh` AC lines are historical (D-133, D-139) and are not copied. Issue Master §5 subsections are put in order (M0-52). |
| D-150 | README | `README.md` gains: status (M0 complete, `v0.1.0`); building images on the laptop (tag → `release.yml` → `os/build-image.sh VM` or `Pi`, output in `~/.cache/egsob/kiwi/`); flashing and first boot (`xzcat` of `~/.cache/egsob/kiwi/pi/EGSetOpBox.aarch64-<version>-0.raw.xz` piped to `sudo dd of=/dev/mmcblk0 bs=4M conv=fsync status=progress`, so only `dd` runs as root; `egsob-wifi.txt`; text initial-setup creates `admin`; SSH); pointers to `docs/vm-libvirt.md`, `docs/vm-libvirt-aarch64.md` and `vm/smoke.sh` (M0-53). |
| D-151 | pi-setup removed | `docs/pi-setup.md` (the spike preparation guide) is deleted, with every reference to it (M0-54). |
| D-152 | Project copies | After wave G merges, the claude.ai project copies of the three masters are replaced with the files on `main`. |
| D-153 | M1 milestone | GitHub milestone **`M1 — Player core`**, **no due date**. Implemented by **Claude Code** (as D-54). |
| D-154 | M1 exit | All M1 items closed **and an exit run on tag `v0.2.0`** on the Pi and the VM, like D-146. On the Pi it also checks sound on the Bravia (D-209, D-222), Blender HLS playing (D-210), hostname `egsob` (D-207), live items moving on after 5 minutes (D-206) and the **player keys** (D-164, D-229); smooth playback is **not** an exit criterion (D-228). The VM runs `vm/smoke.sh` with the D-169 and D-212 checks. The tag goes on **`0844093`** (merge of PR #248, M1's last code), not on a later `main`, because M2 code may merge before the run (D-244). The engineer closes the milestone by hand. |
| D-155 | libmpv packages | Installed by the build, never by hand on the running box (no RPM Fusion; general rule: D-219): **`mpv-libs`** in the package list shared by both images (`os/kiwi/egsob.kiwi`, M1-02), taken from the **patched build of D-217**; **`mpv-devel`** from the **Fedora 44 repositories** in the `gate` job of `ci.yml` and the `aarch64` job of `release.yml`, and in the README Build `dnf` line for fedora-devel (M1-03). |
| D-156 | Rust binding | **`libmpv2` 7.0.1** in `egsob-player`, declared in the crate's own `Cargo.toml` (like `chrono` and `slint` in `egsob-app`). Licence **LGPL-2.1**, usable in this GPL-3.0-only program (D-10). It builds with 1.100.0 (checked by the wave 2 creation prompt, D-127). |
| D-157 | Render risk | libmpv rendering into Slint's FemtoVG context (D-43) is **built on without a dedicated check**; problems are fixed when they show (as D-119). |
| D-158 | Decoding | **Software decoding only in M1** (`hwdec=no`, set in `egsob-player`); revisited in the M9 performance pass. Fedora's kernel has no driver for the Pi 4's H.264 decoder (`bcm2835-codec` is only in the Raspberry Pi kernel), and the decoder is not the limit (D-221). |
| D-159 | Audio | mpv `ao=alsa` to HDMI (D-67); **sound on the Bravia is an M1 acceptance criterion, checked on the Pi** (kept in M1 by D-209). |
| D-160 | Test hook | No command-line playback. On start, egsob shows the placeholder screen for **3 s**, then **auto-plays the first test item**; **N / P** jump to the next / previous item. A failing item shows an **error message on screen** (title + reason); a key moves on. Refined by D-188 (splash until the item starts, error shown 10 s, then the next item), D-205 (repeated failures) and D-206 (live items move on after 5 minutes). M2 wave 2 replaces the auto-play start with the test list (D-250). |
| D-161 | Test list | **`/etc/egsob/test-media.toml`** in the KIWI overlay (both images); changing it means rebuilding the image. Each entry has a **title** shown in the OSD. Format: D-186. |
| D-162 | Test media | (1) H.264 1080p file `https://mirrors.mit.edu/kodi/demo-files/BBB/bbb_sunflower_1080p_30fps_normal.mp4`; (2) HLS live `https://ireplay.tv/test/blender.m3u8`; (3) local file `/srv/egsob-media/bbb_sunflower_1080p_30fps_normal.mp4` (the same file, copied with `scp`); (4) YouTube live of **Euronews em Português, handle `@euronewspt`** (24/7 live confirmed by the engineer). |
| D-163 | Drop folder | **`/srv/egsob-media`, mode 1777**, created by the image with systemd-tmpfiles: any user copies files there without sudo; `egsob` reads them. A re-flash wipes it. |
| D-164 | Keyboard (M1) | **Player keys only**: **Space** play/pause · **Left/Right** −10/+10 s · **Down/Up** −30/+30 s · **N/P** next/previous test item · any key shows the OSD. Key source and rules: D-190, D-191. The Pi keymap crash is gone (D-208). M2 turns the keys into core's actions and adds Enter, Escape and Backspace (D-247, D-248). |
| D-165 | OSD | Shown on any key press and **hidden 3 s** after the last one: play/pause state, seek bar and the title from the test list. **Live streams** (unknown duration): no seek bar, **LIVE** + title; seek keys do nothing. Look and pause icon: D-192. |
| D-166 | Track state | The player API exposes a **read-only list** of audio and subtitle tracks; no UI (the picker stays in M8). |
| D-167 | yt-dlp in M1 | **All of D-49 is implemented in M1** (download, SHA2-256SUMS check, self-test, atomic swap, rollback, boot + daily timer). The Pi uses `yt-dlp_linux_aarch64`; the **VM uses the official x86_64 `yt-dlp_linux`** with the same logic. The self-test resolves the **`@euronewspt` live**. |
| D-168 | YouTube resolve path | **`egsob-resolver` runs yt-dlp**, gets the stream URL and hands it to `egsob-player` (no mpv ytdl hook). Format preference **H.264 ≤1080p**, falling back to the best available; the video and audio may come as two streams (D-231). Command and timeout: D-198. |
| D-169 | Smoke test (M1) | `vm/smoke.sh` adds: the libmpv package is installed; yt-dlp is in `/var/lib/egsob/yt-dlp` and its timer is active; journald shows the first test item playing (M1-16). Checks and lines: D-237. |
| D-170 | M1 order | The player block first (file and HLS end to end), then the yt-dlp block. The Blender HLS stream must play in M1 (D-210). |
| D-171 | M0 exit result | Run on 2026-11-25 (Pi) and 2026-11-26 (VM): tag `v0.1.0` (annotated, tag object `0d1e3d6`) on `301c9ef` (merge of PR #100); `release.yml` run `45601616572` (push of `v0.1.0`, success, newest successful run) gave the `egsob-aarch64` artifact `15016710462` used by `os/build-image.sh Pi`. **Pi** (image `EGSetOpBox.aarch64-0.1.0-0`): placeholder on the Bravia with the tag's hash; Wi-Fi imported as `egsob-wifi` and the file deleted; hostname `egsob`; key-only SSH as `admin`; Ethernet DHCP address 192.168.1.199; `/dev/cec0` owned by `egsob`, mode 0600; no AVC denials; `egsob.service` active. **VM** (built from the `v0.1.0` binary): `vm/smoke.sh` boot, version, service and cec-keys passed, `Failures: 0`; the placeholder shows the tag's hash. The CI and fedora-devel build lines were not noted; no problems reported. Milestone `M0 — Foundations & spikes` closed by the engineer on 2026-11-26 (51 issues). |
| D-172 | yt-dlp RPM | Fedora's `mpv-libs` depends on Fedora's `yt-dlp` package, so the images also contain that RPM. It is **accepted and left unused**: egsob only runs its own copy in `/var/lib/egsob/yt-dlp/` (D-49, D-167). |
| D-173 | Wave 1 (M1) | Order, each after the previous one merges: **M1-01 → M1-02 → M1-03**. All three issues are created at once by one creation prompt in fedora-devel (D-74), which first creates the milestone (D-153). M1-02 is verified on the **VM and the Pi** before merge. |
| D-174 | Player crate API | `egsob-player` exposes `PlayerConfig { video_output, audio_output }` (mpv `vo`/`ao`; `PlayerConfig::tv()` = `libmpv`/`alsa`), `Player::new(&PlayerConfig)` (always `hwdec=no`, D-158), `load(url)`, `set_pause(bool)`, `seek_relative(seconds)` (mpv's default relative seek, to keyframes) and `stop()` (M1-04); then `time_pos()` and `duration()` as `Option<f64>` seconds (`None` when mpv has no value, e.g. live), `is_paused()` and `tracks()` (M1-05). State is **read on demand** with `get_property` (no thread, no events). Errors: a hand-written `PlayerError` enum (`Display` + `std::error::Error`), no new dependency. Playback events: D-187. |
| D-175 | Track list | `Track { id, kind, language, title, selected }`; `kind` is `Audio` or `Subtitle` (video tracks are left out); `language` and `title` are `Option<String>` (D-166). |
| D-176 | Player tests | Integration tests in `crates/egsob-player/tests/` use **real libmpv, headless** (`vo=null`, `ao=null`) and play mpv's **lavfi** test sources (`av://lavfi:testsrc…`, `av://lavfi:sine…`), so no media file is needed; they run in fedora-devel and in the arm64 CI gate. If lavfi is missing there, the creation prompt stops (no fallback). |
| D-177 | Wave 2 (M1) | Order, each after the previous one merges: **M1-17 → M1-04 → M1-05**. All three issues are created at once by one creation prompt in fedora-devel (D-74), which first builds and tests the samples (D-127). Wave 2 touches only `egsob-player` (and `Cargo.lock`): `egsob-app` does not use the player yet, so the images and `vm/smoke.sh` are unchanged. |
| D-178 | Layering | **`egsob-app` depends only on `egsob-core`; the service crates (input, player, addons, resolver, catalog, torrent, subtitles, epg, data, api, widevine, and bluetooth from D-448) never depend on each other or on app; every integration between them goes through `egsob-core`.** The rule covers the workspace's own `egsob-*` crates (normal, dev and build dependencies); external crates are not restricted. `egsob-core` hands `egsob-app` **only its own types**: app never names a service crate's type, and core does not re-export them. |
| D-179 | Layering gate | **`scripts/check-layers.sh`** (Bash) reads `cargo metadata --no-deps` with `jq` and fails on any dependency that breaks D-178. It runs locally with the quality gate and as a step of the CI `gate` job, whose `dnf` line gains `jq` (M1-19). |
| D-180 | Video render path | `egsob-player` draws video with libmpv2's OpenGL render API. libmpv looks up GL functions through **`khronos-egl` 6.0.0** (feature `static`, linked to `libEGL` through `pkg-config`): the EGL instance is the render context's `ctx`, and `eglGetProcAddress` goes through the crate's safe API, so **no `unsafe` is needed anywhere** (O-20 resolved). `VideoRenderer::new(&Player, on_update)` creates the render context; `render(width, height)` draws into framebuffer 0, flipped. Render failures are `PlayerError::Render` (M1-06a0, M1-06a). `report_swap()` tells mpv that a frame went to the display (D-242). |
| D-181 | Core playback facade | `egsob-core` owns **`Playback`** (the box's one player, created once with `PlayerConfig::tv()` and kept for the whole process with `Box::leak`, so the render context can borrow it), **`VideoSurface`** (`draw(width, height)`) and an opaque **`CoreError`** (`Display` + `source()`, no public variants). `Playback` is `Copy` (M1-06b). |
| D-182 | Video in the app | `egsob-app` draws the video **under** the Slint scene with a rendering notifier: `RenderingSetup` creates the `VideoSurface` when the renderer is OpenGL, `BeforeRendering` draws it at the window's size, `AfterRendering` reports the swap to mpv (D-242), `RenderingTeardown` drops it; mpv's update callback asks for a redraw through `upgrade_in_event_loop`. In wave 3a nothing plays and the placeholder stays opaque. If the player or the surface cannot be created, the placeholder keeps running and **an error line goes to the log (stderr, so journald; through `tracing` from M3, D-268)** (M1-06c). |
| D-183 | Waves 3a and 3b | Wave 3 is split, so **M1 has 6 waves**. Wave 3a, each after the previous one merges: **M1-18 → M1-19 → M1-06a0 → M1-06a → M1-06b → M1-06c**, created at once by one creation prompt in fedora-devel (D-74) that first builds the samples (D-127). Wave 3b: a docs issue, M1-07 and M1-08 (split into core and app parts when drafted). M1-06c is verified on the **VM and the Pi**. |
| D-184 | mpv Lua scripts off | `Player::new` sets the **11 mpv options that load mpv's built-in Lua scripts** (`load-scripts`, `ytdl`, `osc`, `load-stats-overlay`, `load-console`, `load-osd-console`, `load-auto-profiles`, `load-select`, `load-commands`, `load-positioning`, `load-context-menu`) to `no`: `libinput` loads Lua 5.4 into the same process, its symbols clash with mpv's Lua 5.1 and the script threads segfaulted, so `egsob` restarted in a loop. The CI `gate` job reruns the `egsob-player` and `egsob-core` tests with `LD_PRELOAD=/usr/lib64/liblua-5.4.so`. yt-dlp stays the resolver's job (D-168). Found on the VM and the Pi after M1-06c; fixed by M1-20 (#125). |
| D-185 | Two-GPU VM hosts | `docs/vm-libvirt.md` explains, as plain `virt-install` options, how to pin the VM's OpenGL to one host render node (`gl.rendernode=` in `--graphics`) and how to make QEMU load only Mesa's EGL (`__EGL_VENDOR_LIBRARY_FILENAMES` through `--qemu-commandline`) on hosts with two GPUs (M1-22). The engineer's own helper scripts are not part of the repository, its docs or its code. |
| D-186 | Test list format | `/etc/egsob/test-media.toml` (overlay `os/kiwi/root/etc/egsob/test-media.toml`) holds `[[item]]` tables with **`title`** and exactly one of **`url`** (a file path, or an HTTP or HLS URL) and **`youtube`** (a channel handle, D-233); unknown fields are rejected. Order: the H.264 file URL, the HLS live stream, the local file, the YouTube live (D-162). `/srv/egsob-media` (mode 1777) is created by `os/kiwi/root/usr/lib/tmpfiles.d/egsob-media.conf` (M1-07). `egsob-core` reads the list with **`serde` + `toml`** into its own `TestItem` and rejects an empty list (M1-08a). O-21 resolved. |
| D-187 | Playback events | Amends D-174: **`Player::next_event()`** polls mpv without waiting (`wait_event(0)`) and returns `Started` (file loaded), `Ended` (normal end of file) or `Failed(PlayerError::Playback)` carrying libmpv's message; other events, and the end of an item replaced by `load`, are skipped (M1-08p). `egsob-core` adds `Playback::load(url)` and `Playback::next_event()` with its own `PlaybackEvent` (M1-08b). |
| D-188 | Auto-play in the app | The state machine lives in **`egsob-app`** (`autoplay.rs`, unit-tested with fake time); a **250 ms** Slint timer polls core and shows one of three screens: **splash** (the placeholder: at least 3 s at start, and whenever an item is loading, until mpv reports it started), **video** (window transparent over the video) and **error** (centred on black: the item's title large and white, the reason smaller and grey) for **10 s** from the item's first failure, then the next item (repeats are ignored and the player is stopped, D-205); a live item moves on after **5 minutes** (D-206; removed in M2 wave 2, D-253). An item that ends normally is followed by the next one; after the last comes the first; failing items keep cycling. If the test list cannot be read, the error screen stays with the reason (M1-08c1 screens, M1-08c2 logic). Failures are also logged (D-268). The splash and the error screen: D-406. A protected channel that stops: D-409. |
| D-189 | Wave 3b (M1) | Order, each after the previous one merges: **M1-21 → M1-22 → M1-07 → M1-08p → M1-08a → M1-08b → M1-08c1 → M1-08c2**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the samples (D-127). M1-07 and M1-08c2 are verified on the **VM and the Pi** (Pi builds through `release.yml` on the branch, then again on `main` after merge). |
| D-190 | Key source | Keys come from **Slint's key events** (the LinuxKMS backend reads the keyboard through libinput): a `FocusScope` in `ui/placeholder.slint` maps them to an exported enum (`PlayerAction` in M1, **`KeyAction`** from M2-07) and calls the `action` callback in `egsob-app`, which turns it into core's `Action` (D-247, D-248). `egsob-input` reads the TV remote over CEC from M2 (D-246). O-18 resolved (M1-11). |
| D-191 | Key rules | **N/P** (either case), and from M2 the remote's channel up/down (D-248), work on every screen: splash, video and error (on the error screen they are the keys that move on, D-160; the 10 s timeout stays). **Space** pauses and resumes the video, live streams included. The seek keys work only on the video of an item with a duration (D-165). Any key on the video shows the OSD; other keys on the splash and error screens do nothing (M1-11, M1-09b, M1-10). |
| D-192 | OSD look | A **semi-transparent dark bar at the bottom**: the title on top; below it the play/pause icon, the seek bar and **`position / duration`** (`m:ss`, or `h:mm:ss` when an hour or more). Live streams show **LIVE** instead of the bar and times. While paused and the OSD is hidden, a **large pause icon in the centre** shows. The OSD is `ui/osd.slint` (M1-09a), filled by `egsob-app`'s `osd.rs` every 250 ms tick (M1-09b). Its look changed by D-405. |
| D-193 | Core controls | `Playback` adds `set_pause`, `is_paused`, `seek_relative`, `position()` and `duration()` (`Option<f64>` seconds), passing through to the player (M1-24). |
| D-194 | Wave 4 (M1) | Order, each after the previous one merges: **M1-23 → M1-24 → M1-11 → M1-09a → M1-09b → M1-10**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the samples (D-127). M1-11, M1-09b and M1-10 are verified on the **VM** (keys through virt-manager's console) **and the Pi** (USB keyboard; Pi builds through `release.yml` on the branch, then again on `main` after merge). |
| D-195 | JavaScript runtime | yt-dlp needs an external JavaScript runtime for YouTube since 2025.11.12. The box uses **Deno, managed like yt-dlp**: the official `deno-aarch64-unknown-linux-gnu.zip` (Pi) or `deno-x86_64-unknown-linux-gnu.zip` (VM) from Deno's latest GitHub release, checked against its `.zip.sha256sum`, unpacked to `/var/lib/egsob/deno/deno`, self-tested with `deno --version` and swapped in like yt-dlp; yt-dlp always runs with `--js-runtimes deno:/var/lib/egsob/deno/deno`. |
| D-196 | Tool updater | **`egsob --update-tools`** updates deno, then yt-dlp (Pi: `yt-dlp_linux_aarch64`, VM: `yt-dlp_linux`, from yt-dlp's latest GitHub release, checked against `SHA2-256SUMS`). `egsob-tools-update.service` (oneshot, user `egsob`, after `network-online.target`) runs it; `egsob-tools-update.timer` starts it `OnBootSec=2min` and `OnUnitActiveSec=24h`; enabled in both images. A tool is downloaded only when the published SHA-256 differs from the installed one (deno: the hash of its verified zip, kept in `deno.zip.sha256`). Each download has a **300 s** timeout. Offline or failed: the run exits with an error, the existing copies stay, and the next daily run tries again. O-22 resolved. The service has its own `StateDirectory=egsob` (D-226). The images ship a first copy of both tools (D-281). |
| D-197 | Self-test and rollback | A new copy is tested before it is swapped in: deno with `--version`; yt-dlp with `--version` and a resolve of the `@euronewspt` live (D-198). A new copy that fails verification or the self-test is **never swapped in**; the current copy stays. The swap renames the current copy to `<name>.previous` (replacing the older one) and the new one into place, in the same directory. On the **first install** (no current copy), yt-dlp needs only `--version`: a failed resolve is logged as a warning and the copy is installed. Amends D-49's "automatic rollback". |
| D-198 | Live resolve | `egsob-resolver` resolves a YouTube handle with `yt-dlp --ignore-config --js-runtimes deno:<deno> -f "bv*[vcodec^=avc1][height<=1080]+ba/b[vcodec^=avc1][height<=1080]/bv*+ba/b" -g https://www.youtube.com/<handle>/live` (format: D-231) and takes the first output line as the video URL and the next one, if any, as the separate audio URL; each yt-dlp run has a **30 s** timeout. Used by the self-test (wave 5) and at play time (wave 7, D-234). |
| D-199 | HTTP, hashes, zip | `egsob-resolver` uses **`ureq`** (blocking HTTP with rustls), **`sha2`** and **`zip`** (deflate only); versions are set in its `Cargo.toml` and checked by the creation prompt (D-127). `egsob-core` hands the app only its own report type (D-178). |
| D-200 | Wave 5 | Wave 5, each after the previous one merged: **M1-25 → M1-12 → M1-26 → M1-15 → M1-13a → M1-13b → M1-13c → M1-27 → M1-28 → M1-14** (M1-13 split in three for the LOC cap), created at once by one creation prompt in fedora-devel (D-74) that first built and tested the samples (D-127); M1-14 was verified on the **VM and the Pi**. The rest of M1 (former wave 6): D-214. |
| D-201 | Board RAM | The Pi 4B has **2 GB RAM**, not 4 GB: the kernel sees 2019332K, 1803 MiB is usable, the CMA pool is 256 MiB and `config.txt` sets `gpu_mem=16` (Pi run of 2026-12-01). D-01 is corrected. |
| D-202 | Display mode | `egsob.service` sets **`Environment=SLINT_DRM_MODE=1920x1080@60`** (overlay, both images); the Bravia upscales. In the VM image, `config.sh` adds the drop-in `/usr/lib/systemd/system/egsob.service.d/50-egsob-vm-mode.conf` with **`SLINT_DRM_MODE=1920x1080`** (no refresh rate), because Slint stops with "Requested DRM mode … is not available" when the exact mode is missing. At 4K (Slint's default, the TV's preferred mode) playback stuttered badly; at 1080p60 it is better but still stutters (M1-30). |
| D-203 | mpv messages | mpv writes its own messages to **stderr** (journal tag `egsob`): `Player::new` sets `terminal=yes`, `input-terminal=no` (mpv never reads tty1), `quiet=yes` (no status line), `msg-color=no`, `msg-module=yes` and **`msg-level=all=<level>`**. The level comes from **`EGSOB_MPV_LOG`**, read by `egsob-core` when the player starts; unset means **`warn`**; any other value is passed to mpv as it is (mpv's levels: `no`, `fatal`, `error`, `warn`, `info`, `status`, `v`, `debug`, `trace`), and an unknown one makes libmpv refuse to start, so video is disabled with a line on stderr. A higher level is set with a systemd drop-in. libmpv2 7.0.1 has no safe call for libmpv's log events, so this path needs no `unsafe` (D-180). Permanent; moves to tracing in M3 (M1-32, M1-34). Changed by D-426. |
| D-204 | Frame statistics | While the video shows, `egsob-app` writes **every 10 s** `egsob: frames: <title>: decoder-dropped <n>, vo-dropped <n>, fps <f>` and, when the video stops showing (end, failure, N/P, live timeout), **one summary** `egsob: frames summary: <title>: played <s> s, decoder-dropped <n>, vo-dropped <n>`. The counts come from mpv's `decoder-frame-drop-count` and `frame-drop-count`: each line gives the drops of its 10 s, the summary the item's totals, counted from when the video shows; a counter that goes back (new item, seek) counts from 0. `fps` is mpv's `estimated-vf-fps` with two decimals, or `-` when mpv has not measured it. Permanent (M1-33, M1-34, M1-37). |
| D-205 | Repeated failures | On an item's **first failure** `egsob-app` **stops the player** (`Playback::stop`), and failures reported while the error shows are **ignored**: the next item starts exactly 10 s after the first failure. Found on the Pi: the Blender HLS item failed with `Raw(-17)` about 4 times per second, and each failure reset the 10 s timer, so the error screen never moved on (M1-35). |
| D-206 | Live timeout | A **live item** (a stream mpv cannot seek in, D-239) moves on to the next item **5 minutes** after it started, in both images, permanently for the test auto-play; without keys (D-208) the Pi could not get past a live item otherwise (M1-36). Removed in M2 wave 2 (D-253). |
| D-207 | Hostname condition | `egsob-hostname.service` replaces `ConditionFileNotEmpty=!/etc/hostname` with `ExecCondition=/usr/bin/sh -c '! grep -qs "[^[:space:]]" /etc/hostname'`: initial-setup leaves a single newline, which the old condition counted as content, so the static hostname stayed unset and the transient one was `fedora` (Pi run of 2026-12-01). A blank `/etc/hostname` after the first boot has been reported on Fedora since F35; no way to stop it was found, and the os-release `DEFAULT_HOSTNAME` fallback is not used (M1-31). |
| D-208 | Keyboard | On 2026-11-30 every key press on the Pi crashed `egsob` (exit 101): xkbcommon could not read `rules/evdev` in `/usr/share/xkeyboard-config-2`, and Slint (`i-slint-backend-linuxkms` 1.19.0) panicked with "Error compiling keymap". With the patched `mpv-libs` (D-217) keys no longer crash it (Pi, 2026-12-07); the likely cause was the fence leak (D-215) using up egsob's open files (inference, D-221). The M1 exit run checks the player keys on the Pi (D-229). |
| D-209 | Sound in M1 | Sound on the Bravia stays an M1 exit criterion (D-159). Cause and fix: D-222. |
| D-210 | HLS in M1 | The Blender HLS stream (D-162 #2) must play in M1. Since the patched `mpv-libs` (D-217) it plays on the VM (2026-12-06) and the Pi (2026-12-09); the earlier `Raw(-17)` was not seen again (D-221). |
| D-211 | Smooth playback | Not an M1 exit criterion (D-228). The frame-statistics lines (D-204) stay, and the engineer reports what the TV shows at the exit run. |
| D-212 | Smoke check (M1-16) | Besides D-169, `vm/smoke.sh` checks that the journal shows `Rendering at 1920x1080` (wave 7). |
| D-213 | Player and core additions | `PlayerConfig` gains **`log_level`** (`tv()`: `warn`) and `Player::new` sets the D-203 options (M1-32). `egsob-player` adds **`FrameStats { decoder_dropped, output_dropped, fps }`** (`i64`, `i64`, `Option<f64>`) and **`Player::frame_stats()`**, `None` when no video plays (M1-33). `egsob-core` reads `EGSOB_MPV_LOG` in `Playback::start`, and adds **`Playback::stop()`** and **`Playback::frame_stats()`** with its own `FrameStats` (D-178) (M1-34). |
| D-214 | Waves 6a, 6b and 7 | The rest of M1 is split in three waves, so **M1 has 9 waves**. **Wave 6a** (measure and quick fixes), each after the previous one merges: **M1-29 → M1-30 → M1-31 → M1-32 → M1-33 → M1-34 → M1-35 → M1-36 → M1-37**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the samples (D-127); each issue that changes the box is checked on the **VM** before merge, and the Pi is checked once after M1-37 merges, which also gives the logs for wave 6b. **Wave 6b**: the fixes for the stutter, the HLS `Raw(-17)` and the missing sound, planned from those logs. **Wave 7**: YouTube items through core and the app, the `@euronewspt` test-list entry, the `egsob: playing: <title>` line and the smoke checks (M1-16, D-169, D-212). |
| D-215 | mpv fence leak | Video froze about 35 s after it started (VM, 2026-12-06): **mpv 0.41.0's render API leaks one GL sync object per frame** (`ra_gl_ctx_submit_frame` calls `glFenceSync`; only `ra_gl_ctx_swap_buffers` deletes them, and libmpv never calls it). On virgl each one holds a `sync_file`, so egsob reaches its 1024 open files and Mesa logs `got error from kernel - expect bad rendering 24`. Upstream mpv issue **#17217**, fixed by commit **`f74adc4243`** (mpv 0.42.0); every Fedora release ships 0.41.0 without it. The wave 5 binary leaks the same way and the output mode does not change it, so no egsob change caused it. The Pi probably leaks the same way (checked at the wave 6a Pi run). |
| D-216 | Open-file stopgap | Until D-217 is in the images, `egsob.service` sets **`LimitNOFILE=524288`** (about 4.8 h of playback at 30 fps before the freeze); M1-41 removes it (M1-39). |
| D-217 | Patched mpv-libs | `.github/workflows/mpv.yml` (manual dispatch) builds Fedora 44's `mpv` source RPM with the upstream patch `f74adc4243` in a `fedora:44` container, on `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64), and uploads the `mpv-libs` RPMs to the GitHub release **`mpv-<version>-<release>.egsob<n>`** (M1-40). `os/build-image.sh` downloads the RPM for the image's architecture into a local directory that `egsob.kiwi` uses as an `rpm-md` repository (metadata by `createrepo_c`; KIWI has no `rpm-dir` type) with a higher priority than Fedora's, so the images install the patched `mpv-libs` (M1-41). It is dropped when Fedora ships mpv 0.42 or the patch. |
| D-218 | Fence-leak fix order | After M1-37 merges, each after the previous one merges: **M1-38 → M1-39 → M1-40 → M1-41**, drafted just in time (M1-40 and M1-41 after M1-39 merges). The wave 6a Pi run (D-214) can start once M1-39 merges. |
| D-219 | No dnf on the box | The engineer never runs `dnf` to install a package on the **Pi** or on the **VMs** (`egsob` and `egsob-pi`, D-142): **every package the box needs, diagnostic tools included, is shipped in the images** (`os/kiwi/egsob.kiwi`, both profiles unless a profile is named). Issues, runbooks, AC and check steps never tell the engineer to install a package on the box. Read-only `dnf` queries are not covered. `dnf` on the image host (laptop) and on fedora-devel stays allowed (README Build, `docs/vm-libvirt*.md`). Generalises D-155. |
| D-220 | D-219 commit | D-219 was committed **straight to `main`** from a cloud planning session on 2026-12-06, with no issue and no PR, as the engineer asked, and with no attribution (D-73). **One-off**; D-74 otherwise stands. |
| D-221 | Wave 6a Pi run | 2026-12-09, image from `cff0255` with `mpv-libs-0.41.0-5.fc44.egsob1`: no `sync_file` leak (D-215 fixed on the Pi); Blender HLS plays; no "cannot access file" or `Raw(-17)` line (likely side effects of the fd exhaustion, inference); hostname `egsob`. Frames: `decoder-dropped 0` on every line, `vo-dropped` about 11 % (HLS, 24 fps) and 18 % (BBB, 30 fps). The cause is the **v3d GPU**: egsob keeps its render engine about 60 % busy, with CPU about 20 % of the 4 cores. mpv CLI on the Pi, same URL, 40 s: defaults → GPU 64–75 % busy, 208 frames dropped; `profile=fast` → GPU 21–22 %, 0 dropped. Audio underruns every 3–10 s, probably from the same stalls. The Pi has no RTC: chrony steps the clock at about 26 s, and journal times before that are wrong. BBB over HTTP stopped after 22 s with nothing logged (O-27). |
| D-222 | Sound | Cause (VM 2026-12-06, Pi 2026-12-09): `pipewire-alsa` makes PipeWire ALSA's default (`99-pipewire-default.conf` in `/etc/alsa/conf.d`), and egsob's logind session has class `user-light`, so `user@985` and PipeWire never run for it (`Playback open error: Host is down`). Fix: `config.sh` writes **`/etc/asound.conf`** per profile; alsa-lib reads it after `/etc/alsa/conf.d`, so `pcm.!default` replaces that default. **Pi:** `pcm.!default "hdmi:CARD=vc4hdmi0,DEV=0"` and `ctl.!default { type hw card vc4hdmi0 }` (the TV on HDMI 0, by card name, since card numbers change between boots; `hdmi:` converts to the IEC958 frames vc4-hdmi needs). **VM:** `pcm.!default { type plug slave.pcm "hw:0,0" }` and `ctl.!default { type hw card 0 }` (its only card). Both were checked as `~egsob/.asoundrc`. egsob reaches `/dev/snd/*` through logind's seat0 ACL; no `audio` group (M1-44). |
| D-223 | No pipewire-alsa | `egsob.kiwi` ignores **`pipewire-alsa`** in both images (`<ignore>` in the shared package list) (M1-45). |
| D-224 | alsa-utils | **`alsa-utils`** (`aplay`, `speaker-test`) is in the package list shared by both images, permanently (D-219) (M1-43). |
| D-225 | No dnf timer | `config.sh` **masks `dnf-makecache.timer`** in both images, since nothing is installed with `dnf` on the box (D-219) (M1-46). |
| D-226 | Tool updater directory | On the Pi (2026-12-07) `egsob-tools-update.service` failed with `/var/lib/egsob/deno: Permission denied` when it ran before `egsob.service` had created `/var/lib/egsob`. The unit gets **`StateDirectory=egsob`**, as `egsob.service` has (M1-47). |
| D-227 | Cisco OpenH264 repository | `fedora-cisco-openh264` stays enabled. egsob does not add it: Fedora's `fedora-repos` enables it by default since Fedora 33. It matters only at image build time (D-219). Checked on the VM: no installed package comes from it. |
| D-228 | Smooth playback | Amends D-211: smooth playback is **not** an M1 exit criterion; O-24 is closed. `egsob-player` sets **`profile=fast`** as its first init option, so the options after it override the profile (M1-48); the TV still stutters with it (D-240). Follow-ups: D-241 and D-242. Capping Slint's redraws at the video frame rate (`crates/egsob-app/src/video.rs`) is drafted only if frames are still dropped after them. Audio is clean (D-240), so mpv's `audio-buffer` stays at its default. |
| D-229 | Keys at the M1 exit | Amends D-208: the M1 exit run checks the **player keys** of D-164 on the Pi. |
| D-230 | Wave 6b | Order, each after the previous one merges: **M1-42 → M1-43 → M1-44 → M1-45 → M1-46 → M1-47 → M1-48**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the sample (D-127). Each issue that changes the box is checked on the **VM** before merge. The Pi checks of this wave (sound on the TV, the player keys, `aplay -L`, frame lines, the BBB stop of O-27) move to the single Pi run after wave 7 (D-238). The hostname preset error (O-28) is drafted just in time once its line is known. |
| D-231 | Live format | Amends D-168 and D-198. Since 2026-12 YouTube serves the `@euronewspt` live only as **separate** video-only (`avc1`, up to 720p) and audio-only HLS streams, so the single-stream format `b…/b` fails with `Requested format is not available` (VM tools update and `yt-dlp -F`, 2026-12-09). The format is **`bv*[vcodec^=avc1][height<=1080]+ba/b[vcodec^=avc1][height<=1080]/bv*+ba/b`**: `-g` prints the video URL, then the audio URL when they are separate. `resolve_live` returns **`LiveStream { video, audio: Option<String> }`**; the yt-dlp self-test (D-197) passes when a video URL comes back (M1-51). |
| D-232 | External audio | `egsob-player` adds **`Player::load_with_audio(url, audio)`**: `change-list audio-files clr ""`, then `change-list audio-files append <audio>` when given, then `loadfile <url>`; each argument goes to libmpv as is, so URLs with `:` and `,` stay whole. `load(url)` is `load_with_audio(url, None)`, so a previous item's audio is never kept. Checked with mpv 0.41.0 on the live (2026-12-09): two tracks, the audio external, A/V sync about 0 (M1-52). |
| D-233 | YouTube test item | A test-list `[[item]]` has `title` and **exactly one of `url` and `youtube`** (a channel handle); both or neither are rejected (`test item "<title>": give exactly one of url and youtube`). `egsob-core`'s `TestItem` becomes **`{ title, source: TestSource }`** with **`TestSource::Url(String)`** and **`TestSource::YouTube(String)`**; auto-play hands the app the source to load. The fourth item is `title = "Euronews em Português (YouTube live)"`, `youtube = "@euronewspt"` (M1-53, M1-59). |
| D-234 | Background resolve | `egsob-core` adds **`LiveResolve::start(handle)`**: one `std::thread` runs yt-dlp and deno from `/var/lib/egsob` (30 s limit, D-198) and sends the result over a channel; **`poll()`** returns `Option<Result<Stream, CoreError>>` without waiting; dropping it abandons the result. `Stream { video, audio }` is core's own type (D-178) and **`Playback::load_stream(&Stream)`** plays it. A missing yt-dlp fails with `yt-dlp is not installed yet`. The stream is resolved each time the item plays and never stored (D-18) (M1-54). |
| D-235 | YouTube in the app | `egsob-app`'s **`Loader`** loads a URL item at once; for a YouTube item it stops the current item and starts a `LiveResolve`, then the 250 ms tick polls it and loads the stream. The splash shows while it resolves; a failed resolve or load shows the error screen with the reason (D-188, D-205); N/P during a resolve drop it (M1-55). |
| D-236 | Playing line | When an item starts (D-187 `Started`), `egsob-app` writes **`egsob: playing: <title>`** to stderr (journal tag `egsob`), through `tracing` at info from M3 (D-268) (M1-50). |
| D-237 | Smoke checks | `vm/smoke.sh` adds: **`mpv-libs`** is installed (`rpm -q`); **`egsob-tools-update.timer`** is active and **`/var/lib/egsob/yt-dlp/yt-dlp`** appears within 300 s (the first update runs at `OnBootSec=2min`); and within 180 s the journal lines tagged `egsob` (`journalctl -t egsob`: egsob runs in its logind session, not in the unit) show **`egsob: playing: Big Buck Bunny (H.264 1080p file)`** and **`Rendering at 1920x1080`** (D-212). Each check prints `PASS`/`FAIL` like the others (M1-16). |
| D-238 | Wave 7 | Order, each after the previous one merges: **M1-49 → M1-50 → M1-51 → M1-52 → M1-53 → M1-54 → M1-55 → M1-56 → M1-57 → M1-58 → M1-59 → M1-16**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the samples (D-127). M1-53 crosses `egsob-core` and `egsob-app`, with 6 files in Where, under a recorded waiver (§8). Each issue that changes the box is checked on the **VM** before merge. **One Pi run after M1-16** replaces the wave 6b Pi run: D-230's list plus the YouTube live with sound and the 5-minute move-on of both live items. D-228's follow-ups and the hostname item (O-28) are drafted after it; then the M1 exit run (D-154). O-23 resolved. Pi run result: D-240; the follow-ups became wave 8 (D-243). |
| D-239 | Live detection | Amends D-206. mpv 0.41 gives live HLS streams a **duration** that grows while they play (Blender HLS and the YouTube live, 2026-12-09), so "no duration" never meant live: on the VM the Blender item played past its 5 minutes. A **live item is one mpv cannot seek in**: `Player::is_live()` is `seekable` = `false` (`false` while nothing is loaded or mpv does not know yet; the BBB file and lavfi sources are seekable) (M1-56), passed through by `Playback::is_live()` (M1-57); the app uses it for the 5-minute move-on, the OSD's LIVE and the seek keys (M1-58). |
| D-240 | Wave 7 Pi run | 2026-12-10, image built after wave 7 merged (engineer, on the Bravia; no journal lines kept): the Euronews YouTube live plays with sound; sound on the TV; the player keys work; Blender HLS plays; BBB over HTTP plays past 22 s (O-27 not reproduced); both live items move on after 5 minutes; audio is clean (no underruns). The video **still stutters** with `profile=fast` (D-228). The hostname (O-28) was not checked. |
| D-241 | No render wait | Without `MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME = 0`, `mpv_render_context_render` waits up to **`video-timing-offset`** (0.050 s by default) for each frame's display time. egsob calls it on Slint's UI thread in `BeforeRendering` (D-182), so the scene, the GPU work and the page flip start late (inference from mpv's `render.h`; not measured on the Pi). `libmpv2` 7.0.1's `render()` cannot pass that parameter, so `egsob-player` sets the init option **`video-timing-offset=0`** right after `profile=fast`, as `render.h` advises (M1-61). |
| D-242 | Swap report | egsob tells mpv when each frame goes to the display, through `mpv_render_context_report_swap`: **`VideoRenderer::report_swap()`** (M1-62), passed through by **`VideoSurface::report_swap()`** (M1-63); `egsob-app` calls it on **every** Slint `AfterRendering` while a video surface exists (M1-64). Slint 1.19 has no hook after the buffer swap; `AfterRendering` comes just before it, for every frame the window presents, so the reports stay regular, as `render.h` requires. If the Pi plays worse with it, M1-64 is reverted. |
| D-243 | Wave 8 | Order, each after the previous one merges: **M1-60 → M1-61 → M1-62 → M1-63 → M1-64**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the samples (D-127). Each issue that changes the box (M1-61, M1-64) is checked on the **VM**; for this wave the engineer runs those checks after the merges. Then **one Pi run**: the frame lines of D-204 are **kept** (`journalctl -t egsob -b`) and compared with D-221 (11 % HLS, 18 % BBB), and the TV is watched for stutter. The hostname item (O-28) and the D-228 redraw cap, if needed, are drafted after it; then the M1 exit run (D-154). |
| D-244 | M2 milestone | GitHub milestone **`M2 — Input`**, **no due date**. Implemented by **Claude Code**: subagents implement each issue and Claude merges it on green CI; the engineer runs the VM and Pi checks after the merges. Planned on 2026-12-12 and built while the M1 Pi run and exit run (D-154) are pending; an M1 fix goes first when they collide. M2-01 is merged when the wave is created. |
| D-245 | M2 exit | All M2 items closed **and an exit run on tag `v0.3.0`** on the Pi and the VM, like D-146 and D-154. **Pi**, with the Bravia remote: the test list (focus, OK plays, Back returns), play/pause, seek and channel up/down on the video, TV standby pauses, starting `egsob` switches the TV to its input; an item picked with the mouse. **VM**: `vm/smoke.sh` with the D-252 check. The engineer closes the milestone by hand. |
| D-246 | CEC adapter | `egsob-input` uses **`cec_linux` 0.2.2** (MIT, feature `poll`; it brings `nix` 0.28 next to the workspace's `nix` 0.31) and no `unsafe` of its own. **`Cec::open(path)`** opens the adapter as initiator (`Send`) and follower (`All`), clears any logical address left from an earlier run and claims **one playback logical address**: CEC 1.4, no vendor ID, OSD name **`EGSetOpBox`**, no RC passthrough; the kernel answers the core CEC messages (physical address, OSD name, version). **`Cec::next()`** waits (poll) for the next **`CecInput`**: `Key(code)` for `User Control Pressed` (also repeated while a key is held; `User Control Released` is ignored), `Standby`, or `Claimed { physical, logical }` / `Unclaimed` from the adapter's state-change events (M2-02, M2-03). The adapter is **`$EGSOB_CEC_DEVICE`**, default **`/dev/cec0`** (D-124); if it cannot be opened or read, egsob writes `egsob: cec: <error>; no remote` to stderr and runs without the remote (M2-06). |
| D-247 | Action bus | `egsob-core` owns **`Action`**: Up, Down, Left, Right, Ok, Back, PlayPause, Play, Pause, Stop, FastForward, Rewind, ChannelUp, ChannelDown and Digit(0–9); it is the only input type `egsob-app` sees (D-178) (M2-05). **Keyboard**: the Slint `KeyAction` becomes an `Action` in the app (M2-07). **Remote**: `Remote::start(notify)` runs a thread that reads the adapter, turns keys into actions and queues `RemoteEvent::Action` or `RemoteEvent::Standby`, calling `notify` after each one (M2-06); the app's `notify` invokes the window's `remote` callback on the Slint event loop (`upgrade_in_event_loop`), which takes the events with `try_next()` (M2-08). The remote starts with the UI, even when the player does not. **Mouse**: D-251. |
| D-248 | Key map | **Keyboard**: arrows; **Enter** = Ok; **Escape** or **Backspace** = Back; **Space** = PlayPause; **N/P** = ChannelUp/ChannelDown. **CEC** user control codes: Select `0x00` = Ok; Up `0x01`, Down `0x02`, Left `0x03`, Right `0x04`; Exit `0x0D` = Back; Numbers `0x20`–`0x29` = Digit 0–9; Channel up `0x30`, Channel down `0x31`; Play `0x44`, Stop `0x45`, Pause `0x46`, Rewind `0x48`, Fast forward `0x49`; other codes have no action (D-255). **On the video**: Left/Right −10/+10 s and Down/Up −30/+30 s (D-164), Rewind/FastForward −30/+30 s, only in an item with a duration that is not live (D-165, D-239); Ok and PlayPause toggle the pause, Play and Pause set it; any key shows the OSD. Off the list, **ChannelUp/ChannelDown** = next/previous item and **Back/Stop** return to the list (D-191, D-250); no key acts on the start splash; digits are unused in M2. **On the list**: Up/Down move the focus by one row, ChannelUp/ChannelDown by one screen (down/up the list), Ok plays the focused item; other actions do nothing. |
| D-249 | TV power | Each time the adapter goes from no logical address to one (at start, and again after the TV is switched on or the cable is replugged), egsob sends **Image View On** to the TV and **Active Source** with its physical address to every device, so the TV switches to the box (M2-04, M2-06). On **Standby** from the TV, egsob **pauses** the player, whatever the screen (M2-08). It does not resume when the TV comes back, and the box never sends Standby. Changed by D-447. |
| D-250 | List screen | Wave 2. Splash (at least 3 s) → a **list of the test-list titles** with item 1 focused. Ok (Enter, a click) plays the focused item; from there auto-play goes on as in M1 (the next item after an end; the error screen for 10 s, then the next item, D-188, D-205). Back or Stop stops playback and returns to the list with that item focused. One vertical list, no wrap; the focused row is highlighted for 10-foot viewing; ChannelUp/ChannelDown move the focus by one screen. Replaces D-160's auto-play start. Back and Stop work on the video, on an item's loading splash and on the error screen; on the list, player reports (the stopped item ending) are ignored and a live resolve still running is dropped. The list redraws at once after a key or a hover, without waiting for the 250 ms tick. egsob writes **`egsob: list shown`** to stderr each time the list appears (D-252). Look: D-257 (M2-13, M2-14). From M6 the box starts on **Home** and the list is **Live TV** (D-327). |
| D-251 | Mouse | Wave 2. Slint 1.19's LinuxKMS backend draws the pointer itself (`fullscreenwindowadapter.rs`: no compositor draws one). Hovering a row focuses it; a left click = Ok, a right click = Back; the pointer hides after **3 s** without movement. On the video a left click toggles the pause and a right click goes back. A click acts like Ok or Back anywhere on the screen. To hide the pointer the app tells the window the pointer left (`WindowEvent::PointerExited`), so the renderer stops drawing it until it moves again; `MouseCursor.none` would only apply at the next mouse event. On the list one `TouchArea` maps the pointer to a row (M2-16). |
| D-252 | Smoke check (M2) | Wave 2. `vm/smoke.sh` sends a vivid CEC **Select** to the logical address egsob claimed (D-254) once the list shows, then waits for `egsob: playing: …` (D-237), so every run proves the CEC path. The CEC key check sends **Down, Up, Left, Right** (no Select), which leaves the focus on item 1; then `check_journal list "egsob: list shown"`, `vivid send select`, and the existing check that the first item plays (M2-17). |
| D-253 | No live timeout | Wave 2 removes the 5-minute move-on of live items (D-206): Back and channel up/down move on (M2-12). |
| D-254 | VM CEC adapter | On the VM (2026-12-12, `cec-ctl`), **`/dev/cec0`** is vivid's HDMI input (`vivid-000-vid-cap0`, the TV side, physical address 0.0.0.0) and **`/dev/cec1`** its HDMI output (`vivid-000-vid-out0`, the box side, 1.0.0.0 once `vivid-cec.sh setup` links them). `config.sh` adds, in the VM image only, the drop-in `/usr/lib/systemd/system/egsob.service.d/50-egsob-vm-cec.conf` with **`EGSOB_CEC_DEVICE=/dev/cec1`**, and a line in `60-egsob-vm-cec.rules` that makes `egsob` the owner of `cec1` (group `wheel` and mode 0660 stay). `vivid-cec.sh setup` no longer claims the box's address: it sets up the TV side and records the logical address egsob claims (M2-09). The smoke test's keys now reach egsob (on the video, Up seeks +30 s and Select toggles the pause). |
| D-255 | Unmapped CEC keys | A CEC key without an action (D-248) writes **`egsob: cec: key 0xNN not mapped`** to stderr (journal tag `egsob`) and does nothing, so the Pi run shows the codes the Bravia sends (M2-06, O-30). |
| D-256 | M2 waves | M2 has **2 waves**. **Wave 1** (CEC and actions), each after the previous one merges: **M2-01 → M2-02 → M2-03 → M2-04 → M2-05 → M2-06 → M2-07 → M2-08 → M2-09**, created at once by one creation prompt in fedora-devel (D-74) that first builds and tests the samples (D-127); M2-01 merges on 2026-12-12, the rest is implemented later (D-244). The VM checks of wave 1 (M2-07, M2-08, M2-09) are run once after M2-09 merges, since the smoke test needs both egsob's claim and the VM adapter; then **one Pi run** with the Bravia remote: keys, standby, the input switch, and the `not mapped` lines kept (O-29, O-30). **Wave 2** (list, focus, mouse, live timeout, smoke check, D-250…D-253) is drafted after wave 1 merges (Issue Master §1). |
| D-257 | List look | The engineer's choice (2026-12-12), in the splash's style: background **`#101010`**; **EGSetOpBox** at the top left and the clock at the top right, white 72 px, 60 px from the top and 80 px from the sides; the titles in one centred column **1200 px** wide, rows 80 px high every 90 px from y 220, white 48 px, long titles elided; the focused row has a **`#2a6ad8`** background with 12 px rounded corners; **8 rows** show and the list scrolls to keep the focus on screen; at the bottom, centred, grey 40 px: the build line (D-126) and the box's address (D-258), separated by ` · `. In `ui/list.slint`, shown by `ui/placeholder.slint` (M2-13). From M11 wave 3: 6 rows, D-395. |
| D-258 | Box address | The engineer wants to see the box's address. `egsob-core`'s **`local_ipv4()`** connects a UDP socket to `192.0.2.1:9` (TEST-NET-1, RFC 5737) and reads the source address the kernel picks for the default route; **no packet is sent**. The list shows **`IP <address>`**, or **`no network`** without a route; the app reads it at start and every **10 s** (M2-11, M2-15). IPv6 is not shown. |
| D-259 | M2 wave 2 | **M2-10 → M2-11 → M2-12 → M2-13 → M2-14 → M2-15 → M2-16 → M2-17**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127), implemented by subagents and merged on green CI (D-244). The VM checks of wave 2 (M2-14, M2-16, M2-17) run once after M2-17 merges; then the M2 exit run (D-245). |
| D-260 | M3 milestone | GitHub milestone **`M3 — Data & settings`**, **no due date**, planned on 2026-12-12 after M2's code merged (M2's VM smoke run green; its Pi run and the M1 and M2 exit runs pending). Same flow as D-244: subagents implement each issue, Claude merges on green CI when the engineer says so, the engineer runs the VM and Pi checks. |
| D-261 | M3 exit | All M3 items closed **and an exit run on tag `v0.4.0`** on the Pi and the VM, like D-146: first boot needs only `c` (D-273); the settings screen is reached from the list with the remote; a TMDB key typed with the on-screen keyboard and one typed with a USB keyboard survive a restart; changing the log level changes the journal at once; `vm/smoke.sh` with the D-271 check. The engineer closes the milestone by hand. |
| D-262 | SQLite | **`rusqlite` 0.44** without `bundled`: `libsqlite3-sys` links Fedora's **`sqlite-libs`** (3.51.2 in Fedora 44) through pkg-config. CI and `release.yml` install **`sqlite-devel`**, both images list **`sqlite-libs`** (`rpm` already pulls it in), the README's build list adds `sqlite-devel`, and fedora-devel needs it once (engineer, D-219 does not apply there) (M3-03). |
| D-263 | Database | `egsob-data`'s **`Database::open(path)`** opens or creates the file with `foreign_keys = ON`, `journal_mode = WAL` and `busy_timeout = 5000`, then its **own migration runner** applies the numbered migrations past the highest version in **`schema_migrations(version, applied_at)`**, each in one transaction; a database with a version past the newest known one is refused (`TooNew`). `Database::open_in_memory()` serves tests. Plain settings are text by key in `settings` (`Settings::get`, `set`, `remove`) (M3-04, M3-05, M3-08). |
| D-264 | Schema 1 | Every §4.4 table, in one migration; times are Unix seconds (UTC). `settings(key PK, value)`; `secrets(name PK, nonce, ciphertext, updated_at)`; `addons(id PK, name, version, enabled DEFAULT 1, installed_at)`; `groups(id PK, name UNIQUE, position)`; `channels(id PK, number UNIQUE, name, group_id → groups ON DELETE SET NULL, favourite DEFAULT 0, addon_id → addons ON DELETE CASCADE, source)`; `epg_programmes(id PK, channel_id → channels ON DELETE CASCADE, start, stop, title, description)` with an index on `(channel_id, start)`; `watch_progress(media_id PK, position_s, duration_s, updated_at)`; `history(id PK, media_id, title, watched_at)`; `remote_tokens(token_hash PK, name, created_at, last_used)`; `schema_migrations`. The engineer approved the M4+ columns as a starting point; later milestones change them only with new migrations (M3-05). |
| D-265 | Key file | **`/var/lib/egsob/secret.key`**: 32 bytes from the OS random source (`getrandom` 0.4), created with `create_new` and mode **0600** by egsob (so owned by `egsob`) when missing; a file of another size is an error and is never overwritten. `SecretKey::load_or_create` tells whether it was there or created; the key is never printed (M3-06). |
| D-266 | Secret store | **XChaCha20-Poly1305** (`chacha20poly1305` 0.11, RustCrypto, MIT/Apache-2.0, default features off but `alloc`): a fresh 24-byte nonce per write, the secret's name as associated data, so a value moved to another name does not decrypt. **`Secrets::get`** gives `NotSet`, `Set(value)` or `Removed`: a value that does not decrypt (key lost on re-flash, D-113) is deleted. Secrets are never logged or shown in full (M3-07). |
| D-267 | Core store | `egsob-core`'s **`Store`** wraps `egsob-data` (D-178): **`Store::open()`** opens `egsob.db` and `secret.key` in the state directory `/var/lib/egsob` (`open_in(dir)` for tests); `schema_version()`, `key_created()`, `setting`, `set_setting`, **`secret_status(name)`** (`NotSet`, or `Set { hint }` with the last 4 characters), `set_secret`, `clear_secret`. A removed secret logs the warning `secret <name> cannot be read; removed`. The app opens the store when the UI starts and logs **`database ready (schema N)`** and, when the key was made, `secret key created`; if it cannot open, it logs **`error: database: <error>`** and runs on without settings (M3-09, M3-11). |
| D-268 | Logging | `egsob-core`'s **`log`** module has `error`, `warn`, `info` and `debug`, each taking the line's text, so callers stay under the complexity limit (the `tracing` macros alone push a function past 15). `egsob-app` installs the subscriber for the whole process (`tracing-subscriber` 0.3, `fmt`, with a `reload` level filter): one line per event on stderr, **`egsob: <message>`**, with **`warning: `** or **`error: `** after `egsob: ` for those levels; no time or target (journald adds them). The level comes from the setting **`log.level`** (`error`, `warn`, `info`, `debug`; default **`info`**, an unknown value is logged and ignored) when the store opens, and can change while egsob runs. Every `eprintln!` of the app and core becomes a log call: errors for a missing test list, the UI and tool updates; warnings for player, video, remote and CEC failures; info for `playing`, `list shown`, frame statistics, tool results and `cec: key 0xNN not mapped` (D-255). The version line stays on stdout. `EGSOB_MPV_LOG` (D-203) stays separate (M3-10…M3-13). Changed by D-425 and D-426. |
| D-269 | Settings screen | Wave 2. The list gets a last row **Settings** (the focus still starts on item 1). Categories on the left: **API keys**, **OpenSubtitles account**, **Logging**, **About**; the category's rows on the right. Up/Down move, Right or OK enters a category, OK edits a row, Back goes up a level and finally to the list; the mouse hovers and clicks as on the list (D-251). API keys: `TMDB API key` and `OpenSubtitles API key`, shown as `not set` or `set (…<last 4>)`, OK edits, a Clear row removes. OpenSubtitles account: `Username` and `Password` (secrets; the password shows as dots, also while typed). Logging: `Log level`, Left/Right or OK cycle error → warn → info → debug, applied at once. About: build line, address (D-258), database `ready (schema N)` or its error, key present or created. Changed by D-373. Changed by D-379 and D-380. Its look: D-400. |
| D-270 | Text entry | Wave 3. One text-entry screen: the field above a **QWERTY on-screen keyboard** (rows `1`–`0`, `q`–`p`, `a`–`l`, `z`–`m`; keys Shift, `-`, `_`, `.`, `@`, Space, Backspace, Clear, Done, Cancel); arrows move, OK types, the remote's digits type digits, Back is Cancel. A **USB keyboard** types into the field (printable characters, Backspace, Enter = Done, Escape = Cancel). Done stores the secret. |
| D-271 | Smoke check (M3) | `vm/smoke.sh` adds **`check_data`** after the service check: the journal has **`egsob: database ready (schema 1)`**, `/var/lib/egsob/secret.key` is mode **600** owned by **`egsob`** (`stat -c '%a %U'`, as admin: the state directory is 0755), and `/var/lib/egsob/egsob.db` exists (`PASS data`) (M3-14). |
| D-272 | M3 waves | **Wave 1** (first boot, data and logging; nothing changes on screen): **M3-01 → M3-02 → … → M3-14**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127). **Wave 2** (settings screen, D-269) and **wave 3** (text entry, D-270) are drafted after the previous wave merges (Issue Master §1). |
| D-273 | First-boot defaults | `os/build-image.sh` writes **`/root/anaconda-ks.cfg`** into the staged image with `timezone Europe/Brussels --utc`, `rootpw --lock` and `user --name=admin --groups=wheel --iscrypted --password=<hash>`; the hash is the first line of **`~/.config/egsob/admin.hash`** on the laptop (a SHA-512 crypt hash made once with `openssl passwd -6`), checked to start with `$6$`; without it the build stops with that command as the hint. `config.sh` makes the file root's, mode 0600, and `/root` 0550. initial-setup reads this kickstart on first boot, so its time and user spokes are complete and **`c`** finishes it; the M3-02 VM check confirms it, and reports what initial-setup shows if it still asks. The hash is never in git; it is in the built image file. README and the VM docs say "press `c`" (M3-02). |
| D-274 | Settings look and wave 2 rows | The engineer's choices (2026-12-12). **Look**, in the list's style (D-257): background `#101010`; **Settings** at the top left and the clock at the top right, white 72 px; the categories in a column **560 px** wide at x 80 (700 px, rows from x 860, from D-290), the focused category's rows from x **720** to 80 px from the right edge, rows 80 px high every 90 px from y 220, white 48 px, the value right-aligned in grey `#9a9a9a`; the focused row has a **`#2a6ad8`** background with 12 px corners, and while the focus is on the rows the open category keeps **`#333333`**; the build line and the address at the bottom as on the list. In `ui/settings.slint`, shown by `ui/placeholder.slint` instead of the list. **Wave 2 rows:** API keys `TMDB API key`, `OpenSubtitles API key` and OpenSubtitles account `Username`, `Password` show their status read-only, `not set` or `set (…<last 4>)` (the password only `set`); OK on them does nothing until wave 3 (D-270). Their secrets are named **`tmdb.api_key`**, **`opensubtitles.api_key`**, **`opensubtitles.username`**, **`opensubtitles.password`**. Logging `Log level`: OK and Right step error → warn → info → debug → error, Left steps back; the level applies at once, is stored in `log.level` and egsob writes **`egsob: warning: log level <name>`**. About: `Version` (the build line; `<version> (<hash>)` from D-280), `Address` (D-258), `Database` (`ready (schema N)` or the open error), `Secret key` (`present`, `created` at this start, or `unavailable` without a database). Without a database the secrets show `unavailable`. Back on the categories returns to the list with **Settings** focused. The screen's rows are read when a key or the mouse changes it, not every tick (M3-17…M3-22). |
| D-275 | M3 wave 2 | **M3-16 → M3-17 → … → M3-22**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127), implemented by subagents and merged on green CI. The VM check (the screen reached with the keyboard and the mouse, the level change in the journal) runs once after M3-22 merges. |
| D-276 | Text-entry look and keys | The engineer's choices (2026-12-12), in the list's style: background `#101010`; the row's name (e.g. `TMDB API key`) at the top left and the clock at the top right, 72 px; the **field** centred, 1200 px wide, 80 px high at y 220, `#2a2a2a` with 12 px corners, white 48 px text ending with a `|` caret (a longer text shows its end); the **keyboard** from y 360, rows 80 px high every 90 px, keys 10 px apart, each row centred: `1`–`0`, `q`–`p`, `a`–`l`, `z`–`m` (keys 100 px wide, 40 px labels) and Shift (160), `-`, `_`, `.`, `@`, Space (320), Backspace (220), Clear, Done, Cancel (160) with 32 px labels; keys `#2a2a2a`, the focused key **`#2a6ad8`**, Shift `#555555` while on; the build line and the address at the bottom. In `ui/entry.slint`. **Keys:** the focus starts on **q**; arrows stop at the edges, and Up/Down go to the key of the next row nearest by position. **Shift** is one-shot (the next letter is a capital, then it turns off; pressed again it turns off; the letters show as capitals while it is on). Done with an **empty field** changes nothing, like Cancel. The field starts empty (stored secrets are never shown) and takes at most **256** characters; the password shows one `•` per character. **USB keyboard:** the arrows move the on-screen focus, Enter is Done, Escape Cancel, Backspace deletes, every other printable key types (so Space, N and P type while the screen shows); other keys do nothing. **Mouse** as on the list (D-251): hovering a key focuses it, a left click is OK, a right click Back (M3-25…M3-30). Its look changed by D-403. |
| D-277 | Secret rows | API keys has four rows: `TMDB API key`, **`Clear TMDB API key`**, `OpenSubtitles API key`, **`Clear OpenSubtitles API key`**; OK on a Clear row removes that key at once (its value column is empty). OpenSubtitles account has no Clear rows. OK on a secret's row opens the text-entry screen, only with a database. egsob writes **`egsob: secret <name> stored`** and **`egsob: secret <name> cleared`** at info, and `egsob: warning: secret <name>: <error>` when it fails; never the value (M3-28, M3-31). |
| D-278 | M3 wave 3 | **M3-23 → M3-24 → … → M3-31**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127), implemented by subagents and merged on green CI. M3-24 first moves the tick helpers out of `screen.rs`, which was near the 300-line limit. The VM check runs once after M3-31 merges; then the M3 exit run on `v0.4.0` (D-261). |
| D-279 | Version 0.4.0 | Before the M3 exit tag, the **workspace version** (`Cargo.toml`) and the **image version** (`os/kiwi/egsob.kiwi`) become **0.4.0**, so `egsob` prints `egsob 0.4.0 (…)` (D-118) and the images are named `EGSetOpBox.<arch>-0.4.0…`; README's status and build example follow. The version goes from 0.1.0 straight to 0.4.0: tags `v0.2.0` and `v0.3.0` (D-154, D-245) were not made yet. Item M3-32. |
| D-280 | Settings values | The M3 VM run of 6930aec (2026-12-13) showed About's `Version` value, the whole build line, drawn over its label. About's **`Version`** row shows **`<version> (<git hash>)`**, e.g. `0.4.0 (6930aec)`; the build time stays in the bottom line. In every settings row the value starts **40 px after the label's text** and is elided (`…`) when it does not fit, so no value covers its label. Item M3-33. |
| D-281 | Tools in the images | The engineer's choice (2026-12-13): the images **ship deno and yt-dlp**, so YouTube items play right after the first boot, also offline, instead of after the first `egsob --update-tools` run (2 min after boot, D-196). `os/build-image.sh` downloads, for the image's architecture, yt-dlp's latest release file and deno's latest zip from their GitHub releases (the files of D-195 and D-196), checks each against its published SHA-256 (`SHA2-256SUMS`, `.zip.sha256sum`) and stops the build on a mismatch; the image has them in **`/usr/lib/egsob/tools/`** (`deno/deno`, `deno/deno.zip.sha256`, `yt-dlp/yt-dlp`, read-only). **`os/kiwi/root/usr/lib/tmpfiles.d/egsob-tools.conf`** copies each to `/var/lib/egsob/` at boot when `/var/lib/egsob/` has no copy yet, owned by `egsob`; egsob runs the copy in `/var/lib/egsob/` (D-195), and the daily update replaces it there as before (D-196, D-197). A re-flash or an emptied `/var/lib/egsob/` starts again from the image's copies. `vm/smoke.sh`'s `yt-dlp` check passes when both copies of both tools are there. The laptop needs `unzip`. Item M3-34. |
| D-282 | M4 milestone | GitHub milestone **`M4 — Add-on system`**, no due date; same flow as M3 (dry run, issues created per wave, subagents implement, Claude merges on green CI, the engineer runs the VM and Pi checks). Wave 1 issues were created after M3 closed (D-293). |
| D-283 | M4 exit | All M4 items closed **and an exit run on tag `v0.5.0`** on the Pi and the VM: Settings → Add-ons lists `test.hls` and `test.resolver`, enabled; both are rows on the list and play; disabling one removes its row and survives a restart; enabling brings it back; `vm/smoke.sh` passes with the D-291 check. The engineer closes the milestone. |
| D-284 | First-party add-ons | The engineer's choice (2026-12-13): all add-ons are first-party for now. They live in the image overlay **`os/kiwi/root/usr/share/egsob/addons/<id>/`** (`manifest.toml`, optional `main.rhai`), so the image has them at **`/usr/share/egsob/addons/<id>/`** (root-owned, read-only) with no change to `os/build-image.sh`; an add-on changes with a new image. **D-16** (the `EGSetOpBox-addons` repository with `index.json`) and **D-48** (sha256 of downloaded packages) are **deferred** until third-party add-ons are wanted; their package format will be **zip**. Epic E4.3 (repository) is removed from M4. Install and remove are not needed: every shipped add-on is installed, and the UI enables or disables it (D-289). The first one, **`test.hls`**, has one channel, `Blender test stream (add-on)`, the Blender HLS test stream (M4-07). |
| D-285 | Manifest (api = 1, final for M4) | `manifest.toml`, add-on API **1**, final for M4 (§4.3). `[addon]`: `id` (only `a-z`, `0-9`, `.`, `-`; equal to its folder's name), `name`, `version` (semantic version), `api` (must be 1), optional `description` and `languages`. One or more **`[[channel]]`**: `name`, exactly one of **`url`** (file path or HTTP/HLS/DASH URL), **`youtube`** (a handle, as D-186/D-233) and **`resolve`** (a function of the script), optional `number` and `group` (kept for M5). **`[script]`** (`entry`, `net_allow`) is required when a channel uses `resolve`. Tables of the other capability kinds (`[[catalog]]`, `[[stream]]`, `[[subtitles]]`, `[[stremio]]`) are accepted, their contents not checked, and ignored until their milestone (the engineer's choice); any other unknown field is rejected. Parsed and checked by `egsob-addons` (`serde`, `toml` 0.9, `semver` 1); a bad manifest's reason names the rule (e.g. `version "1.2" is not a semantic version`). |
| D-286 | Loading | At start core reads every `/usr/share/egsob/addons/<folder>/manifest.toml`, folders sorted by name (files and a missing folder are ignored). A bad one is skipped with **`egsob: error: add-on <folder>: <reason>`**; each good one logs **`egsob: add-on <id> <version> loaded`**, then **`egsob: add-ons ready (<count>)`**. With the database, the `addons` table (D-264) is synced in one transaction: a new add-on is added **enabled**, a known one gets its name and version and keeps its flag, add-ons no longer shipped are removed. |
| D-287 | Rhai runtime | `rhai` **1.27** (MIT/Apache-2.0); a fresh engine per call on a worker thread (like the YouTube resolve, D-168); the script's `resolve` function returns a stream: a URL string or `yt:@handle`. **Limits (always on):** max operations 1,000,000; call depth 32; expression depth 64 (32 in functions); string 1 MiB; array 10,000; map 10,000; **15 s** wall-clock per call; `eval` and `import` disabled. **Host API (D-46, api = 1):** `http_get(url[, headers])`, `http_post(url, body[, headers])` (`ureq` 3: HTTPS only, host must be in `net_allow` (exact names), no redirects, 10 s timeout, response ≤ 2 MiB); `parse_json(text)`; `regex_match`, `regex_captures`, `regex_replace` (`regex` 1.13); `html_select(html, css)` → array of `#{ text, html, attrs }` (`scraper` 0.29, ISC); `log_info`, `log_warn` (journal `egsob: add-on <id>: …`). A failure shows the error screen like a failed item: reason `add-on <id>: <error>`. |
| D-288 | Add-on rows | Each enabled add-on's channels are rows on the list **after the test-list items, before Settings**, titled with the channel's name; OK plays them like a test item (`url` at once, `youtube` through yt-dlp). Without a database every add-on is enabled. Auto-play after an end continues over all rows in order. Until wave 2 runs scripts, a `resolve` channel is skipped with `egsob: warning: add-on <id>: channel "<name>" skipped; scripts are not supported yet`; from wave 2 it resolves at play time. |
| D-289 | Add-ons category | A fifth Settings category **Add-ons** (order: API keys, OpenSubtitles account, **Add-ons**, Logging, About); one row per loaded add-on, its name, value `enabled` / `disabled`; OK, Left or Right toggle it at once (stored in `addons.enabled`, the list updates) and egsob writes **`egsob: add-on <id> enabled|disabled`**. Without a database every add-on is enabled and the rows show `unavailable`. Changed by D-372. Changed by D-380. Its rows changed by D-401 and D-402. |
| D-290 | Category column | The Settings category column becomes **700 px** wide (x 80), the rows start at **x 860** (D-274 otherwise unchanged), so "OpenSubtitles account" fits. |
| D-291 | Smoke check (M4) | `vm/smoke.sh` adds `check_journal addons "egsob: add-ons ready (2)"`. |
| D-292 | M4 waves | Each issue after the previous one merges; waves 2 and 3 are drafted after the previous wave merges (Issue Master §1). **Wave 1 — manifests and list rows: M4-01 → M4-07**. **Wave 2 — Rhai:** engine with limits; host API (HTTP with allowlist, JSON, regex, HTML, log); `resolve` channels at play time; the `test.resolver` add-on with its `stream.json`. **Wave 3 — Add-ons category:** Settings → Add-ons with enable and disable; smoke check. |
| D-293 | M3 exit result | Run on 2026-12-13: tag **`v0.4.0`** (annotated, tag object `bb507e0`) on **`09fc048`** (merge of PR #350, after M3-32…M3-34); `release.yml` run `49088648144` (success, newest successful run) gave `egsob-aarch64`. **VM** (image of `09fc048`): `vm/smoke.sh` passed up to `PASS yt-dlp` in the pasted log, the engineer reported the rest fine; deno and yt-dlp came with the image and a YouTube live played at once. **Pi**: the engineer reported the exit run passed. The M3 milestone was closed on the engineer's request (2026-12-13). M1 and M2 stay open: their exit runs (D-154, D-245) were not made. |
| D-294 | M4 wave 2 details | Within D-287. **`egsob-addons`** runs scripts: `run_resolve(ScriptCall)` (`src/script.rs`, with `src/script/http.rs` and `src/script/text.rs`). New direct dependencies: `rhai` 1.27 (feature `serde`), `ureq` 3, `serde_json` 1, `regex` 1.13, `scraper` 0.29 and `tracing` 0.1; their new transitive crates are MIT, Apache-2.0, ISC, **MPL-2.0** (`cssparser`, `selectors`, `dtoa-short`, `smartstring`) and CC0-1.0 (`tiny-keccak`), all usable in a GPL-3.0 program. A channel's **`resolve` function takes no arguments and returns a string**: `yt:<handle>` for a video channel (resolved with yt-dlp, D-198) or a URL; anything else fails with `<function> returned no string`. `[script] entry` must be a file name in the add-on's folder. `print` and `debug` write nothing; **`log_info` and `log_warn`** write `egsob: add-on <id>: <message>` and `egsob: warning: add-on <id>: <message>`. HTTP: headers as an object map; errors read `http: <url>: <reason>`; a non-2xx status and a **redirect** (`redirects are not followed`) are errors. `regex_captures` returns the first match's groups, the whole match first and `""` for a group that did not take part, `[]` without a match; `html_select` returns `#{ text, html, attrs }`. Core: **`TestSource::Script(AddonScript)`** runs on its own thread through `LiveResolve::start_script`, like a YouTube resolve (D-235); its errors read **`add-on <id>: <function>: <reason>`** on the error screen. The **`test.resolver`** add-on has one channel, **`Blender test stream (script)`**, whose `main.rhai` fetches `os/kiwi/root/usr/share/egsob/addons/test.resolver/stream.json` from the repository's `main` branch on raw.githubusercontent.com and returns its `url`; it plays only once that file is on `main` and the box is online. |
| D-295 | M4 wave 2 | **M4-08 → M4-09 → … → M4-14**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127), implemented by subagents and merged on green CI. M4-12 adds the script thread to core before M4-13 lists the script channels, because the app's loader must handle the new source in the same change (Code Master file limit). |
| D-296 | M4 wave 2 VM result | Run on 2026-12-13 with the image of **`d45f8f6`** (merge of PR #378). The first `vm/smoke.sh` failed `playing` only: the list was used in virt-manager while it ran, so its Select played `Blender test stream (add-on)`; after a restart, untouched, it gave **`Failures: 0`**. The journal had `egsob: add-on test.hls 1.0.0 loaded`, `egsob: add-on test.resolver 1.0.0 loaded`, `egsob: add-ons ready (2)` and `egsob: add-on test.resolver: stream https://ireplay.tv/test/blender.m3u8`. The engineer **did not run** the M4-14 checks "the script row plays" and "the error screen with the network down"; they move to the M4 exit run (D-283). |
| D-297 | M4 wave 3 details | Within D-289. Core keeps the loaded add-ons as **`LoadedAddons`** (`load`, `names`, `channels`; it replaces `addon_channels`) and `Store` gets **`addon_enabled`** and **`set_addon_enabled`**. The app's **Add-ons** category has one row per loaded add-on (its name); with no add-on, Right and OK do not enter it. A toggle changes the stored flag: disabled becomes enabled, anything else (enabled, unknown, unreadable) becomes disabled; it writes `egsob: add-on <id> enabled` or `disabled`, or `egsob: warning: add-on <id>: <reason>` when the database cannot be written; a row that cannot be read shows `unreadable`. **The list follows at once**: the test items stay, the add-ons' channels after them are replaced, and the focus stays on the Settings row. `vm/smoke.sh` runs the D-291 check after `data`. |
| D-298 | M4 wave 3 | **M4-15 → M4-16 → … → M4-19**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127), implemented by subagents and merged on green CI. The settings rows (M4-17) come before the list update (M4-18) because the app is a binary, where an unused function fails the gate (Code Master file limit). |
| D-299 | M4 wave 3 VM result | Run on 2026-12-13 with the image of **`41f3868`** (merge of PR #388): `vm/smoke.sh` gave **`Failures: 0`** with `PASS addons`; the engineer reported the Add-ons settings working. The two wave 2 checks (the script row plays; the error screen with the network down, D-296) are still to be run in the M4 exit run (D-283). |
| D-300 | Version 0.5.0 | Before the M4 exit tag, the **workspace version** (`Cargo.toml`) and the **image version** (`os/kiwi/egsob.kiwi`) become **0.5.0**, as D-279, so `egsob` prints `egsob 0.5.0 (…)` (D-118) and the images are named `EGSetOpBox.<arch>-0.5.0…`; README's status and build example follow. Item M4-20. |
| D-301 | M4 exit result | Run on 2026-12-13: tag **`v0.5.0`** (annotated "M4 exit", tag object `a9cd8d7`) on **`542df28`** (merge of PR #390); `release.yml` run `49126954432` (success) gave `egsob-aarch64`. The engineer reported the **VM and Pi exit runs passed** (D-283, with the two D-296 checks). M4 closed on the engineer's request. |
| D-302 | M5 milestone | GitHub milestone **`M5 — Live TV`**, no due date; same flow as M4 (dry run per wave, issues created per wave, subagents implement, Claude merges on green CI, the engineer runs the VM and Pi checks). |
| D-303 | M5 exit | All M5 items closed **and an exit run on tag `v0.6.0`** on the Pi and the VM: channels show with numbers and groups; CH+/CH− and digits zap while watching; a favourite survives a restart and shows in `Favourites`; a DRM stream shows `DRM-protected – not playable`; channels with guide data show now/next and the grid; `vm/smoke.sh` passes with the D-313 checks. The engineer closes the milestone. |
| D-304 | Shipped channel add-ons | The engineer's choice (2026-12-13), in the image overlay (D-284), group **`News`**, each one YouTube live channel: `euronews.pt` (`Euronews em Português`, `youtube = "@euronewspt"`, **number 1**), `jovempan.news` (`Jovem Pan News`, `@jovempannews`, **2**), `revistaoeste` (`Revista Oeste`, `@RevistaOeste`, **3**; it has scheduled lives only, so off air OK shows the error screen with yt-dlp's reason). RTBF in wave 3 (D-312). The M4 test add-ons get group **`Test`** and numbers **801** (`test.hls`) and **802** (`test.resolver`). |
| D-305 | Channel list | The list shows **channels**: the enabled add-ons' channels and the test items (group **`Test`**, numbers **901+** in file order), sorted by number; auto-play plays them in that order. Numbers come from the manifest; a channel without one gets the next free number after the highest; a duplicate keeps the first (folder order) and the next gets the next free number, with `egsob: warning: channel "<name>": number <n> is taken, now <m>`. A channel without a group is in a group named after its add-on. Rows: **number, name, a star for a favourite** and, from wave 2, **the programme now on** (grey) when the guide has one. The title line shows the group: **Left/Right** cycle **`All channels`**, **`Favourites`**, then the groups in order of their lowest number; Settings stays the last row in every group. Journal: `egsob: channels ready (<count>)`. From M11 wave 3 the rows are D-395's. |
| D-306 | Channels table | The D-264 `channels` and `groups` tables follow the loaded add-ons' channels at start and after an add-on is enabled or disabled (one transaction, like D-286): key = add-on id + channel name; number, group and source updated; **`favourite` kept**; rows of channels no longer shipped removed; a disabled add-on's channels keep their row without a number. Test items are not stored and cannot be favourites. Without a database nothing is a favourite. |
| D-307 | Zapping | While a channel plays, **CH+/CH−** go to the next/previous channel **by number within the group shown** (wrapping; by all channels when the one playing is not in it). **Digits** (keyboard 0–9; CEC 0x20–0x29) collect up to **3 digits**; **2 s** after the last one (or at the third) the channel with that number plays, or `No channel <n>` shows for 2 s; the digits show in a box at the top right while typed. On the list, digits move the focus to that channel instead (showing `All channels` when it is not in the group shown). |
| D-308 | Favourites | On a focused channel row, the **yellow key** (CEC F4 Yellow 0x74) or **F** on the keyboard toggles favourite, stored at once, and writes `egsob: channel "<name>" favourite on|off`; a test item or a failed store writes `egsob: warning: channel "<name>": <reason>` and changes nothing. The focus stays on the same row. The star's place on the row: D-340. |
| D-309 | DRM detection | Before an `http(s)` source ending in `.m3u8` or `.mpd` (also after a script resolves) is given to mpv, the resolver fetches it (≤2 MiB, 10 s): HLS — the playlist and, for a master playlist, its first variant — is DRM when an `#EXT-X-KEY`/`#EXT-X-SESSION-KEY` has `METHOD=SAMPLE-AES*` or a `KEYFORMAT` of Widevine, PlayReady or FairPlay (`AES-128` is not DRM); DASH is DRM when it has a `<ContentProtection>` other than `urn:mpeg:dash:mp4protection:2011`. DRM → the error screen with reason **`DRM-protected – not playable`** and `egsob: warning: <title>: DRM-protected`. A failed check does not block playback (mpv reports its own error). Never circumvented (D-20). Wave 2. |
| D-310 | Guide feed | The engineer's choice (2026-12-13), replacing D-47's add-ons-repo workflow: `.github/workflows/epg.yml`, **daily (cron) and by hand**, checks out iptv-org/epg at a pinned commit, runs its grabber for `epg/channels.xml` (this repo: one `<channel site=… lang=… xmltv_id=… site_id=…>` per shipped channel with a source) for **2 days**, and replaces `guide.xml.gz` on the rolling release **`epg`**. A manifest `[[channel]]` gains optional **`epg_id`** (the XMLTV id, e.g. `JovemPanNews.br`; api stays 1). Wave 2. |
| D-311 | Guide on the box | `egsob-epg` downloads `https://github.com/ribeirogustavoti/EGSetOpBox/releases/download/epg/guide.xml.gz` (HTTPS, redirects followed, ≤20 MiB, 60 s) **at start and every 24 h** on a background thread, parses XMLTV (`quick-xml`, `flate2`, both MIT/Apache-2.0), keeps programmes of channels with an `epg_id` and replaces their `epg_programmes` rows in one transaction; on failure the last stored guide stays. Journal: `egsob: guide ready (<programmes> programmes)` or `egsob: warning: guide: <reason>`. **Grid**: the **Guide** key (CEC 0x53) or **G** opens it over the list: channels of the group shown down (8 rows), **3 hours** across from the current half hour, programme titles in blocks, the focused block's time and description at the bottom; Up/Down move channels, Left/Right programmes, OK plays the channel, Back/G closes. Wave 2. Opened from every section from M11 (D-396), its look in D-397. |
| D-312 | RTBF | Wave 3, designed from the engineer's D-50 check of La Une, Tipik and La Trois (numbers 4–6, group `Belgique`): plain HLS/DASH → a manifest/Rhai add-on; DRM → RTBF's YouTube lives; login without DRM → `api = 2` cookies (D-50). Result: no RTBF add-on in M5 (D-319). Route: RTBF's TNT after M5 (D-322). Parked (D-323). |
| D-313 | Smoke checks (M5) | `vm/smoke.sh`: `check_journal channels "egsob: channels ready (<n>)"` (wave 1: 9 — five add-on channels and four test items) and `check_journal guide "egsob: guide ready ("` (wave 2). The add-ons check becomes `add-ons ready (5)` and the first channel, which Select plays, is `Euronews em Português`. |
| D-314 | M5 waves | Each issue after the previous one merges, created at once per wave after the samples were built and tested in a dry run (D-127); waves 2 and 3 drafted after the previous wave merges. **Wave 1 — channels and zapping:** M5-01…M5-14 (§8); Pi check: the Bravia's number, yellow and guide keys over CEC. **Wave 2 — DRM and guide:** DRM detection, `epg_id`, the grabber workflow and `epg/channels.xml`, download, parse and store, now on the rows, the grid, smoke check. **Wave 3 — RTBF** (D-312), then version 0.6.0 and the exit run. Wave 3 is M5-31 only (D-319, D-321). |
| D-315 | M5 wave 1 details | Core: **`Channel`** (number, name, group, favourite, add-on, source), **`channel_list(tests, addons, store)`** and `TEST_GROUP`; `Store::set_favourite`. Data: **`Channels`** (`sync`, `favourite`, `set_favourite`) over `ChannelEntry`; the stored source is `url:<url>`, `youtube:<handle>` or `resolve:<function>`. App: the list code moves to `screen/list_screen.rs` first (M5-05, Code Master file limit); `screen/groups.rs` (the group shown) and `screen/digits.rs` (the number typed); `Action::Favourite`; keyboard digits through a `digit(int)` callback; window properties `list-heading` and `zap-text`. The M4 test add-ons become version 1.1.0. |
| D-316 | M5 wave 1 VM result | Run on 2026-12-14 with the image of **`00dd30a`** (merge of PR #418): `vm/smoke.sh` gave **`Failures: 0`** with `PASS addons` (5), `PASS channels` (9) and `egsob: playing: Euronews em Português`; the engineer reported the list, favourite and zapping checks of M5-14 passing on the VM. The Pi check of the Bravia's number, yellow and Guide keys over CEC (D-314) is still to be run. |
| D-317 | M5 wave 2 details | Within D-309…D-311. **DRM**: `egsob-resolver` gets `Manifest` (`of`), `hls_has_drm`, `hls_first_variant`, `dash_has_drm` and `has_drm`; core's `LiveResolve::start_url` runs the check on its own thread for a URL source (`LiveResolve::checks`) and after a script gives a URL, with `DRM_REASON`; a failed check writes `egsob: warning: DRM check: <error>` and plays; the app's loader keeps the item's title for the `<title>: DRM-protected` line. Streams from yt-dlp are not checked. A test add-on **`test.drm`** (number **803**, group `Test`, `Sintel with Widevine (DRM test)`, the Shaka demo `sintel-widevine/dash.mpd`) shows the DRM error. **Guide sources**, the engineer's choice (2026-12-14): Euronews em Português from **`meo.pt`** (`EURN`; real titles, in English: the English Euronews schedule) and Jovem Pan News from **`i.mjh.nz`** (`PlutoTV/br#6317ba014d4d040007227f72`; one generic programme an hour); their ids **`EuronewsPortuguese.fr@SD`** and **`JovemPanNews.br@SD`** are the manifests' `epg_id`. iptv-org/epg is pinned at **`954422f`**; the workflow runs daily at 03:30 UTC; the release `epg` is a pre-release made by the first run, which Claude starts by hand once its item merges (engineer's choice). **Crates**: `egsob-epg` gets `quick-xml` 0.42 (MIT) and `flate2` 1.1 (MIT/Apache-2.0) with `ureq` 3: `parse_guide`, `parse_time`, `read_guide_gz` (at most 200 MiB once uncompressed) and `download_guide`; `egsob-data` gets `Guide` (`replace`, `between`) over the schema 1 `epg_programmes` table (no new migration); core gets `GuideUpdates`, `update_guide`, `LoadedAddons::guide_channels` (every loaded add-on, enabled or not), `Store::programmes` and `Programme`; without a database no guide is downloaded. **App**: the rows' programme now on is read again each minute and when a new guide is stored; the grid (`screen/guide_grid.rs`, `ui/guide.slint`) shows `No guide for this channel` for a row without programmes, closes when the list is left, and the mouse does not move the list under it; `Action::Guide` (CEC 0x53, G). **Smoke**: `add-ons ready (6)`, `channels ready (10)`, `guide ready (`. |
| D-318 | M5 wave 2 | **M5-15 → M5-16 → … → M5-30**, each after the previous one merges, created at once after the samples were built and tested in a dry run (D-127), implemented by subagents and merged on green CI; after M5-19 merges Claude starts the `epg` workflow and checks the release before M5-20 starts. The grid's component (M5-28) comes before its logic (M5-29), and the rows' programme (M5-25) before the updates (M5-26), because of the Code Master file limit. |
| D-319 | RTBF over the internet | Checked on 2026-12-14 from Belgium (D-50) with the engineer's Auvio account: every RTBF live on Auvio (La Une, Tipik, La Trois, La Première's video, and the web-only Christmas TV, Auvio Kids and Cactus TV) needs a login, and with it Red Bee serves **only DRM formats** (DASH: Widevine, PlayReady; HLS: Widevine, PlayReady, FairPlay; Smooth Streaming: PlayReady). RTBF has no 24/7 YouTube live. libmpv plays no DRM and DRM is never circumvented (D-20), so a manifest/Rhai add-on and `api = 2` cookies (D-50) would not help: **no RTBF add-on in M5**, and D-303 does not need one. The legal free route is **RTBF's TNT**: La Une, Tipik and La Trois free-to-air in Wallonia and Brussels, DVB-T2 HEVC on channel 42 (642 MHz); it needs a USB DVB-T2 tuner, an antenna and HEVC decoding on the Pi, so it is planned on its own after M5, starting with the engineer's choice of tuner and a decoding check. |
| D-320 | M5 wave 2 VM result | Run on 2026-12-14 with an image built from **`3f73e1e`** (merge of PR #450): the engineer reported every M5-30 VM check passing (`vm/smoke.sh` with `PASS addons`, `PASS channels` and `PASS guide`, the rows' programme now on, the grid's keys, the DRM error on channel 803). The Pi checks of the Bravia's number, yellow and Guide keys (D-314, D-316) were not run; they are part of the exit run (D-303). |
| D-321 | Version 0.6.0 | Before the M5 exit tag, the **workspace version** (`Cargo.toml`) and the **image version** (`os/kiwi/egsob.kiwi`) become **0.6.0**, as D-279, so `egsob` prints `egsob 0.6.0 (…)` (D-118) and the images are named `EGSetOpBox.<arch>-0.6.0…`; README's status and build example follow. Item M5-31, the only wave 3 item (D-319). |
| D-322 | RTBF route | The engineer's choice (2026-12-14): La Une, Tipik and La Trois come to the box from **RTBF's TNT** (D-319), in **a milestone of its own after M5**, numbered when it is planned. **Rejected: Widevine the way Kodi does it** (InputStream Adaptive with a CDM each user downloads from Chrome or a ChromeOS image): Google licenses that CDM only for its own products, so the image cannot ship it and a download on first use is not licensed either; Google can revoke a CDM version at any time; libmpv has no CDM interface, so DRM channels would need a second player; the ChromeOS ARM CDM needs patching to run on a 64-bit system; Auvio may cap the quality of a software-only CDM. TNT is a radio broadcast, so the box needs a **USB DVB-T2 tuner** with a mainline Linux driver (and its firmware) and an antenna for channel 42; the tuner is not chosen yet. Item M5-32. Parked: D-323. The rejection of Widevine is replaced by D-350. |
| D-323 | RTBF parked | The engineer's choice (2026-12-14): the box stays a Raspberry Pi only, with **no tuner and no antenna**, so RTBF over TNT (D-322) is **not planned**: it stays an open option, revisited if RTBF offers DRM-free streams or the hardware choice changes. No Linux-supported USB DVB-T2 stick with the antenna inside it was found: they take a separate antenna on a coax socket, and a network tuner (e.g. HDHomeRun) also needs an antenna where it stands. Item M5-33. RTBF is planned again, over the internet (D-350). |
| D-324 | M5 exit result | 2026-12-14: tag **`v0.6.0`** (annotated "M5 exit", tag object `7ad5e1b`) on **`6047cf8`** (merge of PR #456); `release.yml` run `49254250089` (success) gave `egsob-aarch64`. The engineer reported the **VM and Pi exit runs passed** (D-303, with the Pi CEC checks of the number, yellow and Guide keys). M5 closed on the engineer's request. |
| D-325 | M6 milestone | `M6 — VOD catalog`, no due date; same flow as M5: a dry run per wave, issues per wave, subagents implement, Claude merges on green CI, the engineer runs the VM and Pi checks. |
| D-326 | M6 exit | All M6 items closed **and an exit run on tag `v0.7.0`** on the Pi and the VM: the box starts on Home with its rows; a movie's and a series' details (seasons, episodes) show; search with the on-screen keyboard finds a title; a Stremio add-on is added by URL and its catalog row shows; a movie plays from an HTTP stream of the test add-on (D-334); stopping and playing it again offers Resume / Start over and it shows in Continue watching; Live TV still works; `vm/smoke.sh` passes with the D-337 checks. |
| D-327 | Home | The engineer's choices (2026-12-14). The start screen (the channel list becomes **Live TV**). **Left menu** (380 px): `Home`, `Live TV`, `Movies`, `Series`, `Search`, `Settings`; the focus starts on the first row of Home. **Rows**, top to bottom, each shown only when it has items: `Continue watching` (D-335), `Popular movies`, `Popular series`, one row per Stremio catalog (D-333, title `<catalog> · <add-on>`), `Favourite channels` (number and name tiles with the programme now on; OK plays the channel). Posters 2:3, **6 visible**, title under the focused one. Keys: Up/Down between rows, Left/Right in a row, Left at a row's start goes to the menu, Right from the menu back to the rows, OK opens the details (or plays a channel), Back on Home does nothing, Back elsewhere returns to Home. `Movies`/`Series`: a poster grid of TMDB popular titles, more pages loaded as the focus reaches the end. Without a TMDB key the TMDB rows are replaced by `Add a TMDB API key in Settings`. Journal: **`egsob: home shown (<rows> rows)`**. Wave 1 details: D-339. Changed by D-378 and D-379. |
| D-328 | TMDB client | `egsob-catalog`: TMDB API v3 (`https://api.themoviedb.org/3`, `api_key` = the stored secret `tmdb.api_key`, `language=en-US`, 10 s, ureq): `movie/popular`, `tv/popular` (page n), `movie/{id}` and `tv/{id}` with `append_to_response=external_ids` (the IMDb id for Stremio), `tv/{id}/season/{n}`, `search/multi` (movie and tv results only). Results are fetched on background threads; nothing is stored in the database (memory only while the app runs). |
| D-329 | Image cache | Posters `w342`, backdrops `w780` from `https://image.tmdb.org/t/p/`, and Stremio poster URLs, downloaded on a background thread into `/var/lib/egsob/images/` (file name = SHA-256 of the URL), **at most 200 MiB**: the oldest files (by modification time) are removed past it; a missing image shows a grey tile with the title. Slint loads the file (PNG/JPEG: checked in the wave 1 dry run, D-339). |
| D-330 | Details | OK on a poster opens the details: backdrop, poster, title, year, runtime or seasons count, genres, overview. Movie: **`Play`** (D-334). Series: seasons on the left, the focused season's episodes on the right (number, title, runtime); OK on an episode plays it (D-334). A Stremio item without an IMDb id takes its details from the add-on's `meta` resource. Changed by D-392. |
| D-331 | Search | `Search` opens the text-entry screen (D-270) titled `Search`; on Done, TMDB `search/multi` and every enabled Stremio catalog that declares the `search` extra are queried; results show as rows (`Movies`, `Series`, then one per add-on catalog). Journal: `egsob: search "<text>": <n> results`. Changed by D-391. |
| D-332 | Stremio add-ons in Settings | The engineer's choice (2026-12-14). The Add-ons category gets **`Add Stremio add-on`**: the text-entry screen takes an `https://…/manifest.json` URL; the box fetches it (10 s, ≤1 MiB), checks it is a Stremio manifest (`id`, `name`, `resources`, `types`) and stores it (D-336). Each stored add-on is a row `<name>` with `On`/`Off` toggled by OK, plus a row **`Remove <name>`**. Journal: `egsob: stremio add-on "<name>" added|removed|on|off` or `egsob: warning: stremio add-on: <reason>`. Its rows changed by D-401 and D-402. |
| D-333 | Stremio protocol client | `egsob-catalog`: `GET {base}/catalog/{type}/{id}[/{extra}].json` (`metas`), `meta/{type}/{id}.json`, `stream/{type}/{id}.json` (`streams`), with `extra` `search=<text>` and `skip=<n>`; 10 s and ≤4 MiB per call; add-ons queried in parallel. Movie ids `tt…`, episode ids `tt…:<season>:<episode>`. Catalog rows: each catalog without a required extra, first page. |
| D-334 | Streams and Play | The engineer's choice (2026-12-14): HTTP streams only in M6. Play asks every enabled Stremio add-on with the `stream` resource; a **stream list** shows each stream's name and title (add-on name first). OK on an HTTP(S) `url` stream plays it (the D-309 DRM check applies); a `ytId` stream plays through yt-dlp (D-19); `infoHash` streams show `Torrent – needs the torrent engine (M7)` and are not playable; `externalUrl` streams are left out. No add-on or no stream: `No streams found`. A **test add-on** lives in this repo as static JSON (`stremio/test/manifest.json`, served from `raw.githubusercontent.com`), with a catalog of two Blender open movies (Big Buck Bunny, Sintel; CC-BY) and their HTTP streams from `download.blender.org` (ids and URLs checked in the wave 3 dry run). Big Buck Bunny's HTTP stream comes from the Kodi mirror (D-345). |
| D-335 | Library | The engineer's choice (2026-12-14): ask Resume / Start over. While a movie or episode plays, its position is saved every **10 s** and on stop in `watch_progress` (media id `movie:<imdb>` or `series:<imdb>:<s>:<e>`). Playing a title with a position between **2 %** and **90 %** asks **`Resume from <h:mm:ss>`** / **`Start over`**; past 90 % it counts as watched (a `history` row) and its progress is removed. `Continue watching`: up to 20 titles, most recent first. Wave 4 details: D-347. |
| D-336 | Schema 2 | One migration: `stremio_addons(id PK, url UNIQUE, name, enabled DEFAULT 1, position, added_at)`; `watch_progress` gains `kind`, `title`, `poster_url`, `tmdb_id` (for the Continue watching row). egsob writes `egsob: database ready (schema 2)`. Item M6-02. |
| D-337 | Smoke checks (M6) | `check_journal home "egsob: home shown ("` (wave 1); the VM keeps its TMDB key from the M3 exit run, so `Popular movies` shows; wave 3 adds `check_journal stremio "egsob: stremio add-on "` only if the smoke can add the test add-on without typing (decided in the wave 3 dry run). Wave 1 details: D-339. Wave 3: the VM image adds the test add-on (D-345, O-31). |
| D-338 | M6 waves | Each issue after the previous one merges; waves 2–4 are drafted after the previous wave merges. **Wave 1 — Home:** M6-01…M6-10 (docs; schema 2; TMDB client: popular, details, seasons, search; image cache; Home's rows in core; Home with the menu, the TMDB rows and the Favourite channels row; boot to Home, Live TV from the menu; smoke check). **Wave 2 — Browse:** Movies/Series grids with paging; details (movie, series, seasons, episodes); Search on TMDB. **Wave 3 — Stremio:** Settings add/on-off/remove; protocol client; catalog rows; search in catalogs; streams list and HTTP/YouTube play; the test add-on. **Wave 4 — Library:** progress saving; Resume / Start over; Continue watching row; version 0.7.0 and the exit run. New dependencies: `serde`, `serde_json` and `ureq` in `egsob-catalog` (already in the workspace), `sha2` (MIT/Apache-2.0) for the image file names. |
| D-339 | M6 wave 1 details | From the wave 1 dry run. **Catalog:** `Tmdb::with_base` and `with_images` point it at a test server; an answer is read up to 4 MiB; errors name what was asked and never the key; an image is read up to 5 MiB, written as `<sha256>.part` and renamed, its extension taken from the URL (`jpg` without one); a cached image used again gets a new modification time, so the oldest-used go first. Slint's linuxkms backend already decodes PNG and JPEG (D-329). **Core:** `HomeFeed` sends the rows twice, first the titles, then with the poster files; a row that fails is left out (warning in the journal); without a key it sends `NoKey`, and the feed starts again each time Home shows while it has no key (after a key is typed in Settings). **App:** all six menu entries show; in wave 1 OK on `Movies`, `Series`, `Search` and on a TMDB poster does nothing (wave 2). The number keys, Guide and the favourite key do nothing on Home; the mouse does not act on Home in wave 1. Settings opened from Home returns to Home on Back; Back on Live TV returns to Home; Back on the video returns to where it was played from (Home's Favourite channels row or Live TV). The no-key message is on the top line, right of the menu entry's name. `home shown (<rows> rows)` is written when Home appears and each time its number of rows changes while it shows (the first line is usually `(0 rows)`, before TMDB answers). The window callbacks move to `screen/callbacks.rs` to keep `screen.rs` within the line limit. **Smoke:** `check_select` waits for `home shown (`, sends CEC Left, Down and Select (Home → Live TV), then waits for `list shown` and sends Select as before (D-252). |
| D-340 | List rows fit | The engineer's choice (2026-12-14), from the M6 wave 1 VM check, where the star of `1  Euronews em Português` was hidden: the name had 620 px next to the programme now on (D-311) and was cut with `…`, star included. The list's rows are now **1600 px** wide (was 1200; fonts unchanged: 48 px name, 40 px programme). The name and the star sit in **880 px** when a programme is on (the full row otherwise) and the programme in the right 600 px. The **star** is drawn on its own **after the name** (D-308) and **always shows**: a name too long for its space is cut with `…` before the star. Item M6-11. Replaced by D-395 for the rows' size; the star still always shows. |
| D-341 | M6 wave 1 VM result | 2026-12-14, image from **`7eac414`** (merge of PR #476): `vm/smoke.sh` gave `Failures: 0` with `PASS database` (schema 2), `PASS home`, `PASS list` and `PASS playing`. The engineer's VM checks found the favourite star of `1  Euronews em Português` hidden by its long name, fixed by M6-11 (D-340, PR #478, `8255f68`); after it the engineer reported **everything passing on the VM**. Also seen there, not bugs: several F presses within a second cancel each other (key repeat; one press is one change), channel 1 had gone because the `euronews.pt` add-on was switched Off in Settings, and that VM had no TMDB key. The Pi checks were not reported. |
| D-342 | M6 wave 2 details | The engineer's choices (2026-12-14) and the wave 2 dry run. **Grids:** `Movies` and `Series` show TMDB's popular titles in Home's place, like Home's rows: the menu stays, posters the same size, **6 a line, 2 lines on screen**, the focused one outlined with its title under it; the next TMDB page is asked when the focus reaches the last line (rows that only grow keep the focus). **Details:** OK on a poster (Home's TMDB rows, a grid, search results) opens them over Home: the **backdrop behind**, darkened (80 % `#101010`); the poster on the left (400 × 600 px); the title (64 px), a facts line (year · `<n> min` for a movie or `<n> seasons` for a series, specials not counted · genres) and the overview; a movie has a **`Play`** button, a series its seasons on the left and the focused season's episodes on the right (`<n>  <title> · <m> min`), six lines each; moving to a season asks its episodes; Right or OK go to the episodes, Left back. **Play in wave 2:** OK on `Play` or an episode shows **`No streams found`** until wave 3 brings the Stremio streams (D-334). **Search:** OK on `Search` opens the text-entry screen (D-270) titled `Search`; Done asks TMDB `search/multi`; the results show as rows `Movies` then `Series`, each only when it has titles, or `Nothing found`; journal `egsob: search "<text>": <n> results`; Cancel leaves the page as it was. A USB keyboard and the mouse act on Home's text-entry screen while the settings are closed. **Back:** on the details closes them; on a grid or the search results returns to Home with the focus on `Home` in the menu (OK on `Home` also leaves them). **Errors:** `Could not load from TMDB` on the top line, or at the bottom of the details; without a key `Add a TMDB API key in Settings`. **Core:** `CatalogQueries` answers on one thread, in order: a page and a search are sent first without, then with their poster files; the details come with the poster and backdrop files; the key is read when it starts, and it starts again with Home's feed when Home shows again without a key. **App:** the rows are made in `screen/home_rows.rs` (each image file decoded once), the answers handled in `screen/home_screen/updates.rs`, Home's text-entry screen in `screen/home_screen/entry.rs`; the settings leave the text-entry screen to Home while closed. No smoke change in wave 2 (D-337). |
| D-343 | M6 wave 2 order | M6-12…M6-21, each after the previous one merges: docs; core catalog queries; Home's focus keeps its place when rows grow; Home's rows in their own module; the Movies and Series grids; the details UI; the details in the app; Home's updates in their own module; the text-entry screen over Home; search. |
| D-344 | M6 wave 2 VM result | 2026-12-14, image from **`84171e0`** (merge of PR #498): `vm/smoke.sh` gave `Failures: 0`, with `PASS home`, `PASS list`, `PASS playing`, `PASS guide`, `PASS addons` (6) and `PASS channels` (10). The engineer's checks of the grids, the details and search on the VM, and the Pi checks, were not reported. |
| D-345 | M6 wave 3 details | The engineer's choices (2026-12-14) and the wave 3 dry run. **Test add-on:** `stremio/test/` (D-334): manifest id `org.egsetopbox.test`, name `EGSetOpBox test`, resources `catalog`, `meta`, `stream`, type `movie`, id prefix `tt`; one catalog `movie`/`blender` named `Blender open movies` with Big Buck Bunny (`tt1254207`) and Sintel (`tt1727587`), posters from `images.metahub.space`; each has three streams: an HTTP file, a `ytId` (Blender's own uploads, `aqz-KE-bpKQ` and `eRsGyueVLvQ`) and an `infoHash`. download.blender.org has Big Buck Bunny only as a `.zip`, so its HTTP stream comes from the **Kodi mirror** (`mirrors.mit.edu/kodi/demo-files/BBB/bbb_sunflower_1080p_30fps_normal.mp4`); Sintel's is `download.blender.org/durian/movies/Sintel.2010.1080p.mkv`. **Client:** a manifest URL must start with `http://` or `https://` and end in `/manifest.json`; `resources` may be names or objects with their own `types` and `idPrefixes`; a catalog needs an extra when it has an `extra` with `isRequired` or an `extraRequired`; it can be searched when `search` is among its extras; `releaseInfo` may be a string or a number (its leading year is kept); a stream's title is `title` or else `description`; ids keep their `:`. **Settings:** the Add-ons category ends with `Add Stremio add-on`, then each add-on's `<name>` (`On`/`Off`) and `Remove <name>` rows; `adding…` shows while the manifest is fetched. The on-screen keyboard's last letter row becomes **`zxcvbnm/:`**, so a URL can be typed. **VM:** the image sets `EGSOB_STREMIO_ADDON` to the test add-on's raw URL; egsob adds it at start when it is not stored yet (O-31). Journal `egsob: stremio add-ons ready (<n>)` at start. **Home:** after TMDB's rows, a row per movie or series catalog of each add-on that is on and needs no extra, titled `<catalog> · <add-on>`, first page; journal `egsob: stremio catalog "<row>": <n> titles` or a warning; without a TMDB key the Stremio rows still show; Home loads its rows again after an add-on is added, turned on or off or removed. A Stremio poster keeps its add-on's manifest URL and its id (TMDB id 0). **Details:** a Stremio title's come from its add-on's `meta` when the add-on answers `meta` for the id, else from the catalog item; a series' episodes come from the meta's `videos`, by season, specials last. **Streams:** OK on `Play` or an episode asks every add-on that is on and answers `stream` for the type and id, in parallel, with the IMDB id TMDB gives (`append_to_response=external_ids`) or the Stremio id; a TMDB episode is `<imdb>:<season>:<episode>`, a Stremio one its video id; `Finding streams…` shows meanwhile. The **stream list shows over the details** in place of `Play` or the seasons and episodes, six lines, each `<add-on> · <name> · <title>` (line breaks folded), a torrent `<add-on> · Torrent – needs the torrent engine (M7)`; Back returns to the details. No IMDB id, no add-on or no stream: `No streams found`. OK plays an HTTP stream (D-309 applies) or a `ytId` through yt-dlp (`https://www.youtube.com/watch?v=<id>`); OK on a torrent does nothing. The stream plays **on its own**: the channel keys do nothing; at its end, 10 s after an error, or on Back/Stop, Home comes back with the details and the stream list. Journal `egsob: stremio stream: <title>`, then `egsob: playing: <title>`. **Search:** Done also asks every searchable catalog of the add-ons that are on (`search=<text>`); its rows `<catalog> · <add-on>` follow `Movies` and `Series`; the journal's count includes them; without a TMDB key search still runs when an add-on is on. **Smoke** (D-337): `check_journal stremio "egsob: stremio add-ons ready ("` and `check_journal stremio-row 'egsob: stremio catalog "Blender open movies · EGSetOpBox test": 2 titles'`. |
| D-346 | M6 wave 3 order | M6-22…M6-43, each after the previous one merges: docs; the Stremio add-ons table; the protocol client's manifests, then its catalogs, metas and streams; the test add-on's catalog and metas, then its streams; a YouTube video by its id in the resolver, then in core; Stremio add-ons in core; the keyboard's `/` and `:`; Stremio add-ons in Settings; a poster naming a Stremio title; Stremio catalog rows on Home; Home loading again after a change; a Stremio title's details and streams in core; search in Stremio catalogs in core, then in the app; the stream list UI; a Stremio title's details in the app; the stream list; playing a stream; the VM add-on and smoke checks. |
| D-347 | M6 wave 4 details | The engineer's choices (2026-12-14) and the wave 4 dry run. **Saving:** a stream played on its own (D-345) saves its position as its movie's or episode's: media id `movie:<id>` or `series:<id>:<season>:<episode>`, with the title's id for the add-ons (the IMDB id TMDB gives, or the Stremio id), and the movie's or series' title, poster URL and TMDB id (0 for a Stremio title). It is saved every **10 s** while the video shows and on Back or Stop (journal `egsob: progress: <title> at <h:mm:ss>`, or `egsob: watched: <title>`); at its end the title is watched (`egsob: watched: <title>`); after an error nothing more is saved. A position below **2 %** of the duration, or without a duration, is not saved (one saved before stays); past **90 %** the title goes to `history` and its position is removed. **Resume:** OK on a stream of a movie or episode with a position between 2 % and 90 % shows, in place of the stream list, `Resume from <h:mm:ss>` (always with the hours, e.g. `0:04:12`) and `Start over`; OK plays from where it was left (the player seeks once the video shows; journal `egsob: resume: <title> from <h:mm:ss>`) or from the start; Back returns to the stream list. The player gains a seek to a position. **Continue watching:** Home's first row (D-327), up to 20 titles, most recent first, **one tile per series** (placed by its latest episode in progress); OK opens the details, as on any tile. A TMDB title shows when a TMDB key is stored; a Stremio title shows when an add-on that is on answers its `meta` (from the manifest), the first such add-on giving its details, so schema 2 is enough; the others are left out. **Version** 0.7.0 for the workspace and the image, README's status (as D-321). No new smoke check: playing needs keys, so the exit run covers it (D-326). |
| D-348 | M6 wave 4 order | M6-44…M6-51, each after the previous one merges: docs; the watch progress and history tables; the player's seek to a position; saving where a title was left in core; the Continue watching row; saving a stream's position in the app; Resume or Start over; version 0.7.0. |
| D-349 | Test media sources and playback errors | 2026-12-15: `mirrors.mit.edu` refuses connections and download.blender.org now has Sintel only as a `.zip`. Changes D-162 (1) and D-345: Big Buck Bunny comes from Kodi's own redirector, `https://mirrors.kodi.tv/demo-files/BBB/bbb_sunflower_1080p_30fps_normal.mp4`, which picks a mirror, and Sintel from `https://archive.org/download/Sintel/sintel-2048-stereo.mp4` (H.264, 2048x872, stream title `2048x872 H.264 file`). An item that does not play shows the reason in words with mpv's code, e.g. `the video could not be opened (mpv error -13)`, instead of `mpv playback: Raw(-13)`. |
| D-350 | Widevine for RTBF Auvio | The engineer's choice (2026-12-15), replacing the rejection in D-322: EGSetOpBox plays RTBF Auvio's live channels itself, with **Google's unmodified Widevine module** (`libwidevinecdm.so`, native Linux aarch64 since 2026) loaded through its official interface. **Allowed:** hosting that module, asking licences with the engineer's own account, decrypting in memory for playback. **Forbidden:** extracting or storing keys, saving decrypted video, any other CDM (reimplemented, patched or leaked). **Licence:** the module's text says it may not be used "without a separate license agreement with Google". As Kodi's `inputstreamhelper` does, the box shows that text with `I accept` / `Cancel` and downloads the module only after `I accept`; this records the engineer's choice and is **not a permission from Google**. The engineer accepts this for private use. The module comes only from Google, is **never in this repository, its releases or the images**. Google or RTBF can stop it from working at any time. |
| D-351 | Auvio scope | The engineer's choices (2026-12-15): **RTBF Auvio only**, **live channels only** (La Une, Tipik, La Trois), no replay. At least **720p**, otherwise the Widevine work stops. The Auvio e-mail and password are typed on the box and stored as encrypted secrets (D-22); they are typed again after a flash (D-113). **The box updates both by itself**, without a new image: the Widevine module from Google, and the Auvio script from this repository, each with a checksum, a self-test, an atomic swap and a rollback, like yt-dlp (D-195…D-198). |
| D-352 | Widevine design and feasibility test | **Design:** the code lives in this workspace as a service crate (D-178). It runs as a **separate process** started by `egsob`, an exception to D-42, so a crash in the module does not stop the UI; it reads the DASH manifest, gets the licence, decrypts and gives mpv the streams on `127.0.0.1`, so the player, OSD, zapping and remote stay as they are. **Test before any wave, stopping at the first failure:** (1) Auvio plays in Chrome on Linux at 720p or more; (2) the public `Sintel with Widevine` demo (D-317) plays through the module and mpv on the dev box and on the Pi; (3) La Une plays for one hour on the Pi with the engineer's account, watching dropped frames, memory and licence renewal. It also stops if RTBF's licences only allow decoding inside the module. The milestone is **M10**, planned after the test; **M7 (torrents) is on hold** until then. The test's order is changed by D-353. |
| D-353 | M10 starts | The engineer's choices (2026-12-15). Google's module played the public demo on the dev box and, through `egsob`, on the Pi with the TV; its movement is uneven there, not measured yet and **left aside for now**. That is enough to **start M10 before La Une is tested** (changes D-352): the one-hour La Une test comes **after wave 2 and before the Auvio wave**, and still ends M10 when it fails. GitHub milestone **`M10 — RTBF Auvio live`**, no due date, done before M7, M8 and M9; same flow as M6 (D-325). Besides RTBF Auvio (D-351), the only Widevine stream is the **public test channel 803** (`test.drm`). The **licence screen** (D-350) shows at the **first** Widevine channel played. The **helper always runs**, from the box's start, once the module is installed. La Une, Tipik and La Trois get a **programme guide** (D-310). |
| D-354 | Widevine helper | Crate **`egsob-widevine`**, a service crate (D-178), with Chromium's public interface header (BSD, pinned, unmodified) in `vendor/` and a small C++ side built by `cc`, so the gate and the release build need `gcc-c++`. It opts in to `unsafe` (D-58). The helper is this same program, **`egsob --widevine <module>`**; `egsob` starts it and talks to it over its standard input and output, one line per command (`play`, manifest, licence server) and per answer (`streams`, video, audio; or `error`, reason). It gives the player **two clear fragmented MP4 streams on `127.0.0.1`**, on a free port, under an id that cannot be guessed. Opening a stream ends the one before. The module is read from **`/var/lib/egsob/widevine/libwidevinecdm.so`**; without it the error screen says `Widevine is not installed` (wave 2: the licence screen, D-356). Wave 1 plays DASH with **one file per stream and an index** (`SegmentBase`), H.264 of at most 1080 lines and AAC; live manifests come once La Une's has been read. **Small frames:** with the demo, the module refused every video frame of about 257–512 bytes (0.2 % of the frames at 1080p), for a reason not known; the engineer's choice is to **leave them out** (filler data in their place) and never to work around the refusal; a larger refused frame ends the stream. The module asks whether the TV link is protected; the answer is that **this is not known**. An error names only the server's host, never a full URL. An add-on channel with a `url` can give **`licence`**, the licence server's HTTPS URL (api stays 1). Its reasons in words: D-410. A clock jump: D-415. |
| D-355 | M10 waves | Each issue after the previous one merges; waves 2–4 are drafted after the wave before. **Wave 1 — the helper:** M10-01…M10-20 (§8): docs; `gcc-c++` in CI; encrypted MP4; segments; the DASH manifest; the interface header; hosting the module; calling it; its Rust side; downloads; the local server; licences; tracks; the helper; its client; `egsob --widevine`; opening a stream in core; the add-ons' `licence`; channel 803 plays. **Wave 2 — the module on the box:** the licence screen, the download, the daily update with a rollback (D-351), the helper from the box's start and again after a crash; then the La Une test (D-353). **Wave 3 — RTBF Auvio:** live manifests, the login in Settings, the add-on and its updates, channels 4–6 in group `Belgique` (D-312), the guide (waves 3 to 5: changed by D-359). The login never puts the password in a URL, and the hosts that the script may reach stay fixed in the image. **Wave 4 — finish:** uneven movement, zapping, error texts, smoke checks, version 0.8.0 and the exit run. |
| D-356 | M10 wave 2 details | From the wave 2 dry run (2026-12-16), with Google's servers and module. **Finding the module:** Chrome's component update service (`update.googleapis.com`) names the newest package for the machine (`linux_arm64` on the Pi, `linux_x64` in the VM), its HTTPS address, size and SHA-256. The request names program version `999.0.0.0`, because the service offers nothing to old versions. **Licence screen:** OK on a Widevine channel without the module reads Google's licence text out of the package on the server (about 1 KB; nothing of the module is downloaded) and shows it as it is, with **`I accept`** and **`Cancel`** in the list's style; the focus starts on **`Cancel`**, so a second press of OK accepts nothing. Left/Right and the mouse move the focus; Cancel and Back return to the list; channel up/down move on. `I accept` shows `Downloading the module from Google…`, installs it and plays the channel. **Install:** the text must still be the accepted one; the package is checked against its SHA-256; the new module must start in a helper of its own (30 s); then it is swapped in. The accepted text (`LICENSE`) and the package's SHA-256 are kept next to it in `/var/lib/egsob/widevine/`; they go with a flash (D-113). **Daily update:** `egsob --update-tools` (D-196) ends with the module, only when one is installed. A new one is downloaded when the SHA-256 differs, and must also open the film of channel 803, unless the one in use cannot open it either; otherwise the current one stays. The one before is kept as `libwidevinecdm.so.previous`. When Google has **changed its licence text**, nothing is downloaded: the new text waits as `LICENSE.new` and the next Widevine channel asks again. **Helper:** it starts with `egsob` when the module is installed; after a crash or an update the next stream starts a new one. Its streams are sent in HTTP chunks, so the player is told where they end. When the helper stops during a film, the player takes it for the end (seen with mpv); wave 4 looks at it. **Tests:** a stand-in module, written for the tests and with nothing of Google's, lets CI test licences, refused frames and the end of streams. Journal: `egsob: widevine: licence shown`, `licence accepted`, `installed`; from the updater `egsob: widevine: up to date` or `<version> installed; the old copy is kept as .previous`. The licence screen's look changed by D-403. Wave 5 looked at it: D-409. |
| D-357 | M10 wave 2 order | M10-21…M10-32, each after the previous one merges: docs; streams in chunks; the stand-in module; whether the helper runs; the helper from the box's start; Google's package; one file of a remote package; the licence text and the install; the daily update; the splash and error screens in a file of their own (the main screen was at its size limit); the licence screen's layout; the licence question in the app. Then the engineer's VM and Pi check, and the one-hour La Une test (D-353). |
| D-358 | La Une test result | 2026-12-16, with the engineer's account, through Google's module and a test build (D-353). **PC:** one hour with no dropped frame, no refused frame and no missing segment, one licence. **Pi with the TV:** about 6 minutes measured (0 dropped frames, helper 148 MB, 63–65 °C), and the engineer said **it looks fine** and chose to go on with the Auvio wave. **Still open:** the full hour on the Pi was not read; a licence renewal was never seen, because the licence lasts longer than an hour; with a live stream the memory of `egsob` on the Pi grew by about 28 MB a minute and its ceiling was not reached. They are looked at before the M10 exit run. The stream has H.264 up to **1280x720 at 25 fps, 3.5 Mbit/s**. What became of them: D-411 and D-413. |
| D-359 | M10 waves 3 to 5 | The engineer's choices (2026-12-16), changing D-355. **Wave 3 — the channels:** live manifests, the account in Settings, the add-on, the guide, and only real channels on the list. **Wave 4 — the Auvio script's updates** (D-351). **Wave 5 — finish:** uneven movement, zapping, error texts, smoke checks, version 0.9.0 (D-407; was 0.8.0) and the exit run. **French sound only** for now: no choice of the original version or audio description, no subtitles. **Arte** was asked for too: on 2026-12-16 its live stream was refused for Belgium (`DE_FR`), and Auvio has only its recordings; a country block is never worked around (O-32). Wave 5 details: D-409…D-414. |
| D-360 | Live streams in the helper | Changes D-354. The helper also plays **live DASH**: segments named by their time (`SegmentTemplate` with `SegmentTimeline`), in a manifest that it reads again, at most every 1.5 s, when it has no new segment. It starts **5 segments behind** the newest (about 10 s), with the best H.264 video of at most 1080 lines and the best AAC audio of the first language. After **40 s** without a new segment the stream ends with an error. No pause or rewind within the server's window. |
| D-361 | Add-on API 2 | `api` may be **1 or 2**. With API 2, `[script]` may have **`account`**, the name of the account whose user name and password the script may read, and with it **`widevine = true`** when its streams are protected. New in the host API: `username()`, `password()`, `device_id()`, `session()`, `keep_session(text)`, and **`http_send(#{ url, headers, form, body })`**, which returns `#{ status, body }` also when the server refuses. **Cookies** are kept during one run (changes D-46). `resolve` may also return **`#{ manifest, licence }`**, and may throw **`#{ reason, refused }`**: the viewer reads `reason` as it is. An error names only the host, never a URL. **Account:** the secrets are `<account>.username` and `<account>.password` (D-22). The session stays in memory only, for the same account. When a script says `refused: true`, the account is **not used again until it is typed again**, also after a restart, because repeated refusals lock it at the service. The box's id for services is a random one, the setting `device.id`. |
| D-362 | RTBF Auvio add-on | **`rtbf.auvio`** (D-351): `La Une` 4, `Tipik` 5, `La Trois` 6, group `Belgique` (D-312). It logs in as Auvio's web page does, with the password in a POST body only, and may reach only `accounts.eu1.gigya.com` and `exposure.api.redbee.live`, fixed in the image. Without an account it asks for a **visitor's session**, because RTBF lets visitors watch some channels; where it does not, the screen says `Add your RTBF Auvio account in Settings`. Settings gets the category **`RTBF Auvio account`** after `OpenSubtitles account`, with `E-mail` and `Password` (shown as dots). The licence screen (D-356) also shows for these channels. Changed by D-372. |
| D-363 | Real channels only | The engineer's choice (2026-12-16): the list shows only real channels, under their own names. Removed, because unit tests and the Auvio channels cover what they checked: the add-ons **`test.hls`, `test.resolver`, `test.drm`** (801–803) and the **test list** `/etc/egsob/test-media.toml` (901–904), its code, the group `Test` and the drop folder `/srv/egsob-media`. Replaces D-161…D-163, D-186 and D-233, and the test items of D-305. The film that the daily Widevine update plays (D-356) stays in the code. The list **may be empty**, when every add-on is disabled. |
| D-364 | Guide sources | Changes D-317. `Euronews em Português`: `plex.tv`; `Jovem Pan News`: `vivoplay.com.br`, with the programmes' own names; `La Une` and `La Trois`: `telenet.tv`; `Tipik`: `mon-programme-tv.be`. `Revista Oeste` has no source in iptv-org/epg and stays without a guide. Grabbed on the dev box on 2026-12-16; after M10-47 merges the `epg` workflow is started and its release checked, as in D-318. |
| D-365 | M10 wave 3 order | M10-33…M10-54, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then the engineer's VM and Pi check. |
| D-366 | CI container from Fedora's registry | Changes D-60 and D-217. The CI, release and mpv workflows use **`registry.fedoraproject.org/fedora:44`** instead of Docker Hub's `fedora:44`. On 2026-12-16 Docker Hub refused the login of GitHub's runners (`unauthorized: incorrect username or password`), and every job failed before its first step. |
| D-367 | Updates of shipped add-ons | The engineer's choice (2026-12-17): an add-on that the image ships can be **replaced whole** (manifest and script) **without a new image**. Only the image's add-ons: a new add-on still needs a new image, and third parties' add-ons stay deferred (D-16, D-48). |
| D-368 | The `addons` release | `.github/workflows/addons.yml`, on a push to `main` that changes `os/kiwi/root/usr/share/egsob/addons/**`, and by hand: one zip per add-on, **`<id>-<version>.zip`**, whose files have a fixed time so that the same files give the same zip, and **`index.json`** `{"addons": [{"id", "version", "file", "sha256"}]}` on the rolling pre-release **`addons`**, as `epg` (D-311). The workflow **fails** when an add-on's files changed and its version did not. |
| D-369 | Add-on updates on the box | `egsob --update-tools` (D-196) ends with the add-ons and prints one line, **`add-ons: up to date`**, **`add-ons: <id> <version> installed`**, or why not (the line fails the run, as a tool's). For each add-on of the image whose version in `index.json` is **newer** (semantic versions) than the copy in use, it downloads the zip to `/var/lib/egsob/addons-new/`, checks its SHA-256, unpacks it (at most 4 MiB, nothing outside its folder), checks it (D-370) and moves it to **`/var/lib/egsob/addons/<id>/`**; the copy there before goes to `/var/lib/egsob/addons-previous/<id>/`. egsob loads for each add-on of the image the downloaded copy when its version is newer, else the image's, and writes **`add-on <id> <version> loaded (updated)`**. |
| D-370 | Checks of an add-on update | A new copy is used only when its manifest is valid with the **same id** and the **same account**; an add-on **with an account** may **not add a host** to `net_allow` (that needs a new image); its script **compiles** with every function that its channels and its test name, without parameters; and the function that **`[script] test`** names gives a stream **without the account**, with the box's id. When the test fails and the copy in use fails it too (the service is down), the update waits for the next day; else it is refused. `rtbf.auvio` 1.1.0 names `test = "la_trois"`, a visitor's run. |
| D-371 | Updates applied when idle | After moving a copy in place the updater writes **`/var/lib/egsob/addons/updated`**. egsob looks at that file's time **once a minute**, and when nothing plays on the screen, nothing is being watched and Settings is closed it loads the add-ons again, makes the channel list again and writes **`egsob: add-ons reloaded`**. The guide's channels are read at the next start. |
| D-372 | Add-on pages | Changes D-289 and D-362. Settings → Add-ons: **OK** on a loaded add-on opens **its page**, Left and Right still turn it on and off. The page shows the add-on's name on the left and the rows **`Enabled`** (`on`/`off`; OK, Left and Right change it), **`Version`** (`1.1.0 (updated)` or `1.0.0 (image)`) and, for an add-on with an account, the user name and **`Password`** (dots, `set`); Back returns to the Add-ons rows. The user name row is named by the manifest's optional **`[script] account_label`** (`E-mail` for Auvio; default `User name`). The category **`RTBF Auvio account`** is removed; the secrets keep their names, `auvio.username` and `auvio.password`, so a typed account stays. Its look: D-400. |
| D-373 | No Settings row on Live TV | Changes D-269. The channel list has **no `Settings` row**: Settings opens only from Home's menu (D-327). When no add-on gives a channel the list's only row is **`No channels: turn an add-on on in Settings`**. Changed by D-380. |
| D-374 | M10 wave 4 order | M10-57…M10-76, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then `release.yml` on `main`, the `addons` workflow by hand and the engineer's VM and Pi check, with the Pi check of wave 3. |
| D-375 | M11 — UI/UX revamp | The engineer's choice (2026-12-17): milestone **`M11 — UI/UX revamp`**, no due date, takes the **look** of the Base44 prototype (layout, colours, shapes, spacing ratios, motion) at **10-foot sizes** (text ≥ 32 px, rows ≥ 80 px). It shows only what the box already knows (the next programme, a programme's progress and end time, Continue-watching progress, the date, the add-on and channel counts, an image add-on's description); **nothing new is fetched**, and what the box lacks stays out (rating badges, year or runtime lines, cast, genre chips, IPTV, volume or subtitle buttons, new settings). **No regression**: every key, remote code, mouse action and journal line does what it does today unless an M11 decision changes it, and the smoke path stays (on Home, Left reaches `Home` in the sidebar, Down `Live TV`, Select opens it, Select plays). M10 stays open; its wave 5 comes after M11. |
| D-376 | Inter | Changes D-125. Both images install **`rsms-inter-fonts`** (Fedora); every screen uses **Inter**, and DejaVu Sans stays installed as the fallback. |
| D-377 | Theme | `ui/theme.slint` holds the colours, corners and focus ring every screen uses: background black, accent **`#3b82f6`**, the selected grey `#333333`, panels white at 3 %, text in four tiers, corners **18 px**; the focus is a **4 px accent ring** with a soft glow. |
| D-378 | The frame | Changes D-327's menu. Home, Live TV, Add-ons and Settings show in a frame; details, the licence screen, the guide grid, the text entry, the video and the error screen are drawn over it. **Sidebar** (420 px): a logo tile `EG` with `EGSetOpBox`, the entries with **Lucide** icons (lucide-static 1.94.0, ISC, verbatim in `ui/icons/` with `LICENSE-lucide`), the current entry on grey, and a **Sources** box: `<n> add-ons on` (the image's add-ons enabled and the Stremio add-ons on) and `<n> channels`. **Header** (150 px): the section's name in 56 px (on Live TV the group shown), Home's message under it, the clock in 56 px and the date under it (`THU 17 DEC`). **Footer**: the build line and the address, and the hint **`↑↓ NAVIGATE · OK SELECT · BACK RETURN`**. |
| D-379 | Sidebar keys | Changes D-269 and D-327. Entries: `Home`, `Live TV`, `Movies`, `Series`, `Search`, **`Add-ons`**, `Settings`. On Home the sidebar is D-327's menu. On **Live TV** Back puts the focus on the sidebar, on `Live TV`; in **Settings** Back on the categories puts it on `Settings`; in **Add-ons** Back on the rows puts it on `Add-ons`. With the focus on the sidebar: Up/Down move, OK opens the entry, Right gives the focus back to the section, **Back goes to Home** (on its `Home` entry), number keys still pick a channel. Meanwhile the section's focused row shows on grey without the ring. The mouse works on the sidebar as on the lists (D-251): hovering an entry focuses it, a left click is OK, a right click is Back. |
| D-380 | Add-ons section | Changes D-269, D-289 and D-373. **Add-ons** is a section of its own, between Search and Settings, with everything Settings → Add-ons has (D-289, D-332, D-372); Settings keeps **API keys**, **OpenSubtitles account**, **Logging** and **About**. The list's only row without channels reads **`No channels: turn an add-on on in Add-ons`**. |
| D-381 | Motion | When the sidebar's section changes, the section **fades in** (380 ms) and **rises** 24 px (520 ms). The poster **zoom** comes with the poster card (wave 2). |
| D-382 | Home, catalog and details | For wave 2: posters as cards (ring, zoom, gradient, Continue-watching progress, the title under every poster), rows with a caption `<n> titles`. Home's **banner** shows the latest Continue-watching title, else TMDB's first popular movie, filled by the details query that exists; **Play** asks its streams, **More info** opens its details. Details get the new layout; streams are still asked on Play or on an episode, listed in the new style, then Resume / Start over. Search still searches on Done; the results show in the poster grid with `<n> results for “<text>”`. Wave 2 details: D-388…D-392. |
| D-383 | Live TV and the guide | For wave 3: Live TV rows get an **initials tile** (its colour from the name), a **LIVE** badge, the next programme, a progress bar and the end time, from the stored guide, and a play symbol; the number, the name, ★ and the guide stay. The **Guide** button opens the grid from **every section**, not from the video. Wave 3 details: D-394…D-397. |
| D-384 | Settings and Add-ons pages | For wave 4: Settings shows the category list and the focused category as **one card** (icon, title, rows with labels, values and switches); the keys stay; no Save button. Add-ons: a **field card** `Add Stremio add-on` at the top (OK opens the on-screen keyboard, Done installs, `adding…` meanwhile), then one row per add-on with an initials tile, a type tag (`Box add-on` / `Stremio add-on`), the description, version and channel count of the image's add-ons (Stremio rows have none: the box does not store them), the toggle, and a **trash** on Stremio rows. Keys: OK on an image add-on opens its page and Left/Right toggle it; on a Stremio add-on OK toggles, **Right** reaches the trash, OK there removes it, Left goes back. The keyboard, the text entry, an add-on's page and the licence screen get the new style. Wave 4 details: D-400…D-403. |
| D-385 | Player and other screens | For wave 5: the OSD gets a top bar, a centre play/pause and a bottom seek bar, or on live channels the programme bar (now, until, progress); every key stays (D-248) and it still hides after 3 s; no volume, mute, subtitle or full-screen buttons. The splash, the error screen and the big pause icon get the new style. Wave 5 details: D-405 and D-406. |
| D-386 | No zap keys | Answers O-33. On the Pi (2026-12-17, log at `info`) the Bravia's **CH+/CH−** sent nothing over CEC: no `cec: key` line and no second `playing:` line; the TV keeps them for its own tuner. The engineer chose to add **no zap action**: CH± and N/P stay as in D-248. Followed by D-428. |
| D-387 | M11 wave 1 order | M11-01…M11-24, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then the engineer's VM and Pi check. |
| D-388 | Poster cards | Wave 2. Every poster is a **card** (`ui/poster.slint`): 180×270 (2:3), corners 18 px, a thin ring, a dark gradient from the bottom, its **title under it** (white when focused, grey otherwise), the blue focus ring and a **4 % zoom** over 500 ms while focused. On **Continue watching** a blue bar near the bottom shows how much was watched, from the saved position and duration (`Store::left_at`, D-335). A channel tile without a logo keeps its name inside. A row shows its title (36 px) on the left and a caption on the right, **`<n> TITLES`** (the favourites **`<n> CHANNELS`**); a grid's lines have neither. Six cards a line, two rows on screen (D-342). |
| D-389 | Home's banner | Wave 2. Over the rows, a **banner** 400 px high (`ui/banner.slint`): the title's backdrop behind gradients, a `FEATURED · MOVIE` or `FEATURED · SERIES` pill, the title, the facts line (D-330), two lines of overview, **`Play`** and **`More info`**. Its title is the latest of **Continue watching**, else **TMDB's first popular movie**; without either there is no banner. Its details come from the details query (D-330, D-345), asked once per title. While the focus is on the banner the first row shows under it; **Down** moves to the rows, which then show two at a time as before, the banner sliding up (300 ms); **Up** on the first row comes back. When the banner comes the focus goes to **`Play`**, unless it is in the menu; **Left** from `Play` reaches the sidebar, **Right** goes to `More info`; OK on `Home` in the menu focuses `Play`. |
| D-390 | The banner's buttons | Wave 2. **`More info`** opens the title's details. **`Play`** opens them too and asks the streams by itself once what it needs has come: a movie's at once with its details, a series' **episode in progress** (the season and episode of its saved media id, D-335) or else its first season's first episode, once that season's episodes come. Then as on the details: the stream list, OK on a stream, Resume / Start over (D-334, D-335, D-347). |
| D-391 | Search results | Wave 2. Changes D-331. The results show as **one grid**, six a line, with no row titles: TMDB's movies, then its series, then each Stremio catalog's titles (D-331). The header's message reads **`<n> results for “<text>”`** (`1 result for …`); `Nothing found` and the error messages stay (D-342). |
| D-392 | Details layout | Wave 2. Changes D-330's look. The details stay full screen over the frame. A **hero** on top: the backdrop (680 px) behind a left and a bottom gradient, the poster 260×390, the title 64 px bold, **one facts line**, up to three lines of overview, and **`Play`** (ringed) for a movie. Below it, from y 600, six lines of 64 px: the seasons (400 px wide) and the focused season's episodes, or the streams, or Resume / Start over; the focused line is ringed in blue, the season whose episodes have the focus is lit grey. No cast and no panel. |
| D-393 | M11 wave 2 order | M11-25…M11-39, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then the engineer's VM and Pi check. |
| D-394 | Programmes on Live TV | Wave 3. Core reads a channel's programme now on and the next one, the first that starts within a day, from the stored guide (`Store::on_air`, D-311), and how much of a programme has gone by (`Programme::share`). Nothing new is downloaded or stored. |
| D-395 | Channel rows | The engineer's choice (2026-12-20). Wave 3. Changes D-257, D-305 and D-340. **6 rows** of 120 px every 132 px (`ui/channel.slint`); ChannelUp/ChannelDown on the list move by 6. A row: the number; a 72 px **tile** with the initials (of the first two words that do not start with a small letter, or the first two letters of a single word) in one of 8 colours taken from the name; the name (40 px), the star after it (it always shows) and a red **`LIVE`** badge on **every** channel (a live channel, not a check that it is on air); under them **`<now>  ·  next: <next>`** (32 px). On the right **`until HH:MM`** over the progress bar, and a play symbol, blue on the focused row. A channel without a guide shows its name alone, in the middle. The rows are read again every minute and on a new guide, as before. |
| D-396 | Guide from every section | The engineer's choice (2026-12-20). Wave 3. Changes D-311. The **Guide** key (CEC 0x53, **G**) opens the grid over Home, Live TV, Movies, Series, Search, Add-ons and Settings, also with the focus on the sidebar, and over a title's **details** and streams; it does nothing on the text-entry screen, the licence screen and the video. The grid has the channels of the group Live TV shows. **Back** or Guide closes it onto what was shown, its focus kept; after a channel started in it, Back returns there too. An update of the add-ons (D-371) waits until the grid is closed. Changed by D-427. |
| D-397 | Guide look | Wave 3. The grid keeps its layout (8 channels, 3 hours, the programme's details at the bottom, D-311) and takes the theme (D-377): black background, 56 px heading and clock, 18 px corners, the focused programme ringed in blue, its channel on grey. The channel-number box has the theme since wave 1. |
| D-398 | M11 wave 3 order | M11-40…M11-49, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then the engineer's VM and Pi check. |
| D-399 | Why a channel did not play | The engineer's choice (2026-12-20). Wave 4. When an item (a channel or a stream) fails and its error screen shows, egsob writes **`egsob: warning: not playing: <title>: <reason>`**, once, with the reason on the screen. A word of the reason that holds an address (`…://…`) is written `<address>`, so no stream address, token or password reaches the journal. The other lines stay. |
| D-400 | Settings as a card | Wave 4. Changes D-269's look. The categories (520 px) have **Lucide** icons (`key-round`, `captions`, `scroll-text`, `info`); the focused category shows as **one card** beside them: its icon, its title (44 px) and its rows, 36 px, 80 px high every 90 px. The rows, the values, the keys, the mouse and the saving stay; there is no Save button. An **add-on's page** (D-372) is one card over the whole width, with the add-on's tile and name; its **`Enabled`** is a **switch**, or `unavailable` without a database. |
| D-401 | Add-ons page | Wave 4. Changes D-289 and D-332. **6 rows** of 120 px every 132 px (`ui/addon.slint`, `ui/addons.slint`); the page scrolls to keep the focus on screen. First **`Add Stremio add-on`**, with a field that reads `https://…/manifest.json`, or `adding…` while an add-on is being added; then the image's add-ons; then the Stremio add-ons. An add-on's row: its tile (D-395's initials and colour), its name, the tag **`Box add-on`** or **`Stremio add-on`** and its switch. The image's add-ons also show their manifest's description and **`<version> · <n> channels`**; a Stremio add-on has the **trash** and no `Remove <name>` row. |
| D-402 | Add-ons keys | The focus is the engineer's choice (2026-12-20). Wave 4. Changes D-289 and D-332. The page opens on its **first add-on**; Up reaches `Add Stremio add-on`, where OK asks for the address. On the image's add-ons OK opens the page and Left/Right turn it on or off (D-372). On a Stremio add-on OK turns it on or off, **Right** goes to the trash, OK there removes it at once and Left goes back. **Any move to a row leaves the trash**, as does Back, which goes to the sidebar. The mouse over the trash focuses it, and a left click removes. |
| D-403 | Text entry and licence look | Wave 4. Changes the look of D-276 and D-356. Both take the theme (D-377): black background, 56 px title and clock, 18 px corners, the focused key or button ringed in blue; Shift is blue while on; the text entry has the frame's footer. Their layout, keys and texts stay. |
| D-404 | M11 wave 4 order | M11-51…M11-67, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then the engineer's VM and Pi check. |
| D-405 | Player overlay | The centre symbol is the engineer's choice (2026-12-20). Wave 5. Changes D-192's look. The OSD covers the screen, over a dark gradient at the top and at the bottom. **Top:** the item's tile (D-395's initials and colour), its title (56 px), the red **`LIVE`** badge on a live stream, and the clock. **Centre:** a 240 px dark circle with **what the player does now**: a triangle while playing, two bars while paused; while paused the circle stays after the OSD hides. **Bottom:** for a film, `position / duration` over a blue seek bar with a knob; for a live channel with a guide, the programme now on and the next one, `until HH:MM` and the programme's progress (D-394), with no knob; nothing without a guide or for a live stream played on its own. The keys (D-248), the mouse (D-251) and the 3 s (D-165) stay. |
| D-406 | Splash and error screen | The loading splash is the engineer's choice (2026-12-20). Wave 5. Changes the look of D-126 and D-188. **At start:** the `EG` logo, `EGSetOpBox` and the build line. **While an item loads:** its tile, its title and **`Loading…`**. The clock is at the top right on both. The **error screen** shows a red warning sign (Lucide `triangle-alert`), the title (64 px) and the reason (40 px). Their times and keys stay. |
| D-407 | Version 0.8.0 and M11 exit | The version is the engineer's choice (2026-12-20). M11 is released as **0.8.0**, set in the workspace and the image as D-321; M10 ends with **0.9.0** (changes D-359). M11 exit: all M11 items closed **and an exit run on tag `v0.8.0`** by the engineer, on the Pi and the VM: every section, the guide, the player's overlay, the splash and the error screen show the new look; every key works as before; `vm/smoke.sh` gives `Failures: 0`. |
| D-408 | M11 wave 5 order | M11-68…M11-77, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then the exit run (D-407). |
| D-409 | A protected channel that stops | The engineer's choice (2026-12-20). When the helper stopped, or RTBF sent nothing for 40 s (D-360), mpv reported the normal end of the stream, and egsob went to the next channel without a word. A channel that plays through Widevine has no end: when it stops while it plays, egsob writes **`egsob: warning: stopped, opening again: <title>`** and **opens it again, once**. When that fails, or it stops again **within 5 minutes**, the error screen shows why for 10 s (`the channel's stream stopped`, or the reason it did not open), then the next channel plays, as after any failure (D-188). Picking a channel starts the count again. Other channels, films and streams are as before. |
| D-410 | Zapping between protected channels | Wave 5. A channel that the viewer has left is **not opened any more**: before, it could finish opening late and end the one that plays. A stream that another one replaced ends **without a warning** (before: `licence: a key is missing`). **Reasons in words** on the error screen, with the detail in brackets, as D-349: `the channel's stream cannot be read (…)`, `<host> did not answer as expected (…)`, `Google's Widevine module failed (…)`, `the channel's licence was not given (…)`, `the Widevine helper failed (…)`. |
| D-411 | Memory and journal of live streams | Wave 5. mpv keeps up to 150 MiB read ahead and 50 MiB already played of each stream, and lends the unused part of the first to the second. For a **live** stream (D-239), where nothing can be seeked, egsob sets **32 MiB and 8 MiB** when it starts; for a film mpv's defaults. On the dev box with a fast test stream mpv stayed at 305 MB with the defaults and at 182 MB with these (2026-12-20); on the Pi: D-413. At the level `warn` (D-203) mpv's **demuxer writes errors only**: its warnings can hold whole stream addresses (`keepalive request failed for '<address>'`, from `ffmpeg/demuxer`, seen on the Pi on 2026-12-16 and in the VM). The smoke test checks that no line of egsob holds an address. |
| D-412 | Uneven movement | The engineer's choice (2026-12-20). Auvio has 25 pictures a second and the Pi's output 60 Hz (D-202), so pictures cannot stay equally long. 50 Hz suits Auvio and not streams of 30 or 60; the rate is set when egsob starts. The engineer first **tries 50 Hz on the Pi** with a systemd drop-in (`SLINT_DRM_MODE=1920x1080@50`); a change is drafted only when it is clearly better (O-34). |
| D-413 | Version 0.9.0 and M10 exit | M10 is released as **0.9.0** (D-407), set in the workspace and the image as D-321. M10 exit: all M10 items closed **and an exit run on tag `v0.9.0`** by the engineer. **Pi:** La Une, Tipik and La Trois play with the engineer's account; after some minutes of La Une the frame lines (D-204) show no growing drops and egsob's memory has stopped growing; zapping between the three plays the channel picked last. **VM:** `vm/smoke.sh` gives `Failures: 0`. The engineer chose **not to watch for an hour** (2026-12-20; D-353, D-358): the full hour on the Pi and a licence renewal stay not seen; if a renewal fails, D-409 applies. |
| D-414 | M10 wave 5 order | M10-77…M10-85, then M10-87…M10-89 (D-415), then M10-86, each after the previous one merges, created after the samples were built and tested in a dry run (D-127). Then `release.yml` on `main` and the exit run (D-413). |
| D-415 | The box's clock and the Widevine helper | Found on the Pi with 0.7.0 (2026-12-20). The Pi has no clock battery: it starts with an old date, and `chrony` puts the clock right 22 to 36 s later, by about two months that day. The helper (D-354) starts about 18 s after the box. When the clock jumped after the module had started, the RTBF channels took 40 to 49 s to load and stopped about every 30 s: pieces that were downloaded within about a second reached the player some 17 s later. Three of three such starts were bad; the one where the module was installed after the jump was good, and restarting `egsob` cured it (La Une opened in 2 s). Why the module does this is not known; the network was not the cause. **A helper from before a clock jump is replaced:** when a protected channel opens, `egsob` compares how far the clock and the steady clock have gone since the helper started, and starts a new one when they differ by more than **5 s**. **Journal:** a piece of a live stream that takes longer to get than it plays is named with its download and its decryption time, at most once a minute, without addresses. Changed by D-424. |
| D-416 | M7 scope and order | The engineer's choices (2026-12-20). M7 = torrent streaming (wave 1), then the improvements (wave 2: guide over the video, fuller log, clock wait, Bravia keys), released as **0.10.0** (D-430). M8 and M9 follow. |
| D-417 | Torrent engine | `egsob-torrent` uses **librqbit 9.1.0** (Apache-2.0; its 315 crates have permissive licences) in the egsob process (D-42), with `default-features = false` and `rust-tls`. librqbit cannot forget a piece it has, so a bounded cache needs a small patch (D-431). The engine runs on its own 2-thread tokio runtime; no DHT, session or resume state is written. |
| D-418 | RAM cache | Pieces stay **in RAM only**, **256 MB** by default (setting `torrent.cache_mb`; Settings → Torrents: 128, 256, 384, 512), at least 4 pieces. The least recently used piece goes first; a piece read after it went is fetched again. Nothing is written to the microSD. A change applies to the next torrent. |
| D-419 | Upload and end | Upload **only while the torrent plays**, capped at **1 MB/s** by default (setting `torrent.upload_kb`; Settings → Torrents: 256 KB/s … 5 MB/s). One torrent plays at a time: it ends, and its RAM is freed, when the player stops or loads anything else. Normal network, no interface binding. |
| D-420 | Sources | Only **Stremio `infoHash` streams** (D-334), with `fileIdx` (the largest file when there is none) and the stream's `tracker:` sources; DHT otherwise. The "needs the torrent engine (M7)" line goes. Metadata that does not come within 60 s fails the play as `no peers`. Journal: `torrent: <file> ready`. |
| D-421 | Playing | librqbit's file stream fetches the pieces from the read point on. mpv reads the file over **HTTP on 127.0.0.1**, with Range, on a free port, under a path of 16 random bytes (like D-354); other paths get 404. |
| D-422 | Buffering overlay | While playback waits for data (mpv's `paused-for-cache`), **`Buffering… NN %`** (mpv's `cache-buffering-state`) shows in the middle of the video, for any stream, not only torrents. Nothing while it plays. |
| D-423 | VM check | `vm/smoke.sh` goes from the playing channel to Home, down to the test add-on's row (`EGSOB_SMOKE_DOWNS`, default 2), opens Big Buck Bunny, plays its third stream (the infoHash one) and waits for `stremio stream: Big Buck Bunny`, `torrent: Big Buck Bunny.mp4 ready` and `playing: Big Buck Bunny`. |
| D-424 | Clock wait | Changes D-415. The **Widevine helper starts only once the system clock is synchronised**. The UI starts as today; a protected channel picked before shows `Waiting for the clock…`. The D-415 replacement stays as a safety net. Drafted in wave 2. Settled by D-435. |
| D-425 | Fuller log | Changes D-268. **Every step writes a line at info**, with the time it took: key, screen, add-on call, stream resolved, licence, piece download and decryption, zap, guide update, torrent peers and buffer. Never addresses or secrets (D-411). Split per area in the wave 2 dry run. Settled by D-436. |
| D-426 | mpv log level | Changes D-203. mpv's level **follows the Settings level** and changes at once (error→error, warn→warn, info→info, debug→v); `EGSOB_MPV_LOG` goes. The demuxer stays at errors below debug (D-411). Settled by D-434. |
| D-427 | Guide over the video | Changes D-396. The Guide key on a live channel opens the grid with the **playing channel in a small picture in a corner**, sound kept. **OK on a channel zaps and closes the grid**; Back closes it onto the video. Size and corner settled in the wave 2 dry run. Settled by D-438. |
| D-428 | Bravia keys | The engineer sets **BRAVIA Sync → Device Control Keys → Tuning and Menu Keys** and picks the EGSetOpBox entry under the input. A Pi check then presses every key during a channel and reads the `cec: key 0xNN not mapped` lines (O-35); if CH± now arrive, D-248 already zaps. No tuner address, no key test screen, no IR receiver. |
| D-429 | Keys on a live channel | If the TV sends them (O-35): **Previous channel** returns to the channel watched before; **Info** shows the OSD with now and next; **Options** opens a small menu over the video: audio track, aspect, favourite on/off. Subtitles come with M8. Settled by D-437. |
| D-430 | Version and M7 exit | M7 is released as **0.10.0**, set in the workspace and the image as D-413. M7 exit: all M7 items closed and an exit run on tag `v0.10.0`: on the Pi a torrent plays and seeks, and egsob's memory stays within the cache plus its usual size; the VM smoke test gives `Failures: 0`. |
| D-431 | librqbit fork | The engineer's choice (2026-12-20). The patch lives on `ribeirogustavoti/rqbit` (from v9.1.0) and egsob uses it by git `rev`. A storage's read can fail with `PieceDropped`: the piece is marked missing and fetched again, a peer asking for it is not answered instead of being disconnected, and peers stay connected while a stream is open. Six files, about 160 lines, with a test; proven with a local seeder and in `egsob-torrent`'s test (whole file, seek back, middle). Offering it upstream is the engineer's call (O-36); egsob moves back to crates.io once a release has it. |
| D-432 | M7 wave 1 order and details | From the wave 1 dry run. Order: M7-01…M7-13, each after the previous one merges. `egsob-torrent`: `Memory`/`MemoryFactory` (the cache), `Engine` (`start`, `open`, `play`, `stop`), `TorrentStream` (the local URL). Core keeps one engine, started with the first torrent and started again when the limits change; `LiveResolve::start_torrent` opens a torrent on its own thread and a torrent nobody waits for any more ends at once. M7-07 crosses `egsob-core` and `egsob-app` (a new `TestSource` kind needs the app's match) with 7 files in Where, tests included, under a recorded waiver (§8). M7-02, M7-03 and M7-04 are 200 to 230 new lines with their comments, 150 to 180 lines of code each, accepted as within the cap's `~`. The Torrents category sits between OpenSubtitles and Logging. |
| D-433 | Wave 2 order | Each item after the one before merges: docs → mpv's level (D-434) → clock wait (D-435) → fuller log (D-436) → live keys (D-437) → guide over the video (D-438) → version 0.10.0 (D-430), last. Wave 2 is planned before wave 1's VM and Pi checks (the engineer's choice); those checks still come before the exit run. |
| D-434 | mpv's level and the helper's | Within D-426. When the store opens and each time Settings changes the level, egsob sets mpv's `msg-level` while it runs: error → `all=error`; warn → `all=warn,ffmpeg/demuxer=error`; info → `all=info,ffmpeg/demuxer=error`; debug → `all=v`. Without a database both log at the default, info. `EGSOB_MPV_LOG` and its code go. The **Widevine helper** follows the same level: egsob passes it when it starts the helper and sends it again, as a new helper command, when the level changes. |
| D-435 | Clock wait | Within D-424. A thread polls **`timedatectl show -p NTPSynchronized --value`** once a second until it prints `yes` (the kernel's sync flag: any time daemon, no new crate), then starts the Widevine helper (when the module is installed) and writes `clock synchronised after <s> s`. A protected channel picked before shows **`Waiting for the clock…`** on its loading splash and **opens by itself** once the clock is synchronised; Back or another channel cancels it. When `timedatectl` cannot run, egsob writes a warning and starts the helper as today. The D-415 replacement stays. |
| D-436 | Fuller log lines | Within D-425, at info, times as **`in 1.23 s`** (seconds, two decimals), never an address or a secret (D-399, D-411). **Key:** `key: <action> (remote\|keyboard\|mouse)`, e.g. `key: digit 4 (remote)`. **Screen:** `screen: <name>` each time what is shown changes (home, live tv, movies, series, search, add-ons, settings, details, guide, video, licence, entry, splash, error). **Add-on call:** `add-on <id>: <function> in 1.23 s`. **Stream resolved:** `stream resolved: <title> in 1.23 s` (yt-dlp, script, DRM check, torrent, Widevine). **Licence:** `widevine: licence in 0.45 s`, `widevine: licence renewed in 0.40 s`. **Pieces:** every 10 s while a protected stream plays, `widevine: <n> pieces, download avg 0.31 s, decryption avg 0.02 s`; the D-415 slow-piece line stays. **Zap:** `zap: <number> <name>` and, when it plays, `playing: <title> in 1.23 s` (from the key). **Guide update:** `guide ready (<n> programmes) in 3.21 s`. **Torrent:** every 10 s while a torrent plays, `torrent: <file>: <n> peers, down <x> KB/s, up <y> KB/s, cache <m> MB`. The existing lines stay as they are. |
| D-437 | Live keys | Within D-429. Two new actions: **PreviousChannel** (CEC **0x32** Previous Channel; keyboard **L**) plays the channel watched before the current one (nothing before: nothing happens); **Info** (CEC **0x35** Display Information; keyboard **I**) shows the OSD with now and next (D-405) for 3 s. Both act while a live channel plays; elsewhere they do nothing. **Options** waits for the Bravia's code (O-35) and is drafted after the Pi check. L and I type letters on the text-entry screen, as N, P, F and G do. |
| D-438 | Guide over the video | Within D-427. The Guide key while a live channel plays opens the grid over the video. The playing channel shows in a **480×270 picture, 40 px from the top and right edges**, sound kept; the grid's clock moves left of it and the grid starts below it. mpv moves the picture with its `video-margin-ratio-*` options (no new GL code); closing the grid puts it back full screen. **OK on a channel zaps and closes the grid**; **Back** or Guide closes it onto the video. The OSD stays hidden while the grid shows. Over the video the grid shows **6 rows of 80 px** (times at y 330, rows from y 380), the programme info as today (the engineer's choice, 2026-12-21). |
| D-439 | M7 wave 2 order and details | From the wave 2 dry run. Order: M7-13…M7-38, each after the previous one merges; the version (M7-38) last. mpv's level: Player `set_log_level`, Core `Playback::set_log_level` (mpv starts at info), App `Logging::follow`. The helper's level: the command `level<TAB><level>`, with no answer, and Core's `log::on_level`; the helper is told only a level it does not have yet. Clock: Core's `clock` module, `clock_synchronised()` and `widevine_waits_for_clock()`; a protected channel waits in its resolve. Fuller log, split per area: the key line names `Action::name` (`ok`, `channel up`, `digit 4`); the mouse clicks come as their own callback; the piece summary is per track and ends like D-415's line, ` (video: true)` or ` (video: false)`; `stream resolved` is written for every resolve that gives a stream. Torrent: `MemoryFactory::in_use`, `Engine::cache_in_use`, `TorrentStream::activity`. Live keys: `Action::PreviousChannel` and `Action::Info`; both, and the Guide key over the video, act only while a channel of the list plays, not an item played on its own. Picture: Player `Margins` and `set_margins`, Core `Picture` and `Playback::show_in` (pixels to shares of the window); the app scales the 480×270 picture to the window. Every item stays within one crate (no waiver). |
| D-440 | M8 scope and 0.11.0 | M8 (planned 2026-12-23): **subtitles** (tracks inside the stream, OpenSubtitles, Stremio add-ons; picker; automatic subtitle; kept files; size), **Bluetooth speakers**, and three fixes found on the Pi: the **TV turning itself back on** (D-447), the **guide picture's shape** (D-450) and **CH±** (D-451). The workspace and image version becomes **0.11.0** as the last item, as D-279. |
| D-441 | Subtitle sources | The tracks inside the stream for everything; **OpenSubtitles** (D-40) and the **subtitles of the enabled Stremio add-ons** (`/subtitles/{type}/{id}.json`) only for movies and episodes with an IMDB id (VOD and torrents), never for live channels. Languages asked: `pt-br,en,fr,nl` (D-29); a Stremio subtitle in another language is dropped. The search runs **only when the subtitles' list opens**, once per title, on its own thread. OpenSubtitles: `GET /subtitles` with `imdb_id`, or `parent_imdb_id`, `season_number` and `episode_number`, parameters sorted and lowercase; `User-Agent: EGSetOpBox v<version>`; results by downloads. `POST /download` gives the file's link; with `opensubtitles.username` and `.password` set, egsob logs in first (`POST /login`, Bearer token, the `base_url` it names). |
| D-442 | Picker | The **Options** action (keyboard **O**; the Bravia's code after the Pi check, O-35) and a **subtitles button** on the OSD (bottom right; **Down** while the OSD shows focuses it, **OK** opens the options, **Up** or **Back** leave it) open a panel over the video, 760 px wide, rows 80 px every 90 px. Its menu: **Subtitles**, **Audio**, **Audio output** (D-448). Subtitles: Off, the tracks, those found online, then a note (`Searching…`, `Downloading…`, the limit of D-444). A track picked plays at once; one found online is fetched, added to mpv (`sub-add … select`) and shown. Journal: `subtitles: <track>`, `subtitles: off`, `audio: <track>`, `subtitles: <language> (online)`. |
| D-443 | Automatic subtitle | When a movie or an episode starts, a subtitle turns on by itself **only when its sound is in a language the viewer does not read**: not pt-BR, pt, en, fr or nl, and not missing or `und`. It is the best-ranked track inside the stream, in D-29's order, pt-BR before pt. Fixed order, no Settings row. Online subtitles are never chosen by themselves. Journal: `subtitles: <language> (auto)`. |
| D-444 | No key, daily limit | Without an OpenSubtitles API key, OpenSubtitles is skipped and **nothing extra** is shown. A download refused for the daily limit (HTTP **406**, or `remaining` below 0; O-37) keeps the other sources listed and adds the note **`Daily OpenSubtitles limit reached until HH:MM UTC`** (from `reset_time_utc`); egsob writes a warning. |
| D-445 | Kept subtitle files | Fetched files are kept in **`/var/lib/egsob/subtitles`**, the **last 50** by use (a file used again moves to the front; the oldest go). Named `opensubtitles-<file id>.srt` or `stremio-<hash of the address>.srt`. A file at most 2 MiB, read within 30 s. |
| D-446 | Subtitle size | **Settings → Subtitles → Size**: **Small / Medium / Large** (about 40, 48 and 60 px at 1080p; mpv `sub-font-size` 27, 32 and 40 on its 720-pixel scale), **Medium** by default. Left and Right step, OK goes to the next and from Large back to Small. Stored in `subtitles.size`, used at once and at each start. Journal: `subtitles.size <size>`. Torrents gets its own icon (`download`), so each category has its own. |
| D-447 | TV power (changes D-249) | The TV switched off with its own remote came back on within seconds: D-249 woke it each time the adapter got an address again. Now **Image View On** goes only with the **first address after egsob starts**; later addresses send **Active Source** only, and **nothing while the TV is in standby**, until a remote key shows it is on. Journal: `cec: address <a.b.c.d>: woke the TV`, `…: active source`, `…: TV in standby, nothing sent`. Standby still pauses the player. |
| D-448 | Bluetooth speakers | A new service crate **`egsob-bluetooth`** (changes D-178: eleven service crates) uses **`bluer`** (BlueZ over D-Bus; tokio only inside that crate) and answers pairing with "just works". Core runs it on its own thread: a search lasts 10 s, the list is checked every 5 s and sent after each command. **Settings → Bluetooth**: `Search for speakers`, then up to five speakers (`Connected`, `Paired · ◀ forgets`, `New`, `Wait…`); **OK** connects (pairing and trusting first) or disconnects, **Left** forgets a paired one. **Options → Audio output**: TV, then the paired speakers; one picked connects, TV disconnects. Without an adapter the search row says `No Bluetooth`. |
| D-449 | Sound on a speaker (changes D-67) | The TV's sound stays **ALSA direct** (D-67, D-222). **PipeWire** and **WirePlumber** run as the project's own system units **`egsob-pipewire.service`** and **`egsob-wireplumber.service`**, as user egsob (not linger), with their socket in **`/run/egsob-audio`** (`PIPEWIRE_RUNTIME_DIR`, also in `egsob.service`); WirePlumber's ALSA, MIDI, v4l2 and libcamera monitors are off, so it handles Bluetooth only. The image gains `bluez` (`bluetooth.service` enabled), `pipewire` and `wireplumber`; `pipewire-alsa` stays out (D-223). When a speaker connects, mpv's `audio-device` becomes its `pipewire/bluez_output.<address>` device (tried each second until mpv lists it); when it drops, `auto`, which is ALSA. Journal: `audio output: <speaker>` or `audio output: TV`. Wi-Fi and Bluetooth share 2.4 GHz on the Pi: tried, and the Pi check decides (O-38). |
| D-450 | Guide picture's shape | On the Pi and the Bravia the guide's picture (D-438) is a **tall box**, not 480×270; the maths is right for 1920×1080. The Pi log (window size and scale factor) gives the cause (O-39); the fix is drafted after the Pi check. |
| D-451 | CH± | On the Pi, CH± switched the Bravia to its Analog input instead of changing channel: the TV handles the keys itself for a playback device. First the **Tuning and Menu Keys** setting and the EGSetOpBox entry (D-428) are checked; a fix, with the Options code (O-35), is drafted after the Pi check if still needed. |
| D-452 | M8 order | The **Pi check** first (clock-jump fix, CEC keys, PiP log, Bluetooth adapter), then: docs → TV power → PiP → CH± if needed → subtitles (inside the stream → picker and Options → OpenSubtitles → Stremio → automatic → kept files → size) → Bluetooth → VM smoke check → **0.11.0** last. Planned straight to the dry run, without a draft review (the engineer's choice, 2026-12-23). |
 
---
 
## 4. Architecture
 
### 4.1 System view
 
```
┌──────────────────────────── Sony Bravia 4K ────────────────────────────┐
│            HDMI (video/audio)            HDMI-CEC (remote keys)        │
└───────────────▲──────────────────────────────────┬─────────────────────┘
                │                                  │
┌───────────────┴──────── Raspberry Pi 4B · Fedora (KIWI image) ─────────┴┐
│  systemd: egsob.service (user egsob, DRM master on the console)         │
│  ┌──────────────────────────── egsob (Rust) ─────────────────────────┐  │
│  │ egsob-app  ── Slint UI (KMS/DRM) ── libmpv render (OpenGL ES)     │  │
│  │     │                                                             │  │
│  │ egsob-core (services, navigation state, event bus)                │  │
│  │  ├─ egsob-input     CEC (/dev/cec0) · evdev keyboard/mouse        │  │
│  │  ├─ egsob-player    libmpv wrapper, tracks, subtitles, OSD state  │  │
│  │  ├─ egsob-addons    manifests, package mgr, Rhai, repo client     │  │
│  │  ├─ egsob-resolver  yt-dlp mgmt, HLS/DASH, DRM detection          │  │
│  │  ├─ egsob-catalog   TMDB, Stremio bridge, search                  │  │
│  │  ├─ egsob-torrent   librqbit, RAM cache, HTTP stream to mpv       │  │
│  │  ├─ egsob-subtitles OpenSubtitles REST                            │  │
│  │  ├─ egsob-epg       guide data import/storage                     │  │
│  │  ├─ egsob-data      rusqlite, migrations, encrypted secrets       │  │
│  │  ├─ egsob-widevine  Google's module in a helper process (D-354)   │  │
│  │  └─ egsob-api       axum: local API + phone web remote (PIN)      │  │
│  └───────────────────────────────────────────────────────────────────┘  │
│  /var/lib/egsob: egsob.db · secret.key (0600) · addons/ · yt-dlp/       │
└─────────────────────────────────────────────────────────────────────────┘
        ▲ re-flash image (built on the laptop, D-130)   ▲ add-on index (GitHub EGSetOpBox-addons)
```
 
Process model: **single binary** (D-42); the crates above are libraries linked into `egsob-app`. Layering (D-178): `egsob-app` uses only `egsob-core`; the service crates never use each other; `egsob-core` integrates them and hands `egsob-app` only its own types. Enforced by `scripts/check-layers.sh` (D-179).
 
### 4.2 Repository layout (main repo `EGSetOpBox`)
 
```
EGSetOpBox/
├── EGSetOpBox-Chat-Master.md
├── EGSetOpBox-Code-Master.md
├── EGSetOpBox-Issue-Master.md
├── README.md  LICENSE  CLAUDE.md  .claude/settings.json
├── Cargo.toml  Cargo.lock     # workspace
├── rust-toolchain.toml  rustfmt.toml  clippy.toml
├── scripts/                   # check-limits.sh and other gate scripts
├── crates/
│   ├── egsob-app/  egsob-core/  egsob-input/  egsob-player/
│   ├── egsob-addons/  egsob-resolver/  egsob-catalog/  egsob-torrent/
│   ├── egsob-subtitles/  egsob-epg/  egsob-data/  egsob-api/  egsob-widevine/
│   ├── egsob-bluetooth/       # Bluetooth speakers through BlueZ (D-448)
├── ui/                        # .slint files, icons/ (Lucide, ISC, D-378), translations (gettext .po)
├── web-remote/                # static phone remote page served by egsob-api
├── os/kiwi/                   # KIWI description (Pi aarch64 + x86_64 VM profile); root/ overlay holds egsob.service and the udev rule (D-114)
├── os/build-image.sh          # image build on the laptop (D-130)
├── vm/                        # smoke test against the libvirt VM (D-134)
├── .github/workflows/
└── docs/                      # vm-libvirt.md (D-133), vm-libvirt-aarch64.md (D-142)
```
 
Add-on repository `EGSetOpBox-addons`: `index.json` + one folder per add-on (deferred, D-284; first-party add-ons are in `os/kiwi/root/usr/share/egsob/addons/`).
 
### 4.3 Add-on package (api 1: D-285, api 2: D-361)
 
```toml
# os/kiwi/root/usr/share/egsob/addons/<id>/manifest.toml
[addon]
id = "channel.euronews.en"      # a-z 0-9 . - only; equal to the folder's name
name = "Euronews (EN)"
version = "1.0.0"               # semantic version
api = 1                         # add-on API version
description = "Euronews live in English"   # optional
languages = ["en"]              # optional
 
[[channel]]                     # one or more
name = "Euronews (EN)"
youtube = "@euronews"           # exactly one of: url | youtube | resolve
number = 101                    # optional, for Live TV (M5)
group = "News"                  # optional, for Live TV (M5)
epg_id = "EuronewsPortuguese.fr@SD"   # optional, the channel's id in the guide feed (D-310)
 
[script]                        # required when a channel uses resolve (M4 wave 2)
entry = "main.rhai"
net_allow = ["example-broadcaster.tld"]   # hosts the script may reach over HTTPS
account = "example"             # api 2, optional: the account the script may read (D-361)
account_label = "E-mail"        # optional, with account: the user name row's name (D-372)
widevine = true                 # api 2, with account: its streams are protected (D-361)
test = "one"                    # optional: a function that checks an update (D-370)
```
 
- `[[catalog]]`, `[[stream]]`, `[[subtitles]]` and `[[stremio]]` tables are accepted and ignored until their milestone; other unknown fields are rejected (D-285).
- Stremio bridge (later): `[[stremio]] transport_url = "https://…/manifest.json"`; the core speaks the Stremio protocol (`/{resource}/{type}/{id}.json`).
- Stream results are one of: `url` (HTTP/HLS/DASH), `yt:<handle>`, `magnet:`/infohash (→ torrent engine).
- Rhai host API and limits: D-287, D-361.
- Updates of the image's add-ons: the release `addons` with `index.json` (`id`, `version`, `file`, `sha256`), checked before use (D-368…D-370). Third parties' add-ons stay deferred with D-16 and D-48 (D-284).
### 4.4 Data (SQLite, sketch)
 
`settings`, `secrets` (encrypted values), `addons`, `channels` (number, group, favourite), `groups`, `epg_programmes`, `watch_progress`, `history`, `remote_tokens` (phone pairing), `schema_migrations`.
 
### 4.5 Playback paths
 
- **YouTube live/VOD:** add-on → `yt:<id>` / channel identity → resolver (yt-dlp) → mpv.
- **Broadcaster HLS/DASH:** add-on (optional Rhai) → current URL → DRM check → mpv.
- **Torrent:** stream add-on → magnet/infohash → librqbit (RAM cache) → local HTTP stream → mpv.
- **Subtitles:** OpenSubtitles (IMDb/TMDB ID or file hash) → `.srt` → mpv `sub-add`.
---
 
## 5. Toolchain and environments
 
| Purpose | Tool |
|---|---|
| Language | Rust, edition 2024, toolchain = Fedora 44's rustc (D-44) |
| UI | Slint (GPLv3), LinuxKMS backend, FemtoVG renderer (D-43) |
| Player | libmpv (Fedora/RPM Fusion) |
| HTTP | axum, reqwest |
| DB | rusqlite (+ migrations) |
| Scripting | Rhai |
| Torrent | librqbit |
| YouTube | yt-dlp (self-managed copy) |
| CEC | Linux CEC API (`/dev/cec0`), `cec-ctl` from v4l-utils for diagnostics |
| OS image | KIWI NG (Fedora descriptions as reference); Pi boot needs the first partition FAT, bootable |
| Delivery | KIWI image with the embedded `egsob` binary, built on the laptop; updates by re-flashing (D-113, D-130, D-143) |
| CI | GitHub Actions (arm64 runners) |
| VMs | libvirt domain `egsob` on the laptop (x86_64, D-133; smoke tests with `vm/smoke.sh`); aarch64 QEMU TCG VM (image validation, slow); CEC simulated with the kernel `vivid` driver |
| Real hardware | Pi 4B on the Bravia (video decode, CEC, performance) |
 
---
 
## 6. Constraints and known risks
 
- Fedora's Pi video acceleration is limited; HEVC hardware decode depends on the upstream Pi HEVC driver. Plan for 1080p H.264.
- KMS/DRM without a compositor: the UI and mpv must share one GL context (libmpv render API inside Slint) — not validated yet (the M0 spike was not run, D-119).
- yt-dlp breaks when YouTube changes; mitigated by self-update (D-19). YouTube also changes how it serves streams: since 2026-12 the live comes as separate video and audio (D-231).
- Re-flashing for every update (D-113) wipes `/var/lib/egsob` (database, secret key, add-ons) unless it is backed up first; secrets left without their key are deleted (D-266).
- The built image file and the microSD hold admin's password hash (D-273): keep image files on the laptop and do not publish them.
- The Pi root partition is not grown to the card size (D-135); space is limited to the image's root size.
- microSD write endurance: no torrent disk cache; consider volatile journald later if needed.
- OpenSubtitles free quota is limited per day.
- Legal: the torrent engine and Stremio bridge are content-agnostic; the box ships no infringing sources.
- At 1080p60 (D-202) mpv's default render settings keep the Pi's v3d GPU too busy, and 11–18 % of the frames are dropped at the display (D-221); `profile=fast` (D-228) did not stop the stutter on the TV (D-240); wave 8 stops the render wait and reports buffer swaps (D-241, D-242).
- The Pi has no RTC: the clock starts at systemd's built-in epoch and jumps when chrony syncs, so early journal times are wrong (D-221).
- The Pi has 2 GB RAM (D-201), with a 256 MiB CMA pool.
- With `terminal=yes` (D-203) mpv opens `/dev/tty` (tty1) and installs terminal signal handlers; `input-terminal=no` keeps it from reading the terminal.
- The images carry a patched `mpv-libs` (D-217) until Fedora ships the fence-leak fix (D-215); each Fedora mpv update needs a rebuild of it.
- Which CEC codes the Bravia remote sends (its BACK button in particular) is not known until the wave 1 Pi run of M2 (D-255, O-30); CEC 1.4 has no Back code, and Exit is mapped to Back (D-248).
---
 
## 7. Open decisions (resolve with the engineer — do not assume)
 
| # | Question | Resolve in |
|---|---|---|
| O-01 | ~~Exact Fedora release number for "N-1".~~ **Resolved → D-03 (Fedora 44).** | — |
| O-02 | ~~Process model.~~ **Resolved → D-42 (single binary).** | — |
| O-03 | ~~Slint renderer on KMS/DRM.~~ **Resolved → D-43 (FemtoVG).** | — |
| O-04 | mpv hwdec policy on Fedora 44/Pi. Spike must check: whether Fedora's kernel exposes the Pi H.264 (`v4l2m2m-copy`) and HEVC (`drm-copy`) decoders; that `hwdec=auto` is **not** used (its whitelist skips both and falls back to software silently); whether yt-dlp should prefer H.264 ≤1080p, since YouTube usually serves VP9/AV1, which the Pi 4 can't decode in hardware. | ~~M0 spike~~ Closed without findings (D-119) |
| O-05 | ~~Rust edition and MSRV.~~ **Resolved → D-44 (edition 2024, Fedora 44 rustc).** | — |
| O-06 | ~~Device access.~~ **Resolved → D-45 (libseat + logind).** | — |
| O-07 | ~~Rhai host API and limits.~~ **Resolved → D-46 (Minimal + HTML).** | — |
| O-08 | ~~EPG sources.~~ **Resolved → D-47 (own CI guide + add-on override).** | — |
| O-09 | ~~Add-on signing.~~ **Resolved → D-48 (sha256 only).** | — |
| O-10 | ~~yt-dlp updates.~~ **Resolved → D-49 (stable binary, verified swap, boot + daily).** | — |
| O-11 | ~~Auvio live DRM.~~ **Resolved → D-50 (M0 spike decides; login → `api = 2` cookies).** | — |
| O-12 | ~~VM smoke test definition.~~ **Resolved → D-51 (scripted + checklist, run by the engineer).** | — |
| O-13 | ~~Exact rustc version in Fedora 44.~~ **Resolved → 1.99.1** (Fedora 44 updates, 2026-10-19, from the Fedora package pages). Later drift is caught by the M0-08 CI check (D-77). | — |
| O-14 | ~~Tool availability.~~ **Resolved:** Fedora 44 ships `tokei` 15.0.0 (JSON output built in; Slint is in tokei's language list, and M0-06's AC verifies the Fedora build counts `.slint`) and `ShellCheck` 0.11.0; `lizard` is not packaged (→ pip, D-78). | — |
| O-15 | Slint and `libmpv2` crate versions for M0-11 (latest stable Slint last seen: 1.18.1, 2026-09-21) and their MSRV against 1.99.1. Verify at M0-11 drafting. | Closed without findings (D-119) |
| O-16 | Public sample URLs for M0-12 (D-95) and the YouTube channel identities of Euronews, Jovem Pan News, DW News and Revista Oeste. The planning chat researches them; the engineer approves before the issue is created. | Closed without findings (D-119) |
| O-17 | ~~VM hostname changes from `egsob` to `fedora`.~~ **Resolved → D-140** (initial-setup empties `/etc/hostname`). | — |
| O-18 | ~~Keyboard source in M1.~~ **Resolved → D-190** (Slint key events). | — |
| O-19 | ~~mpv package names and repository for Fedora 44.~~ **Resolved → D-155** (`mpv-libs`, `mpv-devel` from Fedora). | — |
| O-20 | ~~Whether the libmpv render API needs `unsafe`, and in which crate.~~ **Resolved → D-180** (`khronos-egl`, no `unsafe`); version → D-156. | — |
| O-21 | ~~`test-media.toml` format.~~ **Resolved → D-186.** | — |
| O-22 | ~~yt-dlp at boot: ordering, user, offline.~~ **Resolved → D-196.** | — |
| O-23 | ~~Item split of wave 7.~~ **Resolved → D-238.** | — |
| O-24 | ~~The frame-statistics limit for "smooth".~~ **Closed → D-228** (smooth playback is not an M1 exit criterion). | — |
| O-25 | Whether the M1 exit run checks any keys on the VM (virt-manager), where the keymap crash (D-208) has not been reported. | Before the exit run |
| O-26 | ~~Causes of the missing sound, the HLS `Raw(-17)` and the stutter.~~ **Resolved → D-221, D-222, D-228.** | — |
| O-27 | ~~Why BBB over HTTP stopped after 22 s on the Pi (2026-12-09).~~ **Resolved → D-240** (not reproduced). | — |
| O-28 | The exact journal line and cause of the `Read-only file system` preset error reported for `egsob-hostname.service`. | VM check before its item is drafted |
| O-29 | Whether `/dev/cec0` on the Pi is the adapter of HDMI 0, where the Bravia is (D-68): `cec-ctl -d /dev/cec0` shows a physical address other than f.f.f.f with the TV on. | M2 wave 1 Pi run |
| O-30 | Which CEC user control codes the Bravia remote sends for BACK, OK and the playback keys (the `not mapped` lines of D-255). | M2 wave 1 Pi run |
| O-31 | When to remove the VM image's pre-added test Stremio add-on (the `EGSOB_STREMIO_ADDON` drop-in and its smoke checks, D-345). | At the engineer's request |
| O-32 | Whether Arte live can be added (D-359): its own service refused it for Belgium at each check on 2026-12-16 (18:31, 18:46, 19:01). If it opens for some programmes: French, number 7, group `Belgique`. | At the engineer's request |
| O-33 | ~~Whether the Bravia sends CH+/CH− over CEC.~~ **Resolved → D-386** (it does not). | — |
| O-34 | Whether 50 Hz makes Auvio's movement clearly better on the Bravia, and what it does to streams of 30 and 60 pictures a second (D-412). | The engineer's try on the Pi |
| O-35 | Which CEC codes the Bravia sends with **Tuning and Menu Keys** (D-428): Options and CH±; whether Previous channel and Info come as 0x32 and 0x35 (D-437). | Pi check after M7 wave 2 |
| O-36 | Whether to offer the librqbit patch (D-431) upstream, and when. | The engineer |
| O-37 | What OpenSubtitles answers once the daily download limit is used up: it is not documented; egsob takes HTTP 406 or `remaining` below 0 (D-444). | The first time it happens |
| O-38 | Whether the Pi 4's Bluetooth comes up on Fedora 44 (`hci0`; Fedora ships no `BCM4345C0` `.hcd` patch, only the Wi-Fi files) and whether a speaker plays smoothly with Wi-Fi on 2.4 GHz (D-449). | M8 Pi check |
| O-39 | Why the guide's picture is a tall box on the Pi and the Bravia (D-450): the window size and scale factor egsob sees there. | M8 Pi check |
 
---
 
## 8. Milestones, epics, features and item titles
 
Item titles follow the Issue Master title format. Bodies are drafted just in time (Issue Master §1). Titles are a starting backlog and can be split or merged when drafted.
 
### M0 — Foundations & spikes
 
Prerequisite (not an issue): the engineer creates the empty repo; settings per D-52. Exit criteria: D-71. No due date. Milestone reopened after Phase A (D-88).
 
Items are listed **in implementation order** (phases A → G). `Deps` names the items that must be merged first (for spikes: findings merged). Epic in brackets.
 
**Phase A — Repo & gate**
 
| ID | Title | Epic | Deps |
|---|---|---|---|
| M0-01 | `Repo — add master files, README, GPL-3.0 licence and Claude Code config` (one-off cap waiver, Issue Master §5.3) | E0.1 | repo created |
| M0-30 | `Docs — record wave A planning decisions` | E0.1 | 01 |
| M0-02 | `Workspace — scaffold Cargo workspace with all 12 egsob-* crates` (one-off cap waiver; fills README Build section) | E0.1 | 30 |
| M0-03 | `Workspace — pin rust-toolchain.toml to the Fedora 44 rustc` | E0.1 | 02 |
| M0-04 | `Workspace — add rustfmt and clippy configuration` | E0.1 | 02 |
| M0-05 | `Gate — clippy.toml and workspace lints for cognitive complexity ≤15` | E0.2 | 04 |
| M0-06 | `Gate — code limits script (300 code lines, CCN ≤15, no inline tests)` | E0.2 | 02 |
| M0-07 | `CI — fmt, clippy and test workflow on arm64 runner` | E0.2 | 03, 04 |
| M0-08 | `CI — check rust-toolchain.toml matches the Fedora 44 rustc` | E0.2 | 07 |
| M0-09 | `CI — run code limits script in the PR workflow` | E0.2 | 06, 08 |
| M0-10 | `CI — shellcheck on all shell scripts` | E0.2 | 09 |
 
**Phase B — Spikes** (D-70: code PR closed unmerged; findings PR merges `docs/spikes/` + Chat Master). Order and rules: D-89…D-99. **Closed as not planned (D-119).**
 
| ID | Title | Epic | Deps |
|---|---|---|---|
| M0-31 | `Docs — record wave B planning decisions` (D-99) | E0.1 | 10 |
| M0-12 | `Spike — hardware video decode reality check on Fedora/Pi` (resolves O-04; D-95) | E0.6 | 31 |
| M0-11 | `Spike — Slint on KMS/DRM with libmpv render in one GL context as egsob via logind` (D-96; one-off cap waiver: 5 files in Where — spike Cargo.toml, main.rs, spike-only workflow, findings doc, Chat Master) | E0.6 | 12 |
| M0-13 | `Spike — kernel CEC key events from the Bravia remote` (D-97) | E0.6 | 11 |
| M0-14 | `Spike — RTBF Auvio live streams check (DRM, login, stream format)` (settles D-50; D-98) | E0.6 | 13 |
 
**Phase C — Image base & VM** (before the app, so runtime issues can be smoke-tested). Order and rules: D-104…D-109.
 
| ID | Title | Epic | Deps |
|---|---|---|---|
| M0-32 | `Docs — record wave C planning decisions` | E0.1 | 31 |
| M0-15 | `KIWI — Fedora aarch64 description with Pi firmware and FAT boot partition` (D-105) | E0.4 | 32 |
| M0-33 | `KIWI — import Wi-Fi credentials from a boot-partition file` (D-106; first Pi boot) | E0.4 | 15 |
| M0-16 | `KIWI — x86_64 profile for the smoke-test VM` | E0.4 | 33 |
| M0-17 | `VM — x86_64 KVM VM script for smoke tests` (D-107) | E0.5 | 16 |
| M0-18 | `VM — vivid CEC emulation setup` | E0.5 | 17 |
| M0-19 | `VM — smoke test script (start egsob, send CEC keys, check journal, screenshot)` (D-108) | E0.5 | 18 |
| M0-34 | `KIWI — use the HDMI console (tty1) on the Pi` (#45; D-68, D-105) | E0.4 | 19 |
 
**Phase D — App & image files.** Order and rules: D-113…D-127 (part 2 order: D-120).

| ID | Title | Epic | Deps |
|---|---|---|---|
| M0-35 | `Docs — record wave D planning decisions` (#47) | E0.1 | 34 |
| M0-35a | `Docs — retarget pi-setup for KIWI image spike runs` (#48; split from M0-35 for the cap) | E0.1 | 35 |
| M0-36 | `App — build info (git short hash, build date) via build.rs` (#50; D-118) | E0.1 | 19 |
| M0-38 | `Docs — record wave D part 2 decisions` | E0.1 | 35a, 36 |
| M0-39 | `CI — install Slint build dependencies in the gate job` (D-125) | E0.2 | 38 |
| M0-40 | `KIWI — runtime libraries and fonts for egsob` (D-125) | E0.4 | 39 |
| M0-21 | `KIWI — egsob user, egsob.service unit, enabled at boot` (D-121…D-123) | E0.3 | 40 |
| M0-22 | `KIWI — udev rule for /dev/cec0 in the image overlay` (D-124) | E0.3 | 21 |
| M0-20 | `App — placeholder Slint screen with name, version, build info and clock on KMS` (D-121, D-126) | E0.1 | 22, 36 |
| M0-41 | `Docs — record wave E planning decisions` | E0.1 | 20 |
| M0-42 | `KIWI — UEFI-only VM disk, admin SSH keys and masked systemd-repart` (D-135) | E0.4 | 41 |
| M0-37 | `CI — build the aarch64 release binary on tag` (D-131; moved from Phase E) | E0.2 | 42 |
| M0-43 | `Image — egsob inside both images, built on the laptop by os/build-image.sh` (D-130, D-132) | E0.4 | 37 |
| M0-44 | `Docs — run the EGSetOpBox VM in virt-manager` (D-133) | E0.5 | 43 |
| M0-45 | `VM — smoke test against the libvirt VM` (D-134) | E0.5 | 44 |

**Phase E — Pi image & release.** Order and rules: D-137…D-143.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M0-46 | `Workspace — bump the Rust toolchain pin to Fedora 44's 1.100.0` (D-77, D-85) | E0.1 | 45 |
| M0-47 | `Docs — record wave F planning decisions` | E0.1 | 46 |
| M0-48 | `Image — fix the cleanup in os/build-image.sh` | E0.4 | 47 |
| M0-49 | `VM — working vivid CEC round-trip in the smoke test` (D-138, D-139) | E0.5 | 48 |
| M0-27 | `KIWI — keep the egsob hostname after initial-setup` (D-140; plus a network check on the Pi) | E0.4 | 49 |
| M0-26 | `KIWI — enable RPM Fusion free with ffmpeg and ffmpeg-libs` (D-141) | E0.4 | 27 |
| M0-29 | `Docs — run the Pi image in an aarch64 libvirt VM` (D-142) | E0.5 | 26 |

M0-28 is removed (D-143).

**Phase G — M0 close-out.** Order and rules: D-144…D-152. Documentation only.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M0-50 | `Docs — record wave G planning decisions` | E0.1 | 29 |
| M0-51 | `Docs — rewrite Chat Master decision rows to their final text` (D-147) | E0.1 | 50 |
| M0-52 | `Docs — Code and Issue Master cleanup (spike rules, §5 order, exemplars)` (D-148, D-149) | E0.1 | 51 |
| M0-53 | `Docs — README status, image build, flashing and VM pointers` (D-150) | E0.1 | 52 |
| M0-54 | `Docs — remove pi-setup.md and the CEC spike script` (D-148, D-151) | E0.1 | 53 |

Release step (engineer, not an issue): the M0 exit run on tag `v0.1.0` (D-146), after M0-54 merges.

### M1 — Player core

Exit criteria: D-154. No due date. Decisions: D-153…D-243. Items are listed **in implementation order**; titles are a starting backlog and can be split or merged when drafted. Items that cross crate boundaries (e.g. M1-06, M1-08) are split or get a recorded waiver when drafted.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M1-01 | `Docs — record M1 planning decisions and M0 exit results` (wave 1, D-173) | E1.0 | — |
| M1-02 | `KIWI — libmpv in both images` (D-155, D-172) | E1.0 | 01 |
| M1-03 | `CI — mpv-devel in the gate and release jobs` (D-155) | E1.0 | 02 |
| M1-17 | `Docs — record M1 wave 2 planning decisions` (D-177) | E1.0 | 03 |
| M1-04 | `Player — libmpv wrapper crate egsob-player` (D-156, D-158, D-159, D-174) | E1.1 | 17 |
| M1-05 | `Player — expose time, duration, pause and track list` (D-166, D-174, D-175) | E1.1 | 04 |
| M1-18 | `Docs — record M1 wave 3a planning decisions and the layering rule` (D-178…D-183) | E1.0 | 05 |
| M1-19 | `Gate — layering check script in CI` (D-179) | E1.0 | 18 |
| M1-06a0 | `Player — render error variant` (D-180) | E1.2 | 19 |
| M1-06a | `Player — libmpv OpenGL render context` (D-157, D-180) | E1.2 | 06a0 |
| M1-06b | `Core — playback facade with video surface` (D-181) | E1.2 | 06a |
| M1-06c | `App — libmpv video under the Slint UI` (D-182) | E1.2 | 06b |
| M1-20 | `Player — turn off mpv's built-in Lua scripts` (#125, D-184) | E1.1 | 06c |
| M1-21 | `Docs — record M1 wave 3b planning decisions` (D-184…D-189) | E1.0 | 20 |
| M1-22 | `Docs — VM OpenGL on hosts with two GPUs` (D-185) | E1.5 | 21 |
| M1-07 | `KIWI — test-media list and /srv/egsob-media drop folder` (D-161…D-163, D-186) | E1.2 | 22 |
| M1-08p | `Player — playback events` (D-187) | E1.1 | 07 |
| M1-08a | `Core — test-media list` (D-186) | E1.2 | 08p |
| M1-08b | `Core — load media and report playback events` (D-187) | E1.2 | 08a |
| M1-08c1 | `UI — splash, video and error screens` (D-188) | E1.2 | 08b |
| M1-08c2 | `App — auto-play of the test list` (D-160, D-188) | E1.2 | 08c1 |
| M1-23 | `Docs — record M1 wave 4 planning decisions` (D-190…D-194) | E1.0 | 08c2 |
| M1-24 | `Core — playback controls and state` (D-193) | E1.1 | 23 |
| M1-11 | `Input — keyboard player keys` (D-164, D-190, D-191) | E1.3 | 24 |
| M1-09a | `UI — OSD bar and pause icon` (D-165, D-192) | E1.2 | 11 |
| M1-09b | `App — OSD content and 3 s hide` (D-165, D-191, D-192) | E1.2 | 09a |
| M1-10 | `App — ±10 s and ±30 s seek keys` (D-164, D-191) | E1.2 | 09b |
| M1-25 | `Docs — record M1 wave 5 planning decisions` (D-195…D-200) | E1.0 | 10 |
| M1-12 | `Resolver — download with SHA-256 check` (D-49, D-196, D-199) | E1.4 | 25 |
| M1-26 | `Resolver — unpack deno from its zip` (D-195, D-199) | E1.4 | 12 |
| M1-15 | `Resolver — YouTube channel identity to live stream` (D-168, D-198) | E1.4 | 26 |
| M1-13a | `Resolver — atomic swap, previous copy and hash file` (D-197) | E1.4 | 15 |
| M1-13b | `Resolver — tool release files, paths and outcomes` (D-195, D-196) | E1.4 | 13a |
| M1-13c | `Resolver — tool update with self-test` (D-49, D-196, D-197) | E1.4 | 13b |
| M1-27 | `Core — tool update service` (D-178, D-196) | E1.4 | 13c |
| M1-28 | `App — egsob --update-tools` (D-196) | E1.4 | 27 |
| M1-14 | `KIWI — tool update service and timer (boot and daily)` (D-49, D-196) | E1.4 | 28 |
| M1-29 | `Docs — record M1 wave 6a planning decisions` (D-201…D-214) | E1.0 | 14 |
| M1-30 | `KIWI — 1920x1080 output mode in both images` (D-202) | E1.2 | 29 |
| M1-31 | `KIWI — restore the hostname when /etc/hostname is blank` (D-207) | E1.0 | 30 |
| M1-32 | `Player — mpv messages on stderr with a log level` (D-203, D-213) | E1.1 | 31 |
| M1-33 | `Player — frame statistics` (D-204, D-213) | E1.1 | 32 |
| M1-34 | `Core — mpv log level, stop and frame statistics` (D-203, D-204, D-213) | E1.1 | 33 |
| M1-35 | `App — stop a failed item and ignore repeated failures` (D-205) | E1.2 | 34 |
| M1-36 | `App — live items move on after 5 minutes` (D-206) | E1.2 | 35 |
| M1-37 | `App — frame statistics in the journal` (D-204) | E1.2 | 36 |
| M1-38 | `Docs — record the mpv fence-leak decisions` (D-215…D-218) | E1.0 | 37 |
| M1-39 | `KIWI — raise egsob's open-file limit` (D-216) | E1.1 | 38 |
| M1-40 | `CI — build patched mpv-libs RPMs` (D-217) | E1.1 | 39 |
| M1-41 | `KIWI — patched mpv-libs in both images` (D-155, D-216, D-217) | E1.1 | 40 |
| M1-42 | `Docs — record M1 wave 6b planning decisions` (D-221…D-230) | E1.0 | 41 |
| M1-43 | `KIWI — alsa-utils in both images` (D-224) | E1.0 | 42 |
| M1-44 | `KIWI — HDMI sound through /etc/asound.conf` (D-222) | E1.1 | 43 |
| M1-45 | `KIWI — keep pipewire-alsa out of both images` (D-223) | E1.1 | 44 |
| M1-46 | `KIWI — mask dnf-makecache.timer in both images` (D-225) | E1.0 | 45 |
| M1-47 | `KIWI — tools update creates /var/lib/egsob` (D-226) | E1.4 | 46 |
| M1-48 | `Player — render with mpv's fast profile` (D-228) | E1.1 | 47 |
| M1-49 | `Docs — record M1 wave 7 planning decisions` (D-231…D-239) | E1.0 | 48 |
| M1-50 | `App — log the item that starts playing` (D-236) | E1.2 | 49 |
| M1-51 | `Resolver — live streams with separate video and audio` (D-231) | E1.4 | 50 |
| M1-52 | `Player — load a video with an external audio track` (D-232) | E1.1 | 51 |
| M1-53 | `Core — YouTube items in the test list` (D-233; cap waiver: crosses `egsob-core` and `egsob-app` with 6 files in Where, Issue Master §5.3) | E1.2 | 52 |
| M1-54 | `Core — resolve a live channel in the background` (D-234) | E1.4 | 53 |
| M1-55 | `App — play YouTube live items` (D-235) | E1.2 | 54 |
| M1-56 | `Player — tell live streams by seekability` (D-239) | E1.1 | 55 |
| M1-57 | `Core — live state of the playing item` (D-239) | E1.1 | 56 |
| M1-58 | `App — live items by the live state` (D-239) | E1.2 | 57 |
| M1-59 | `KIWI — Euronews YouTube live in the test list` (D-233) | E1.2 | 58 |
| M1-16 | `VM — smoke checks for libmpv, yt-dlp and playback` (D-169, D-212, D-237) | E1.5 | 59 |
| M1-60 | `Docs — record M1 wave 8 planning decisions` (D-240…D-243) | E1.0 | 16 |
| M1-61 | `Player — draw frames without waiting for their display time` (D-241) | E1.1 | 60 |
| M1-62 | `Player — report buffer swaps to mpv` (D-242) | E1.1 | 61 |
| M1-63 | `Core — pass buffer swaps to the player` (D-242) | E1.1 | 62 |
| M1-64 | `App — report each presented frame to mpv` (D-242) | E1.2 | 63 |

Epics: E1.0 Setup · E1.1 Player · E1.2 Player UI · E1.3 Keyboard · E1.4 yt-dlp · E1.5 Smoke test. `Player — play URL from command line on the TV` is dropped (D-160).

Wave 6b: M1-42…M1-48 (D-230). Wave 7: M1-49…M1-59 and M1-16 (D-238); its Pi run: D-240. Wave 8: M1-60…M1-64 (D-243); then one Pi run, after which the hostname item (O-28) and the D-228 redraw cap, if needed, are added when drafted. Release step (engineer, not an issue): the M1 exit run on tag `v0.2.0` (D-154), after those.

### M2 — Input

Exit criteria: D-245. No due date. Decisions: D-244…D-259. Items are listed **in implementation order**; titles are a starting backlog and can be split or merged when drafted.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M2-01 | `Docs — record M2 planning decisions` (D-244…D-256) | E2.0 | — |
| M2-02 | `Input — CEC messages the box reacts to` (D-246) | E2.1 | 01 |
| M2-03 | `Input — open the CEC adapter and read its inputs` (D-246) | E2.1 | 02 |
| M2-04 | `Input — make the box the TV's active source` (D-249) | E2.1 | 03 |
| M2-05 | `Core — unified action bus` (D-247, D-248) | E2.2 | 04 |
| M2-06 | `Core — read the TV remote on its own thread` (D-246, D-247, D-249, D-255) | E2.1 | 05 |
| M2-07 | `App — keyboard keys as actions` (D-247, D-248) | E2.2 | 06 |
| M2-08 | `App — TV remote actions and standby` (D-247, D-249) | E2.1 | 07 |
| M2-09 | `VM — egsob claims vivid's box-side CEC adapter` (D-254) | E2.4 | 08 |
| M2-10 | `Docs — record M2 wave 2 planning decisions` (D-257…D-259) | E2.0 | 09 |
| M2-11 | `Core — the box's IPv4 address` (D-258) | E2.3 | 10 |
| M2-12 | `App — no 5-minute move-on for live items` (D-253) | E2.3 | 11 |
| M2-13 | `UI — test-list screen` (D-250, D-257) | E2.3 | 12 |
| M2-14 | `App — start on the list; OK plays, Back returns` (D-248, D-250, D-252) | E2.3 | 13 |
| M2-15 | `App — show the box's address on the list` (D-258) | E2.3 | 14 |
| M2-16 | `UI — mouse pointer, hover and click` (D-251) | E2.2 | 15 |
| M2-17 | `VM — smoke test starts playback with a CEC Select` (D-252) | E2.4 | 16 |

Epics: E2.0 Setup · E2.1 CEC · E2.2 Mouse & unified actions · E2.3 Focus navigation · E2.4 Smoke test.

Wave 1: M2-01…M2-09 (D-256). Wave 2: M2-10…M2-17 (D-259). Release step (engineer, not an issue): the M2 exit run on tag `v0.3.0` (D-245), after wave 2.

### M3 — Data & settings

Exit criteria: D-261. No due date. Decisions: D-260…D-281. Items are listed **in implementation order**.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M3-01 | `Docs — record M3 planning decisions` (D-260…D-273) | E3.0 | — |
| M3-02 | `Image — first boot needs only c` (D-273) | E3.0 | 01 |
| M3-03 | `Build — SQLite from Fedora in CI, release and images` (D-262) | E3.1 | 02 |
| M3-04 | `Data — open the database and run migrations` (D-263) | E3.1 | 03 |
| M3-05 | `Data — schema 1` (D-264) | E3.1 | 04 |
| M3-06 | `Data — create and read the key file` (D-265) | E3.2 | 05 |
| M3-07 | `Data — encrypted secret store` (D-266) | E3.2 | 06 |
| M3-08 | `Data — settings store` (D-263) | E3.1 | 07 |
| M3-09 | `Core — store for settings and secrets` (D-267) | E3.1 | 08 |
| M3-10 | `Core — log lines through tracing` (D-268) | E3.3 | 09 |
| M3-11 | `App — tracing on stderr with the level from settings` (D-267, D-268) | E3.3 | 10 |
| M3-12 | `App — log through tracing instead of eprintln` (D-268) | E3.3 | 11 |
| M3-13 | `Core — log through tracing instead of eprintln` (D-268) | E3.3 | 12 |
| M3-14 | `VM — smoke check for the database and the key` (D-271) | E3.4 | 13 |
| M3-15 | `VM — smoke data check passes the stat format whole` (D-271) | E3.4 | 14 |
| M3-16 | `Docs — record M3 wave 2 decisions` (D-274, D-275) | E3.0 | 15 |
| M3-17 | `UI — settings screen with categories` (D-274) | E3.5 | 16 |
| M3-18 | `App — Settings row opens the settings screen` (D-269) | E3.5 | 17 |
| M3-19 | `App — settings screen follows the mouse` (D-251, D-269) | E3.5 | 18 |
| M3-20 | `App — About category and the log level shown` (D-274) | E3.5 | 19 |
| M3-21 | `App — Logging category changes the level` (D-268, D-274) | E3.5 | 20 |
| M3-22 | `App — API keys and OpenSubtitles account show their status` (D-274) | E3.5 | 21 |
| M3-23 | `Docs — record M3 wave 3 decisions` (D-276…D-278) | E3.0 | 22 |
| M3-24 | `App — tick helpers in their own module` (D-278) | E3.5 | 23 |
| M3-25 | `UI — text-entry screen with the on-screen keyboard` (D-276) | E3.5 | 24 |
| M3-26 | `App — OK on a secret's row opens the text-entry screen` (D-270, D-276) | E3.5 | 25 |
| M3-27 | `App — arrows move on the on-screen keyboard` (D-276) | E3.5 | 26 |
| M3-28 | `App — typing with the on-screen keyboard and the remote's digits` (D-270, D-277) | E3.5 | 27 |
| M3-29 | `App — typing with a USB keyboard` (D-270, D-276) | E3.5 | 28 |
| M3-30 | `App — the mouse on the on-screen keyboard` (D-251, D-276) | E3.5 | 29 |
| M3-31 | `App — Clear rows remove the API keys` (D-277) | E3.5 | 30 |
| M3-32 | `Workspace — version 0.4.0 for the M3 exit tag` (D-279) | E3.0 | 31 |
| M3-33 | `UI — settings values never cover their labels` (D-280) | E3.5 | 32 |
| M3-34 | `Image — ship deno and yt-dlp in the images` (D-281) | E3.0 | 33 |

Epics: E3.0 Setup · E3.1 Database · E3.2 Secrets · E3.3 Logging · E3.4 Smoke test · E3.5 Settings UI (waves 2–3).

Wave 1: M3-01…M3-15 (D-272). Wave 2: M3-16…M3-22 (D-275). Wave 3: M3-23…M3-31 (D-278). Then M3-32 (D-279), M3-33 (D-280) and M3-34 (D-281). Release step (engineer, not an issue): the M3 exit run on tag `v0.4.0` (D-261), after wave 3; result: D-293.

### M4 — Add-on system

Exit criteria: D-283. No due date. Decisions: D-282…D-300. Items are listed **in implementation order**.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M4-01 | `Docs — record M4 planning decisions` (D-282…D-293) | E4.0 | — |
| M4-02 | `UI — wider settings category column` (D-290) | E4.4 | 01 |
| M4-03 | `Addons — parse and check manifest.toml` (D-285) | E4.1 | 02 |
| M4-04 | `Addons — read the add-ons folder` (D-284, D-286) | E4.1 | 03 |
| M4-05 | `Data — the add-ons table follows the shipped add-ons` (D-286) | E4.1 | 04 |
| M4-06 | `Core — load the add-ons at start` (D-286, D-288) | E4.1 | 05 |
| M4-07 | `App — add-on channels on the list` (D-284, D-288) | E4.1 | 06 |
| M4-08 | `Docs — record M4 wave 2 details` (D-294, D-295) | E4.0 | 07 |
| M4-09 | `Addons — run a script's resolve function with limits` (D-287, D-294) | E4.2 | 08 |
| M4-10 | `Addons — HTTP for scripts, only to net_allow hosts` (D-287, D-294) | E4.2 | 09 |
| M4-11 | `Addons — JSON, regex, HTML and log for scripts` (D-287, D-294) | E4.2 | 10 |
| M4-12 | `Core — run add-on scripts on their own thread` (D-294) | E4.2 | 11 |
| M4-13 | `App — script channels resolve when they play` (D-288, D-294) | E4.2 | 12 |
| M4-14 | `Image — test.resolver add-on` (D-284, D-294) | E4.2 | 13 |
| M4-15 | `Docs — record M4 wave 3 details` (D-296…D-298) | E4.0 | 14 |
| M4-16 | `Core — add-ons can be listed, enabled and disabled` (D-289, D-297) | E4.4 | 15 |
| M4-17 | `App — Add-ons category in Settings` (D-289, D-297) | E4.4 | 16 |
| M4-18 | `App — the list follows enabled add-ons at once` (D-289, D-297) | E4.4 | 17 |
| M4-19 | `VM — smoke check for the add-ons` (D-291) | E4.4 | 18 |
| M4-20 | `Workspace — version 0.5.0 for the M4 exit tag` (D-300) | E4.0 | 19 |


Epics: E4.0 Setup · E4.1 Manifests & loading · E4.2 Rhai runtime (wave 2) · E4.4 Add-on UI. E4.3 Repository is deferred (D-284).

Wave 1: M4-01…M4-07 (D-292). Wave 2: M4-08…M4-14 (D-295). Wave 3: M4-15…M4-19 (D-298). Then M4-20 (D-300). Release step (engineer, not an issue): the M4 exit run on tag `v0.5.0` (D-283), after wave 3; it also runs the two M4-14 checks not run after wave 2 (D-296).

### M5 — Live TV

Exit criteria: D-303. No due date. Decisions: D-301…D-323. Items are listed **in implementation order**.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M5-01 | `Docs — record M5 planning decisions` (D-301…D-315) | E5.0 | — |
| M5-02 | `Core — channel numbers and groups` (D-305) | E5.3 | 01 |
| M5-03 | `Data — the channels table follows the loaded channels` (D-306) | E5.3 | 02 |
| M5-04 | `Core — channels are stored and keep their favourites` (D-306) | E5.3 | 03 |
| M5-05 | `App — list code in its own module` (D-315) | E5.3 | 04 |
| M5-06 | `App — the list shows numbered channels` (D-305) | E5.3 | 05 |
| M5-07 | `UI — the list's title line shows the group` (D-305) | E5.3 | 06 |
| M5-08 | `App — groups on the list, CH+/CH− within the group` (D-305, D-307) | E5.3 | 07 |
| M5-09 | `Core — the favourite key on CEC and the keyboard` (D-308) | E5.3 | 08 |
| M5-10 | `App — mark a favourite on the list` (D-308) | E5.3 | 09 |
| M5-11 | `App — digit zapping` (D-307) | E5.3 | 10 |
| M5-12 | `Image — test add-ons numbered 801 and 802` (D-304) | E5.2 | 11 |
| M5-13 | `Image — Euronews, Jovem Pan News and Revista Oeste add-ons` (D-304) | E5.2 | 12 |
| M5-14 | `VM — smoke check for the channels` (D-313) | E5.3 | 13 |
| M5-15 | `Docs — record M5 wave 2 details` (D-316…D-318) | E5.0 | 14 |
| M5-16 | `Resolver — DRM detection in HLS and DASH manifests` (D-309, D-317) | E5.1 | 15 |
| M5-17 | `Core — manifests are checked for DRM before they play` (D-309, D-317) | E5.1 | 16 |
| M5-18 | `Addons — epg_id in a channel's manifest` (D-310) | E5.4 | 17 |
| M5-19 | `EPG — grabber workflow publishing guide.xml.gz` (D-310, D-317) | E5.4 | 18 |
| M5-20 | `Image — test.drm add-on` (D-309, D-317) | E5.1 | 19 |
| M5-21 | `EPG — read XMLTV guides` (D-311, D-317) | E5.4 | 20 |
| M5-22 | `EPG — download the gzip guide` (D-311, D-317) | E5.4 | 21 |
| M5-23 | `Data — the programme guide table` (D-311, D-317) | E5.4 | 22 |
| M5-24 | `Core — guide updates at start and every 24 h` (D-311, D-317) | E5.4 | 23 |
| M5-25 | `UI — the programme now on, on the list rows` (D-311) | E5.4 | 24 |
| M5-26 | `App — start the guide updates` (D-311, D-317) | E5.4 | 25 |
| M5-27 | `Core — the Guide key on CEC and the keyboard` (D-311) | E5.4 | 26 |
| M5-28 | `UI — the guide grid` (D-311) | E5.4 | 27 |
| M5-29 | `App — the guide grid opens with the Guide key` (D-311, D-317) | E5.4 | 28 |
| M5-30 | `VM — smoke check for the guide` (D-313, D-317) | E5.4 | 29 |
| M5-31 | `Workspace — version 0.6.0 for the M5 exit tag` (D-319…D-321) | E5.0 | 30 |
| M5-32 | `Docs — record the RTBF route` (D-322) | E5.0 | 31 |
| M5-33 | `Docs — park RTBF as an open option` (D-323) | E5.0 | 32 |

Epics: E5.0 Setup · E5.1 Resolvers · E5.2 Channel add-ons · E5.3 Channel list & zapping · E5.4 EPG.

Wave 1: M5-01…M5-14 (D-314). Wave 2: M5-15…M5-30 (D-318). Wave 3: M5-31 (D-319, D-321) M5-32 (D-322) and M5-33 (D-323); no RTBF add-on (D-319). Pi check after wave 1 (engineer): the Bravia's number, yellow and guide keys over CEC. Release step (engineer, not an issue): the M5 exit run on tag `v0.6.0` (D-303), after wave 3.

### M6 — VOD catalog

Exit criteria: D-326. No due date. Decisions: D-324…D-348. Items are listed **in implementation order**.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M6-01 | `Docs — record M6 planning decisions` (D-324…D-339) | E6.0 | — |
| M6-02 | `Data — schema 2: Stremio add-ons and Continue watching columns` (D-336) | E6.0 | 01 |
| M6-03 | `Catalog — TMDB popular movies and series` (D-328, D-339) | E6.1 | 02 |
| M6-04 | `Catalog — TMDB details, seasons and search` (D-328, D-330, D-331) | E6.1 | 03 |
| M6-05 | `Catalog — image cache for posters and backdrops` (D-329, D-339) | E6.1 | 04 |
| M6-06 | `Core — Home's rows from TMDB on a background thread` (D-327…D-329, D-339) | E6.2 | 05 |
| M6-07 | `App — window callbacks in their own module` (D-339) | E6.2 | 06 |
| M6-08 | `UI — the Home screen` (D-327, D-339) | E6.2 | 07 |
| M6-09 | `App — boot to Home: menu, TMDB rows and favourite channels` (D-327, D-339) | E6.2 | 08 |
| M6-10 | `VM — smoke check for Home` (D-337, D-339) | E6.2 | 09 |
| M6-11 | `UI — list rows fit, the favourite star always shows` (D-340) | E6.2 | 10 |
| M6-12 | `Docs — record M6 wave 2 details` (D-341…D-343) | E6.0 | 11 |
| M6-13 | `Core — catalog queries on a background thread` (D-342) | E6.1 | 12 |
| M6-14 | `App — Home's focus keeps its place when rows grow` (D-342) | E6.2 | 13 |
| M6-15 | `App — Home's rows in their own module, each image decoded once` (D-342) | E6.2 | 14 |
| M6-16 | `App — the Movies and Series grids` (D-342) | E6.2 | 15 |
| M6-17 | `UI — the details screen` (D-330, D-342) | E6.2 | 16 |
| M6-18 | `App — a title's details, seasons and episodes` (D-330, D-342) | E6.2 | 17 |
| M6-19 | `App — Home's updates in their own module` (D-342) | E6.2 | 18 |
| M6-20 | `App — the text-entry screen over Home` (D-342) | E6.2 | 19 |
| M6-21 | `App — search on TMDB` (D-331, D-342) | E6.2 | 20 |
| M6-22 | `Docs — record M6 wave 3 details` (D-344…D-346) | E6.0 | 21 |
| M6-23 | `Data — the Stremio add-ons table` (D-332, D-336) | E6.3 | 22 |
| M6-24 | `Catalog — Stremio manifests` (D-332, D-333, D-345) | E6.3 | 23 |
| M6-25 | `Catalog — Stremio catalogs, metas and streams` (D-333, D-345) | E6.3 | 24 |
| M6-26 | `Stremio — the test add-on's catalog and metas` (D-334, D-345) | E6.3 | 25 |
| M6-27 | `Stremio — the test add-on's streams` (D-334, D-345) | E6.3 | 26 |
| M6-28 | `Resolver — a YouTube video by its id` (D-334, D-345) | E6.3 | 27 |
| M6-29 | `Core — play a YouTube video by its id` (D-334, D-345) | E6.3 | 28 |
| M6-30 | `Core — add, switch and remove Stremio add-ons` (D-332, D-345) | E6.3 | 29 |
| M6-31 | `App — the keyboard's / and : keys` (D-345) | E6.3 | 30 |
| M6-32 | `App — Stremio add-ons in Settings` (D-332, D-345) | E6.3 | 31 |
| M6-33 | `Core — a poster can name a Stremio title` (D-345) | E6.3 | 32 |
| M6-34 | `Core — Stremio catalog rows on Home` (D-333, D-345) | E6.3 | 33 |
| M6-35 | `App — Home loads again after a Stremio add-on changes` (D-345) | E6.3 | 34 |
| M6-36 | `Core — a Stremio title's details and streams` (D-330, D-334, D-345) | E6.3 | 35 |
| M6-37 | `Core — search in Stremio catalogs` (D-331, D-345) | E6.3 | 36 |
| M6-38 | `App — Stremio catalogs in search results` (D-331, D-345) | E6.3 | 37 |
| M6-39 | `UI — the stream list over the details` (D-334, D-345) | E6.3 | 38 |
| M6-40 | `App — a Stremio title's details and episodes` (D-330, D-345) | E6.3 | 39 |
| M6-41 | `App — the stream list` (D-334, D-345) | E6.3 | 40 |
| M6-42 | `App — play a stream` (D-334, D-345) | E6.3 | 41 |
| M6-43 | `VM — the test Stremio add-on and its smoke checks` (D-337, D-345) | E6.3 | 42 |
| M6-44 | `Docs — record M6 wave 4 details` (D-347, D-348) | E6.0 | 43 |
| M6-45 | `Data — watch progress and history` (D-335, D-336, D-347) | E6.4 | 44 |
| M6-46 | `Player — seek to a position` (D-347) | E6.4 | 45 |
| M6-47 | `Core — save where a title was left` (D-335, D-347) | E6.4 | 46 |
| M6-48 | `Core — the Continue watching row` (D-327, D-335, D-347) | E6.4 | 47 |
| M6-49 | `App — save the position of a stream while it plays` (D-335, D-347) | E6.4 | 48 |
| M6-50 | `App — Resume or Start over` (D-335, D-347) | E6.4 | 49 |
| M6-51 | `Workspace — version 0.7.0 for the M6 exit tag` (D-347) | E6.0 | 50 |
| M6-52 | `Player — playback errors in words, and test media that loads` (D-349) | E6.0 | 51 |
| M6-53 | `Docs — allow Google's Widevine module for RTBF Auvio live` (D-350…D-352) | E6.0 | 52 |

Epics: E6.0 Setup · E6.1 Metadata · E6.2 Browse & search · E6.3 Stremio bridge · E6.4 Library.

Wave 1: M6-01…M6-10 (D-338) and the fix M6-11 (D-340). Wave 2: M6-12…M6-21 (D-343). Wave 3: M6-22…M6-43 (D-346). Wave 4: M6-44…M6-51 (D-348). Fix after wave 4: M6-52 (D-349). Docs for M10: M6-53 (D-350…D-352).

Release step (engineer, not an issue): the M6 exit run on tag `v0.7.0` (D-326), after wave 4.

### M7 — Torrent streaming

Released as 0.10.0 (D-430). Decisions: D-416…D-439. Epics: E7.0 docs and version, E7.1 torrents, E7.2 buffering, E7.3 log, E7.4 clock wait, E7.5 live TV. Items are listed **in implementation order**. Wave 2 (D-433…D-439) follows wave 1; the VM smoke run and the Pi check (O-35) cover both waves, before the exit run (D-433).

| ID | Title | Epic | Deps |
|---|---|---|---|
| M7-01 | `Docs — record M7 planning decisions` (D-416…D-432) | E7.0 | — |
| M7-02 | `Torrent — keep a torrent's pieces in memory up to a limit` (D-417, D-418, D-431) | E7.1 | 01 |
| M7-03 | `Torrent — open a torrent's file by its info hash` (D-417, D-420) | E7.1 | 02 |
| M7-04 | `Torrent — a local address the player reads a torrent's file from` (D-421) | E7.1 | 03 |
| M7-05 | `Catalog — keep a Stremio torrent's file index and trackers` (D-420) | E7.1 | 04 |
| M7-06 | `Core — open a torrent and end it when the player moves on` (D-418, D-419) | E7.1 | 05 |
| M7-07 | `Core — a Stremio torrent stream plays` (D-420; cap waiver: crosses `egsob-core` and `egsob-app` with 7 files in Where, Issue Master §5.3) | E7.1 | 06 |
| M7-08 | `Player — say how full the buffer is while playback waits for data` (D-422) | E7.2 | 07 |
| M7-09 | `Core — say how full the buffer is while playback waits for data` (D-422) | E7.2 | 08 |
| M7-10 | `App — show Buffering… with the percent over the video` (D-422) | E7.2 | 09 |
| M7-11 | `App — set the torrents' memory and upload limit in Settings` (D-418, D-419) | E7.1 | 10 |
| M7-12 | `VM — smoke check that the test add-on's torrent plays` (D-423) | E7.1 | 11 |
| M7-13 | `Docs — record M7 wave 2 decisions` (D-433…D-439) | E7.0 | 12 |
| M7-14 | `Player — change mpv's message level while it plays` (D-434) | E7.3 | 13 |
| M7-15 | `Core — mpv's level follows the box's log level` (D-434) | E7.3 | 14 |
| M7-16 | `App — the Settings level also sets mpv's` (D-434) | E7.3 | 15 |
| M7-17 | `Widevine — the helper's log level as a command` (D-434) | E7.3 | 16 |
| M7-18 | `Core — the helper follows the box's log level` (D-434) | E7.3 | 17 |
| M7-19 | `App — the Widevine helper follows the Settings level` (D-434) | E7.3 | 18 |
| M7-20 | `Core — the Widevine helper starts once the clock is synchronised` (D-435) | E7.4 | 19 |
| M7-21 | `App — Waiting for the clock… on the loading splash` (D-435) | E7.4 | 20 |
| M7-22 | `Core — an action's name for the journal` (D-436) | E7.3 | 21 |
| M7-23 | `App — a line for each key, with where it came from` (D-436) | E7.3 | 22 |
| M7-24 | `App — a line each time the screen shows something else` (D-436) | E7.3 | 23 |
| M7-25 | `Core — add-on calls with their times` (D-436) | E7.3 | 24 |
| M7-26 | `App — zap, resolved and playing lines with their times` (D-436) | E7.3 | 25 |
| M7-27 | `Widevine — licence and renewal lines with their times` (D-436) | E7.3 | 26 |
| M7-28 | `Widevine — a summary of the pieces every 10 s` (D-436) | E7.3 | 27 |
| M7-29 | `Core — the guide line says how long it took` (D-436) | E7.3 | 28 |
| M7-30 | `Torrent — a playing file's peers, speeds and memory in use` (D-436) | E7.3 | 29 |
| M7-31 | `Core — a line every 10 s on the torrent that plays` (D-436) | E7.3 | 30 |
| M7-32 | `Core — the Previous channel and Info keys of the remote` (D-437) | E7.5 | 31 |
| M7-33 | `App — Previous channel and Info on the remote and the keyboard` (D-437) | E7.5 | 32 |
| M7-34 | `Player — the video inside margins, for a picture in a corner` (D-438) | E7.5 | 33 |
| M7-35 | `Core — the video in a picture in a corner` (D-438) | E7.5 | 34 |
| M7-36 | `UI — the guide grid leaves room for the picture over the video` (D-438) | E7.5 | 35 |
| M7-37 | `App — the guide over a live channel; OK zaps and closes` (D-438) | E7.5 | 36 |
| M7-38 | `Workspace — version 0.10.0 for the M7 exit tag` (D-430) | E7.0 | 37 |
| — | VM smoke run and Pi check, both waves: a torrent plays and seeks; Tuning and Menu Keys and the `cec: key` lines (D-428, O-35) | — | 38 |
### M8 — Subtitles

Decisions: D-440…D-452. Epics: E8.0 docs and version, E8.1 subtitles, E8.2 Bluetooth speakers, E8.3 fixes from the Pi. Items are listed **in implementation order** (D-452), after the Pi check.

| ID | Title | Epic | Deps |
|---|---|---|---|
| — | Pi check: clock-jump fix, CEC keys (O-35), guide picture log (O-39), Bluetooth adapter (O-38) | — | — |
| M8-01 | `Docs — record M8 planning decisions` (D-440…D-452) | E8.0 | — |
| M8-02 | `Input — Active Source on its own, without waking the TV` (D-447) | E8.3 | 01 |
| M8-03 | `Core — the TV is woken once, and left off after its standby` (D-447) | E8.3 | 02 |
| M8-04 | PiP fix, drafted after the Pi check (D-450, O-39) | E8.3 | 03 |
| M8-05 | CH± and the Options code, drafted after the Pi check if needed (D-451, O-35) | E8.3 | 04 |
| M8-06 | `Player — choose tracks, add a subtitle file and set the subtitle size` (D-441, D-442) | E8.1 | 05 |
| M8-07 | `Core — the playing item's tracks: list, choose, add a subtitle file` (D-442) | E8.1 | 06 |
| M8-08 | `Core — the Options action` (D-442) | E8.1 | 07 |
| M8-09 | `App — the O key gives the Options action` (D-442) | E8.1 | 08 |
| M8-10 | `Core — the subtitle languages in order and the subtitle that turns on by itself` (D-443) | E8.1 | 09 |
| M8-11 | `App — a film's subtitle turns on by itself when its sound is in another language` (D-443) | E8.2 | 10 |
| M8-12 | `UI — the options panel over the video` (D-442) | E8.1 | 11 |
| M8-13 | `Core — the options' rows, outcomes and track names` (D-442) | E8.1 | 12 |
| M8-14 | `Core — the options' menu, track lists and choices` (D-442) | E8.1 | 13 |
| M8-15 | `App — the Options key opens subtitles and audio over the video` (D-442) | E8.1 | 14 |
| M8-16 | `App — a subtitles button on the OSD opens the options` (D-442) | E8.1 | 15 |
| M8-17 | `Subtitles — the OpenSubtitles search's address and answer` (D-441) | E8.1 | 16 |
| M8-18 | `Subtitles — a local HTTP server for the crate's tests` (D-441) | E8.1 | 17 |
| M8-19 | `Subtitles — search OpenSubtitles for a movie or an episode` (D-441) | E8.1 | 18 |
| M8-20 | `Subtitles — log in to OpenSubtitles` (D-441) | E8.1 | 19 |
| M8-21 | `Subtitles — download a subtitle file within the daily limit` (D-444) | E8.1 | 20 |
| M8-22 | `Subtitles — keep the last 50 subtitle files on disk` (D-445) | E8.1 | 21 |
| M8-23 | `Catalog — a title's subtitles from a Stremio add-on` (D-441) | E8.1 | 22 |
| M8-24 | `Core — search the playing title's subtitles online` (D-441) | E8.1 | 23 |
| M8-25 | `Core — fetch a subtitle found online into the kept files` (D-441, D-445) | E8.1 | 24 |
| M8-26 | `Core — the subtitles list shows those found online and a note` (D-442, D-444) | E8.1 | 25 |
| M8-27 | `App — a film's subtitles list searches online and shows the one picked` (D-441, D-442, D-444) | E8.1 | 26 |
| M8-28 | `Core — the subtitles' size: small, medium or large` (D-446) | E8.1 | 27 |
| M8-29 | `UI — Torrents gets its own icon, so each settings category has its own` (D-446) | E8.1 | 28 |
| M8-30 | `UI — the subtitle size icon` (D-446) | E8.1 | 29 |
| M8-31 | `App — Settings → Subtitles → Size, stored and shown` (D-446) | E8.1 | 30 |
| M8-32 | `App — the subtitle size is used at once and at start` (D-446) | E8.1 | 31 |
| M8-33 | `CI — the D-Bus headers for the Bluetooth crate` (D-448) | E8.2 | 32 |
| M8-34 | `Bluetooth — a new crate and its error` (D-448) | E8.2 | 33 |
| M8-35 | `Bluetooth — the speakers BlueZ knows` (D-448) | E8.2 | 34 |
| M8-36 | `Bluetooth — search for new speakers` (D-448) | E8.2 | 35 |
| M8-37 | `Bluetooth — pair, connect, disconnect and forget a speaker` (D-448) | E8.2 | 36 |
| M8-38 | `Player — list the audio devices and play on one` (D-449) | E8.2 | 37 |
| M8-39 | `Core — a Bluetooth speaker and what the speakers' thread sends` (D-448) | E8.2 | 38 |
| M8-40 | `Core — Bluetooth speakers on a thread of their own` (D-448) | E8.2 | 39 |
| M8-41 | `Core — the sound plays on the connected speaker, else on the TV` (D-449) | E8.2 | 40 |
| M8-42 | `OS — BlueZ, PipeWire and WirePlumber in the image` (D-449) | E8.2 | 41 |
| M8-43 | `OS — PipeWire and WirePlumber run as egsob, for Bluetooth speakers only` (D-449) | E8.2 | 42 |
| M8-44 | `App — the sound follows the Bluetooth speaker connected` (D-449) | E8.2 | 43 |
| M8-45 | `UI — the Bluetooth icon` (D-448) | E8.2 | 44 |
| M8-46 | `Core — the speakers' list comes after each command` (D-448) | E8.2 | 45 |
| M8-47 | `App — Settings → Bluetooth: search, connect, disconnect and forget a speaker` (D-448) | E8.2 | 46 |
| M8-48 | `Core — the options' Audio output: the TV or a paired speaker` (D-448) | E8.2 | 47 |
| M8-49 | `App — Options → Audio output moves the sound to a speaker or the TV` (D-448, D-449) | E8.2 | 48 |
| M8-50 | `VM — the smoke test checks PipeWire and the speakers' thread` (D-449) | E8.2 | 49 |
| M8-51 | `Workspace — version 0.11.0 for the M8 exit tag` (D-440) | E8.0 | 50 |
| — | VM smoke run and Pi check: subtitles, a speaker, the TV left off (D-447) | — | 51 |
### M9 — Phone remote & polish
- `API — axum server with PIN pairing and token auth`
- `WebRemote — phone remote page (d-pad, playback, search text)`
- `i18n — gettext translations EN, PT-BR, FR, NL`
- `Boot — boot straight to the UI with splash`
- `Polish — performance pass on the Pi at 1080p`
### M10 — RTBF Auvio live

No due date; done before M7, M8 and M9 (D-353). Decisions: D-350…D-374 and D-409…D-414. Items are listed **in implementation order**.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M10-01 | `Docs — record M10 planning decisions` (D-353…D-355) | E10.0 | — |
| M10-02 | `CI — a C++ compiler for the gate and the release build` (D-354) | E10.0 | 01 |
| M10-03 | `Widevine — make the start of an encrypted MP4 clear` (D-354) | E10.1 | 02 |
| M10-04 | `Widevine — list the encrypted samples of a segment` (D-354) | E10.1 | 03 |
| M10-05 | `Widevine — choose the streams of a DASH manifest` (D-354) | E10.1 | 04 |
| M10-06 | `Widevine — Chromium's interface header` (D-354) | E10.1 | 05 |
| M10-07 | `Widevine — load Google's module` (D-350, D-354) | E10.1 | 06 |
| M10-08 | `Widevine — sessions, events and decryption in C++` (D-354) | E10.1 | 07 |
| M10-09 | `Widevine — the module's Rust side` (D-354) | E10.1 | 08 |
| M10-10 | `Widevine — downloads and licence requests` (D-354) | E10.1 | 09 |
| M10-11 | `Widevine — the local server for the player` (D-354) | E10.1 | 10 |
| M10-12 | `Widevine — get and renew licences` (D-354) | E10.1 | 11 |
| M10-13 | `Widevine — decrypt a file while it plays` (D-354) | E10.1 | 12 |
| M10-14 | `Widevine — the helper's commands` (D-354) | E10.1 | 13 |
| M10-15 | `Widevine — start the helper and ask it to play` (D-354) | E10.1 | 14 |
| M10-16 | `Core — run as the Widevine helper` (D-354) | E10.1 | 15 |
| M10-17 | `App — egsob --widevine` (D-354) | E10.1 | 16 |
| M10-18 | `Core — open a Widevine stream` (D-354) | E10.1 | 17 |
| M10-19 | `Add-ons — a channel's licence server` (D-354) | E10.1 | 18 |
| M10-20 | `App — channel 803 plays through Widevine` (D-353, D-354) | E10.1 | 19 |
| M10-21 | `Docs — record M10 wave 2 decisions` (D-356, D-357) | E10.0 | 20 |
| M10-22 | `Widevine — send the streams in chunks` (D-356) | E10.1 | 21 |
| M10-23 | `Widevine — test the helper with a stand-in module` (D-356) | E10.1 | 22 |
| M10-24 | `Widevine — tell whether the helper runs` (D-356) | E10.1 | 23 |
| M10-25 | `Core — the Widevine helper starts with the box` (D-353, D-356) | E10.2 | 24 |
| M10-26 | `Resolver — find Google's Widevine package` (D-356) | E10.2 | 25 |
| M10-27 | `Resolver — read one text of a remote package` (D-356) | E10.2 | 26 |
| M10-28 | `Core — install Google's Widevine module` (D-350, D-356) | E10.2 | 27 |
| M10-29 | `Core — update the Widevine module daily` (D-351, D-356) | E10.2 | 28 |
| M10-30 | `UI — splash and error screens in their own file` (D-357) | E10.2 | 29 |
| M10-31 | `UI — the Widevine licence screen` (D-350, D-356) | E10.2 | 30 |
| M10-32 | `App — ask for the Widevine licence at the first channel` (D-353, D-356) | E10.2 | 31 |
| M10-33 | `Docs — record M10 wave 3 decisions` (D-358…D-365) | E10.0 | 32 |
| M10-34 | `Widevine — read a live manifest` (D-360) | E10.3 | 33 |
| M10-35 | `Widevine — choose and download live segments` (D-360) | E10.3 | 34 |
| M10-36 | `Widevine — follow a live stream` (D-360) | E10.3 | 35 |
| M10-37 | `Widevine — the helper plays live streams` (D-360) | E10.3 | 36 |
| M10-38 | `Add-ons — API 2 in the manifest` (D-361) | E10.3 | 37 |
| M10-39 | `Add-ons — cookies and http_send for scripts` (D-361) | E10.3 | 38 |
| M10-40 | `Add-ons — give a script its account and session` (D-361) | E10.3 | 39 |
| M10-41 | `Add-ons — protected streams and reasons from scripts` (D-361) | E10.3 | 40 |
| M10-42 | `Data — random ids` (D-361) | E10.3 | 41 |
| M10-43 | `Core — run scripts with an account` (D-361) | E10.3 | 42 |
| M10-44 | `Core — tell which channels use Widevine` (D-361) | E10.3 | 43 |
| M10-45 | `App — the RTBF Auvio account in Settings` (D-362) | E10.3 | 44 |
| M10-46 | `Image — the rtbf.auvio add-on` (D-362) | E10.3 | 45 |
| M10-47 | `CI — guide sources for the six channels` (D-364) | E10.3 | 46 |
| M10-48 | `App — the channel list may be empty` (D-363) | E10.3 | 47 |
| M10-49 | `Image — remove test.hls and test.drm` (D-363) | E10.3 | 48 |
| M10-50 | `Image — remove test.resolver` (D-363) | E10.3 | 49 |
| M10-51 | `App — start without the test list` (D-363) | E10.3 | 50 |
| M10-52 | `Core — the channel list without test items` (D-363; cap waiver: crosses `egsob-core` and `egsob-app`, Issue Master §5.3) | E10.3 | 51 |
| M10-53 | `Core — remove the test list` (D-363) | E10.3 | 52 |
| M10-54 | `VM — drop the test files and read only new journal lines` (D-363) | E10.3 | 53 |
| M10-55 | `CI — take the Fedora container from Fedora's registry` (D-366) | E10.3 | 52 |
| M10-56 | `VM — smoke journal checks count from a time in seconds` (D-363) | E10.3 | 55 |
| M10-57 | `Docs — record M10 wave 4 decisions` (D-367…D-374) | E10.0 | 56 |
| M10-58 | `CI — the addons release of the shipped add-ons` (D-368) | E10.3 | 57 |
| M10-59 | `Addons — test and account_label in a script's manifest` (D-370, D-372) | E10.3 | 58 |
| M10-60 | `Addons — check that a script compiles` (D-370) | E10.3 | 59 |
| M10-61 | `Resolver — unpack a zip into a folder` (D-369) | E10.3 | 60 |
| M10-62 | `Resolver — read the add-ons index` (D-369) | E10.3 | 61 |
| M10-63 | `Core — a downloaded add-on takes the place of the image's` (D-369) | E10.3 | 62 |
| M10-64 | `Addons — check a new copy of an add-on` (D-370) | E10.3 | 63 |
| M10-65 | `Resolver — download and unpack an add-on's package` (D-369) | E10.3 | 64 |
| M10-66 | `Core — add-on updates in the daily update` (D-369) | E10.3 | 65 |
| M10-67 | `Core — check an add-on update before it is used` (D-370) | E10.3 | 66 |
| M10-68 | `Core — tell when an add-on update was put in place` (D-371) | E10.3 | 67 |
| M10-69 | `Core — what an add-on's page in Settings shows` (D-372) | E10.3 | 68 |
| M10-70 | `App — load the add-ons again after an update, when nothing plays` (D-371) | E10.3 | 69 |
| M10-71 | `App — the add-on rows of Settings in their own file` (D-372) | E10.3 | 70 |
| M10-72 | `App — an add-on's page in Settings` (D-372) | E10.3 | 71 |
| M10-73 | `App — an add-on's account on its page, not in its own category` (D-372) | E10.3 | 72 |
| M10-74 | `App — no Settings row on the channel list` (D-373) | E10.3 | 73 |
| M10-75 | `Image — RTBF Auvio 1.1.0 names its test and its account's e-mail` (D-370, D-372) | E10.3 | 74 |
| M10-76 | `VM — smoke check of the add-on update` (D-369) | E10.3 | 75 |
| M10-77 | `Docs — record M10 wave 5 decisions` (D-409…D-414) | E10.0 | 76 |
| M10-78 | `Widevine — a stream that another one replaced ends without a warning` (D-410) | E10.4 | 77 |
| M10-79 | `Widevine — say in words that a server or a stream cannot be used` (D-410) | E10.4 | 78 |
| M10-80 | `Widevine — say in words why a protected channel does not open` (D-410) | E10.4 | 79 |
| M10-81 | `Core — a protected channel the viewer has left is not opened` (D-410) | E10.4 | 80 |
| M10-82 | `Player — a live stream keeps less in memory` (D-411) | E10.4 | 81 |
| M10-83 | `Player — no stream address in the demuxer's warnings` (D-411) | E10.4 | 82 |
| M10-84 | `App — open a protected channel again when it stops by itself` (D-409) | E10.4 | 83 |
| M10-85 | `VM — smoke check that no address reaches the journal` (D-411) | E10.4 | 84 |
| M10-86 | `Workspace — version 0.9.0 for the M10 exit tag` (D-413) | E10.4 | 89 |
| M10-87 | `Docs — record the clock jump that slows protected channels` (D-415) | E10.4 | 85 |
| M10-88 | `Core — a Widevine helper from before a clock jump is replaced` (D-415) | E10.4 | 87 |
| M10-89 | `Widevine — say in the journal when a live piece comes too slowly` (D-415) | E10.4 | 88 |

Epics: E10.0 Setup · E10.1 Helper · E10.2 Module on the box · E10.3 RTBF Auvio · E10.4 Finish.

Wave 1: M10-01…M10-20 (D-355). Wave 2: M10-21…M10-32 (D-357). Wave 3: M10-33…M10-54 (D-365), M10-55 (D-366) and M10-56. Wave 4: M10-57…M10-76 (D-374). Wave 5: M10-77…M10-89 (D-414, D-415).

Release step (engineer, not an issue): the M10 exit run on tag `v0.9.0` (D-413), after wave 5.

### M11 — UI/UX revamp

No due date; M10 stays open and its wave 5 comes after M11 (D-375). Decisions: D-375…D-408. Items are listed **in implementation order**.

| ID | Title | Epic | Deps |
|---|---|---|---|
| M11-01 | `Docs — record M11 planning decisions` (D-375…D-387) | E11.0 | — |
| M11-02 | `KIWI — Inter font in both images` (D-376) | E11.1 | 01 |
| M11-03 | `Core — count of enabled add-ons` (D-378) | E11.1 | 02 |
| M11-04 | `UI — theme: colours, corners, Inter, focus ring` (D-376, D-377) | E11.1 | 03 |
| M11-05 | `UI — Lucide icons for Home, Live TV, Movies, Series` (D-378) | E11.1 | 04 |
| M11-06 | `UI — Lucide icons for Search, Add-ons, Settings` (D-378) | E11.1 | 05 |
| M11-07 | `UI — key input and channel-number box in their own files` (D-375) | E11.1 | 06 |
| M11-08 | `App — settings' secrets and log level in their own file` (D-375) | E11.1 | 07 |
| M11-09 | `App — sidebar entries in their own module` (D-379) | E11.1 | 08 |
| M11-10 | `App — an Add-ons entry in Home's menu` (D-379, D-380) | E11.1 | 09 |
| M11-11 | `App — Add-ons as its own section; Settings without the Add-ons category` (D-380) | E11.1 | 10 |
| M11-12 | `UI — sidebar component` (D-378) | E11.1 | 11 |
| M11-13 | `UI — header, footer and frame component` (D-378) | E11.1 | 12 |
| M11-14 | `App — the frame on Home` (D-378) | E11.1 | 13 |
| M11-15 | `App — the frame on Live TV` (D-378) | E11.1 | 14 |
| M11-16 | `App — the frame on Add-ons and Settings` (D-378, D-380) | E11.1 | 15 |
| M11-17 | `App — the date under the clock` (D-378) | E11.1 | 16 |
| M11-18 | `App — the Sources box's counts` (D-378) | E11.1 | 17 |
| M11-19 | `App — sections opened in one place` (D-379) | E11.1 | 18 |
| M11-20 | `App — Back on Live TV puts the focus on the sidebar` (D-379) | E11.1 | 19 |
| M11-21 | `App — Back on Add-ons and Settings puts the focus on the sidebar` (D-379) | E11.1 | 20 |
| M11-22 | `App — the sidebar's focus shown off Home` (D-379) | E11.1 | 21 |
| M11-23 | `App — the mouse on the sidebar` (D-379) | E11.1 | 22 |
| M11-24 | `UI — a section fades and rises in` (D-381) | E11.1 | 23 |
| M11-25 | `Docs — record M11 wave 2 decisions` (D-388…D-393) | E11.0 | 24 |
| M11-26 | `App — the details' lines in their own file` (D-375) | E11.2 | 25 |
| M11-27 | `Core — where the Continue-watching titles were left` (D-388) | E11.2 | 26 |
| M11-28 | `UI — the poster card` (D-388) | E11.2 | 27 |
| M11-29 | `App — progress on the Continue-watching posters` (D-388) | E11.2 | 28 |
| M11-30 | `UI — rows with a caption` (D-388) | E11.2 | 29 |
| M11-31 | `UI — the banner component` (D-389) | E11.2 | 30 |
| M11-32 | `UI — the banner over Home's rows` (D-388, D-389) | E11.2 | 31 |
| M11-33 | `App — the banner's title` (D-389) | E11.2 | 32 |
| M11-34 | `App — the banner's details` (D-389) | E11.2 | 33 |
| M11-35 | `App — the banner on Home` (D-389) | E11.2 | 34 |
| M11-36 | `App — the banner's Play finds the streams` (D-390) | E11.2 | 35 |
| M11-37 | `App — Play on a series finds the episode in progress` (D-390) | E11.2 | 36 |
| M11-38 | `App — Search as one grid` (D-391) | E11.2 | 37 |
| M11-39 | `UI — the details' hero` (D-392) | E11.2 | 38 |
| M11-50 | `Workspace — bump the Rust toolchain pin to Fedora 44's 1.100.1` (D-77, D-85) | E11.0 | 39 |
| M11-40 | `Docs — record M11 wave 3 decisions` (D-394…D-398) | E11.0 | 50 |
| M11-41 | `Core — the programme now on a channel and the next one` (D-394) | E11.3 | 40 |
| M11-42 | `App — each list sets its rows on screen` (D-395) | E11.3 | 41 |
| M11-43 | `UI — a channel's row with its tile and LIVE` (D-395) | E11.3 | 42 |
| M11-44 | `UI — a channel row's end time, progress and play symbol` (D-395) | E11.3 | 43 |
| M11-45 | `App — a channel's row in its own file` (D-395) | E11.3 | 44 |
| M11-46 | `App — Live TV's rows with their programmes` (D-394, D-395) | E11.3 | 45 |
| M11-47 | `App — the guide grid drawn over any section` (D-396) | E11.3 | 46 |
| M11-48 | `App — the Guide button opens the guide from every section` (D-396) | E11.3 | 47 |
| M11-49 | `UI — the guide grid in the new style` (D-397) | E11.3 | 48 |
| M11-51 | `Docs — record M11 wave 4 decisions` (D-399…D-404) | E11.0 | 49 |
| M11-52 | `App — write why a channel did not play` (D-399) | E11.0 | 51 |
| M11-53 | `Core — an add-on's description and channel count` (D-401) | E11.4 | 52 |
| M11-54 | `App — a tile's initials and colour in their own file` (D-401) | E11.4 | 53 |
| M11-55 | `App — Enabled as a switch on an add-on's page` (D-400) | E11.4 | 54 |
| M11-56 | `App — what an Add-ons row is, in one place` (D-402) | E11.4 | 55 |
| M11-57 | `App — Add Stremio add-on first on the Add-ons page` (D-401, D-402) | E11.4 | 56 |
| M11-58 | `App — a Stremio add-on's trash instead of its Remove row` (D-401, D-402) | E11.4 | 57 |
| M11-59 | `App — the Add-ons page scrolls` (D-401) | E11.4 | 58 |
| M11-60 | `UI — an add-on's row with its tile and type` (D-401) | E11.4 | 59 |
| M11-61 | `UI — an add-on row's switch, field and trash` (D-401) | E11.4 | 60 |
| M11-62 | `UI — the Add-ons page` (D-401) | E11.4 | 61 |
| M11-63 | `App — the Add-ons page in the new style` (D-401, D-402) | E11.4 | 62 |
| M11-64 | `UI — Lucide icons for the Settings categories` (D-400) | E11.4 | 63 |
| M11-65 | `App — Settings' category as a card` (D-400) | E11.4 | 64 |
| M11-66 | `UI — the text-entry screen in the new style` (D-403) | E11.4 | 65 |
| M11-67 | `UI — the licence screen in the new style` (D-403) | E11.4 | 66 |
| M11-68 | `Docs — record M11 wave 5 decisions` (D-405…D-408) | E11.0 | 67 |
| M11-69 | `App — the player's overlay takes one property` (D-405) | E11.5 | 68 |
| M11-70 | `App — the overlay's content in its own file` (D-405) | E11.5 | 69 |
| M11-71 | `UI — the LIVE badge in its own file` (D-405) | E11.5 | 70 |
| M11-72 | `UI — the player's overlay in the new style` (D-405) | E11.5 | 71 |
| M11-73 | `App — a live channel's programmes on the overlay` (D-405) | E11.5 | 72 |
| M11-74 | `UI — the splash in the new style` (D-406) | E11.5 | 73 |
| M11-75 | `App — the splash names what loads` (D-406) | E11.5 | 74 |
| M11-76 | `UI — the error screen in the new style` (D-406) | E11.5 | 75 |
| M11-77 | `Workspace — version 0.8.0 for the M11 exit tag` (D-407) | E11.5 | 76 |

Epics: E11.0 Setup · E11.1 Frame · E11.2 Home, catalog and details · E11.3 Live TV and the guide · E11.4 Settings and Add-ons · E11.5 Player and finish.

Wave 1: M11-01…M11-24 (D-387). Wave 2: M11-25…M11-39 (D-393), then M11-50 (D-85). Wave 3: M11-40…M11-49 (D-398). Wave 4: M11-51…M11-67 (D-404). Wave 5: M11-68…M11-77 (D-408).

Release step (engineer, not an issue): the M11 exit run on tag `v0.8.0` (D-407), after wave 5.

---
 
## 9. PM chat system prompt (for planning sessions)
 
```
You are the planning partner for EGSetOpBox, a Rust + Slint + libmpv TV box on a
Raspberry Pi 4B running a KIWI-built Fedora image. Load EGSetOpBox-Chat-Master.md
(decisions, architecture, backlog) as binding context. When drafting a GitHub issue,
load EGSetOpBox-Issue-Master.md first and follow it exactly. Never assume: if a
decision is missing or two sources conflict, ask the engineer with selectable
options plus a free-text answer, then record the decision in the Chat Master
(§3, §7 and the change log). Never add AI attribution anywhere. Create issues on
GitHub only from Claude Code on the dev host (D-74); the issues must be correct
when the session ends.
```
 
---
 
## 10. References used in the design
 
- Fedora Raspberry Pi 4 support: https://fedoraproject.org/wiki/Changes/RaspberryPi4
- Fedora KIWI descriptions: https://forge.fedoraproject.org/releng/kiwi-descriptions
- KIWI Pi boot partition bug: https://bugzilla.redhat.com/show_bug.cgi?id=2328768
- Pi HEVC decoder driver (upstream patches): https://patchew.org/linux/20260304-media-rpi-hevc-dec-v6-0-93868ae6dff8@raspberrypi.com
- Linux HDMI CEC docs: https://docs.kernel.org/6.14/admin-guide/media/cec.html
- Stremio add-on protocol: https://github.com/Stremio/stremio-addon-sdk
- Kodi addon.xml: https://kodi.wiki/view/Addon.xml
- OpenSubtitles API: https://opensubtitles.tawk.help/article/about-the-api
- Slint licence: https://unpkg.com/slint-ui@1.17.1/LICENSE.md
---
 
## 11. Change log
 
- **v1 (initial):** File created from the design session: decisions D-01…D-41, architecture, add-on draft spec, milestones M0–M9 with epics and item titles, open decisions O-01…O-12.
- **v2 (2026-11-18):** Resolved O-01 (D-03 → Fedora 44), O-02 (D-42 single binary), O-03 (D-43 FemtoVG), O-05 (D-44 edition 2024 + Fedora 44 rustc). O-04 stays open for the M0 decode spike, now with what the spike must check. §4.1 and §5 updated to match.
- **v3 (2026-11-18):** Resolved O-06 (D-45 libseat + logind), O-07 (D-46 Rhai Minimal + HTML), O-08 (D-47 EPG from own CI grabber + add-on override), O-09 (D-48 sha256 only), O-10 (D-49 yt-dlp stable binary with verified swap, at boot + daily).
- **v4 (2026-11-18):** Resolved O-11 (D-50 Auvio settled by M0 spike; login-only sources → Rhai `api = 2` with cookies) and O-12 (D-51 scripted VM smoke test + per-issue checklist, run by the engineer). All open decisions O-01…O-12 resolved except O-04 (decode policy, M0 spike). Backlog: added VM smoke test script item; Auvio spike retitled.
- **v5 (2026-11-18):** D-34 gate now includes the code limits check. M0 backlog: added three gate-tooling items (clippy cognitive threshold, code limits script, CI step).
- **v6 (2026-11-18):** M0 planning session. Added D-52…D-74 (planning sessions write to GitHub only from Claude Code on the dev host, Claude Code config, repo, epics, agent, scaffold, toolchain, binary, lints, limits tooling incl. `.slint`, CI runner, COPR, versioning, service user/restart, KIWI builds and contents, audio, display, VMs, spikes, M0 exit, README). Added O-13, O-14 (facts to verify at drafting). §4.2 layout extended. §6 adds 4K30 GPU risk. §8 M0 rewritten as an ordered list M0-01…M0-29 with dependencies; new items: toolchain pin, toolchain CI check, shellcheck, KIWI x86_64 profile, udev rule, placeholder app; the logind check folds into the Slint spike; VM phase moved before the app. Code Master updated in step: `.slint` limit, shellcheck gate, unwrap/unsafe rules, spike two-PR flow, Claude Code config.
- **v7 (2026-11-18):** Wave A planning. Added D-75…D-87 (Cargo.lock, scaffold details, exact toolchain pin with failing CI check, lizard via pip replaces rust-code-analysis-cli, Actions by major tag + cache, drafting waves, issue #1 exception, dev host upgrade to Fedora 44, pre-VM runtime checks, wave A sequencing, MSRV in the scaffold, CI triggers, SPDX on TOML/YAML). D-59 points to lizard. O-13 and O-14 resolved. §8: new M0-30 docs item before M0-02; M0-06 retitled; M0-09 and M0-10 chained after M0-08 because they edit the same workflow file.
- **v8 (2026-11-18):** Wave B planning. M0 milestone reopened (D-88). Added D-88…D-100 (spike Pi on stock F44 Minimal with Wi-Fi and RPM Fusion, spike code outside the workspace, spike-only CI build + scp, spike languages, agent-written findings, wave B order M0-31 → 12 → 11 → 13 → 14, decode/Slint/CEC/Auvio spike scopes, M0-31 files, Wi-Fi from a boot-partition file). D-66 and D-70 amended; D-82 updated (dev host on Fedora 44). Added O-15 (Slint/libmpv2 versions) and O-16 (sample URLs and YouTube channel identities). §8 Phase B reordered with new M0-31; one-off cap waiver for M0-11 recorded in §8. D-95: AV1 sample encoded on the dev host.
- **v9 (2026-11-18):** Wave C planning. Added D-101…D-110 (spike runs and findings deferred until the KIWI image boots; CEC spike code kept on `main`; merge commits; image accounts via text initial-setup with `admin` and preset SSH key; own KIWI description with `Pi`/`VM` profiles built on the dev host into `~/.cache/egsob/`; Wi-Fi file format; smoke-test VM; smoke test scope; wave C order; Phase D items waiting for findings). D-33, D-52, D-66, D-80, D-94 and D-100 amended. O-04/O-15/O-16 marked deferred. §8 Phase C adds M0-32 and M0-33; Phase D notes the blocked items.
 
- **v10 (2026-11-19):** Wave D planning. Added D-111…D-118 (spikes run on the KIWI image with SELinux enforcing and a re-flash afterwards; wave D order; no RPM and no COPR, software embedded in the image and updated by re-flashing; unit and udev rule in the KIWI overlay; aarch64 binary from CI on tag; image CI fallback; aarch64 VM pass rule; placeholder build info as M0-36). D-06 and D-61 replaced; D-36, D-44, D-62, D-63, D-65, D-69, D-71, D-89, D-94 and D-101 amended. D-68 and D-105 record #45 (`console=tty1`) and the `system boxbuild` build method. §4.1, §4.2, §5 and §6 updated for the delivery change. §8: Phase C adds M0-34 (#45); Phase D/E rewritten with M0-35…M0-37; M0-23…M0-25 removed. O-04/O-15/O-16 now run per D-111.
- **v11 (2026-11-19):** M0-36 build info: D-118 records the output format, the hash and time sources and the re-run trigger; D-76 and D-108 updated to the new `egsob` output line.
- **v12 (2026-11-21):** Wave D part 2 planning. Added D-119…D-127 (spikes #23–#26 closed without runs, wave D part 2 order, `EGSOB_UI=1` switch, `egsob` user via sysusers.d, `egsob.service` enabled at boot with the VM symlink, CEC udev rule, runtime and CI packages, placeholder screen with a `chrono` clock, creation prompts compile unverified samples, `unwrap_used` allowed only on the Slint-generated module). D-101, D-110, D-111 and D-112 superseded; D-45, D-58, D-63, D-70, D-71, D-76 and D-115 amended; D-111 now points to M0-35a (#48). §7 O-04/O-15/O-16 closed. §8: Phase B closed; Phase D adds M0-35a, M0-38…M0-40 and reorders M0-21 → M0-22 → M0-20; M0-27 retitled.
- **v13 (2026-11-22):** Wave E planning. Added D-129…D-136 (fedora-devel as dev box, laptop as image host; `egsob` inside both images through `os/build-image.sh`; release workflow on tag and manual dispatch; no shared folder, UI owns tty1; libvirt VM documented in `docs/vm-libvirt.md`; smoke test on libvirt; VM UEFI-only, laptop and fedora-devel SSH keys, repart masked; wave E order) and O-17 (hostname). D-107 superseded; D-35, D-51, D-65, D-69, D-74, D-105, D-108, D-113, D-115 and D-123 amended. §4.1, §4.2, §5 and §6 updated. §8: Phase D adds M0-41…M0-45 and takes M0-37 from Phase E; M0-27 retitled to network only.
- **v14 (2026-11-23):** Toolchain pin and MSRV bumped from 1.99.1 to 1.100.0, Fedora 44's current `rust` (D-77, D-85; M0-46). §8 Phase E starts with M0-46.
- **v15 (2026-11-23):** Wave F (Phase E) planning after the wave E verification. Added D-137…D-143 (wave F order; vivid CEC link, real logical address and VM-only sudo; no screenshot in the smoke test; hostname restored after initial-setup; RPM Fusion and ffmpeg via `config.sh`; aarch64 libvirt VM doc; no GitHub Release image). D-116 superseded; D-05, D-65, D-71, D-108, D-117, D-134 and D-135 amended; O-17 resolved. §5 Delivery row. §8 Phase E rewritten: M0-47…M0-49 added, M0-27 retitled, M0-28 removed.
- **v16 (2026-11-24):** Wave G (M0 close-out) planning after the pre-tag check on the Pi and the laptop. Added D-144…D-152 (wave G order; pre-tag check with build `1509d11`; M0 exit run on tag `v0.1.0` with its Pi and VM checks; masters cleanup rule; spike rules and `spikes/cec/run.sh` removed; exemplars #58 and #82; README contents and flash command; `docs/pi-setup.md` removed; project copies synced after wave G). D-102 superseded; D-71 amended. §8 adds Phase G (M0-50…M0-54); the release step points to D-146.
- **v17 (2026-11-24):** Masters cleanup (D-147, M0-51): §3 rows rewritten to their current final text, with amendment notes folded in; D-61, D-63, D-70, D-83, D-89…D-102, D-110…D-112 and D-116 are now one-line pointers; D-20 and D-50 no longer rely on the M0 spikes. §6: the two risks that pointed to the M0 spikes now say they are not validated yet.
- **v18 (2026-11-24):** `docs/pi-setup.md` and `spikes/cec/run.sh` deleted (D-148, D-151; M0-54). §4.2 `docs/` comment lists the two VM documents; §8 M0 intro says phases A → G.
- **v19 (2026-11-28):** M1 planning (sessions of 2026-11-26 and 2026-11-28). Added D-153…D-173 (M1 milestone and exit on `v0.2.0`; libmpv from Fedora 44 in both images, CI and fedora-devel; `libmpv2`; render risk accepted; software decoding; audio on the Bravia; auto-play test hook with a test list in `/etc/egsob/test-media.toml`, four test media and the `/srv/egsob-media` drop folder; keyboard player keys; OSD; read-only track list; D-49 yt-dlp and the YouTube resolver in M1; smoke test growth; M1 order; M0 exit result; Fedora's yt-dlp RPM left unused; wave 1) and O-18…O-23 (O-19 resolved → D-155). D-19, D-49 and D-125 amended. §8 M1 rewritten as an ordered list M1-01…M1-16; M5 E5.1 loses the two yt-dlp items.
- **v20 (2026-11-28):** M1 wave 2 planning. Added D-174…D-177 (player crate API, track list, headless libmpv tests with lavfi sources, wave 2 order). D-156 now names `libmpv2` 7.0.1 and its LGPL-2.1 licence; O-20 keeps only the render `unsafe` question. §8 M1 adds M1-17 before M1-04.
- **v21 (2026-11-28):** M1 wave 3a planning. Added D-178…D-183 (layering rule: app → core only, service crates independent, core's own types; layering gate script in CI; video render path through `khronos-egl` without `unsafe`; core playback facade with a process-long player; video drawn under the Slint UI; wave 3 split into 3a and 3b, M1 now 6 waves). D-34 adds the layering check; §4.1 states the layering; O-20 resolved → D-180; O-23 updated. §8 M1: M1-06 replaced by M1-18, M1-19, M1-06a0, M1-06a, M1-06b and M1-06c.
- **v22 (2026-11-28):** M1 wave 3b planning. Added D-184…D-189 (mpv Lua scripts off, recorded after #125; two-GPU VM note; test list format, O-21 resolved; player and core playback events, amending D-174; auto-play in `egsob-app` with splash, video and error screens; wave 3b order). D-160, D-161 and D-174 point to them; O-23 updated. §8 M1: M1-20 (#125), M1-21, M1-22 added; M1-08 split into M1-08p, M1-08a, M1-08b, M1-08c1 and M1-08c2.
- **v23 (2026-11-29):** M1 wave 4 planning. Added D-190…D-194 (keys from Slint key events, O-18 resolved; key rules; OSD look with a centred pause icon; core playback controls; wave 4 order). D-164 and D-165 point to them; O-23 updated. §8 M1: M1-23 and M1-24 added; M1-09 split into M1-09a and M1-09b; M1-10 retitled.
- **v24 (2026-11-29):** M1 wave 5 planning. Added D-195…D-200 (Deno as yt-dlp's JavaScript runtime, managed like yt-dlp; `egsob --update-tools` with its service and timer, O-22 resolved; self-test and rollback rule; the live resolve command; `ureq`, `sha2` and `zip`; waves 5 and 6, M1 now 7 waves). D-49 and D-168 point to them; O-23 updated. §8 M1: M1-25…M1-28 added, M1-12…M1-15 retitled and reordered, M1-13 split into M1-13a…M1-13c; M1-16 moves to wave 6.
- **v25 (2026-12-01):** M1 wave 6a planning after the Pi playback run of 2026-11-30/12-01. Added D-201…D-214 (2 GB board; 1920×1080 output mode, 60 Hz on the Pi; mpv messages on stderr with `EGSOB_MPV_LOG`; frame-statistics lines; stop and ignore repeated failures; 5-minute live timeout; hostname `ExecCondition`; keyboard crash fixed after M1; sound and HLS stay in M1; smooth playback as an exit criterion; smoke check for the mode; player and core additions; waves 6a, 6b and 7, M1 now 9 waves). D-01, D-68, D-140, D-154, D-158, D-159, D-160, D-164, D-170, D-188 and D-200 rewritten to match; §1 says 2 GB. §6: the 4K30 risk replaced by the 1080p60 stutter, the 2 GB board and mpv's terminal use. §7: O-23 updated; O-24…O-26 added. §8 M1: M1-29…M1-37 added; M1-16 moves to wave 7.
- **v26 (2026-12-06):** mpv fence leak found on the VM during the M1-37 check. Added D-215…D-218 (mpv 0.41.0 render-API fence leak, upstream #17217; `LimitNOFILE` stopgap; patched `mpv-libs` built by GitHub Actions and installed from a local `rpm-dir` repository; order). D-155 rewritten: `mpv-libs` from the patched build. §6: patched `mpv-libs` risk added. §8 M1: M1-38…M1-41 added.
- **v27 (2026-12-06):** D-217: the local mpv-libs repository is `rpm-md` with `createrepo_c` metadata, not `rpm-dir` (M1-41).
- **v28 (2026-12-06):** Added D-219 (no `dnf` installs on the Pi or the VMs; every package ships in the images) and D-220 (D-219 committed straight to `main`, one-off exception to D-74). D-155 points to D-219. Code Master FORBIDDEN and Issue Master §4.6 point to D-219.
- **v29 (2026-12-09):** M1 wave 6b planning after the wave 6a Pi run of 2026-12-09. Added D-221…D-230 (Pi run results and the GPU cause of the frame drops; sound through `/etc/asound.conf`; no `pipewire-alsa`; `alsa-utils` in both images; `dnf-makecache.timer` masked; tool updater `StateDirectory`; Cisco OpenH264 repository stays; smooth playback no longer an exit criterion, `profile=fast` tried; player keys at the exit; wave 6b order). D-67, D-154, D-158, D-196, D-208, D-209, D-210 and D-211 rewritten to match. §6: stutter risk rewritten, no-RTC risk added. §7: O-23 updated, O-24 closed, O-26 resolved, O-27 and O-28 added. §8 M1: M1-42…M1-48 added; M1-16 follows M1-48.
- **v30 (2026-12-09):** M1 wave 7 planning. Added D-231…D-239 (live format with separate video and audio; external audio in the player; `youtube` test items; background live resolve in core; YouTube items in the app; the playing line; smoke checks; wave 7 order with one Pi run after it, O-23 resolved; live detection by seekability). D-168, D-169, D-186, D-198, D-206 and D-230 rewritten to match. §6: YouTube stream-format risk added. §7: O-23 resolved, O-27 moved to the Pi run after wave 7. §8 M1: M1-49…M1-59 added before M1-16, M1-53 with a cap waiver.
- **v31 (2026-12-10):** M1 wave 8 planning after the wave 7 Pi run of 2026-12-10. Added D-240…D-243 (Pi run results, O-27 resolved; no render wait with `video-timing-offset=0`; buffer swaps reported to mpv; wave 8 order with one Pi run after it). D-180, D-182, D-228 and D-238 rewritten to match. §6: stutter risk updated. §7: O-27 resolved. §8 M1: M1-60…M1-64 added after M1-16.
- **v32 (2026-12-12):** M2 planning. Added D-244…D-256 (M2 milestone built while the M1 exit is pending, merged on green CI; M2 exit on `v0.3.0`; CEC adapter through `cec_linux` with `EGSOB_CEC_DEVICE`; core's action bus; key map; Image View On and Active Source on each new address, pause on TV standby; test-list screen, mouse, smoke CEC Select and no live timeout for wave 2; VM CEC adapter `/dev/cec1`; unmapped CEC keys logged; M2 waves). D-107, D-124, D-138, D-154 (tag `v0.2.0` on `0844093`), D-160, D-164, D-188, D-190, D-191 and D-206 rewritten to match. §6: Bravia CEC codes risk. §7: O-29 and O-30 added. §8 M2 rewritten with M2-01…M2-09, the wave 2 titles and epic E2.0/E2.4.
- **v33 (2026-12-12):** M2 wave 2 planning after wave 1 merged. Added D-257 (list look), D-258 (box address on the list) and D-259 (wave 2 order). D-248, D-250, D-251, D-252 and D-253 rewritten with the wave 2 details. §8 M2 lists M2-10…M2-17.
- **v34 (2026-12-12):** M3 planning. Added D-260…D-273 (M3 milestone and exit on `v0.4.0`; SQLite from Fedora; database, migration runner and schema 1 with every §4.4 table; key file; XChaCha20-Poly1305 secret store; core `Store`; logging through `tracing` with core's `log` helpers and the level from settings; settings screen and text entry for waves 2 and 3; smoke check; M3 waves; first boot answered from a kickstart with admin's hash from the laptop). D-37, D-66, D-104, D-182, D-188 and D-236 rewritten to match. §6: admin's hash in the built image. §8 M3 rewritten with M3-01…M3-14 and the wave 2 and 3 titles.
- **v35 (2026-12-12):** §8 M3: added M3-15, the fix of the smoke data check found by the first M3 VM run (`ssh` split the `stat` format, so the owner was never checked).
- **v36 (2026-12-12):** M3 wave 2 planning. Added D-274 (settings look, wave 2 rows and their values, secret names, the level step and its warning line) and D-275 (M3 wave 2 order). §8 M3: M3-16…M3-22 replace the wave 2 titles.
- **v37 (2026-12-12):** M3 wave 3 planning. Added D-276 (text-entry look, keyboard, Shift, empty Done, USB keys, mouse), D-277 (Clear rows, secret journal lines) and D-278 (M3 wave 3 order). §8 M3: M3-23…M3-31 replace the wave 3 titles.
- **v38 (2026-12-13):** Added D-279 (version 0.4.0 in the workspace and the image before the M3 exit tag; README status). D-76 points to it. §8 M3: added M3-32.
- **v39 (2026-12-13):** Added D-280 (About's Version row and values that never cover their labels) and D-281 (deno and yt-dlp shipped in the images, copied to `/var/lib/egsob` at boot) after the M3 VM run of 6930aec. D-196 and D-274 point to them. §8 M3: added M3-33 and M3-34.
- **v40 (2026-12-13):** M4 planning after the M3 exit. Added D-282…D-292 (M4 milestone and exit on `v0.5.0`; first-party add-ons shipped in the image with D-16 and D-48 deferred; manifest api 1; loading and the add-ons table; Rhai runtime, limits and host API; add-on rows on the list; Add-ons category; wider category column; smoke check; M4 waves) and D-293 (M3 exit result). D-16, D-48 and D-274 point to them. §4.2 and §4.3 rewritten for the final manifest. §8 M4 rewritten with M4-01…M4-07 and the wave 2 and 3 titles.
- **v41 (2026-12-13):** M4 wave 2 planning after wave 1 merged. Added D-294 (script API details, new dependencies and licences, core's script thread, the `test.resolver` add-on) and D-295 (M4 wave 2 order). §8 M4: M4-08…M4-14 replace the wave 2 titles.
- **v42 (2026-12-13):** M4 wave 3 planning after wave 2 merged. Added D-296 (wave 2 VM result), D-297 (wave 3 details: `LoadedAddons`, the toggle, the list update) and D-298 (M4 wave 3 order). §8 M4: M4-15…M4-19 replace the wave 3 titles.
- **v43 (2026-12-13):** Added D-299 (M4 wave 3 VM result) and D-300 (version 0.5.0 in the workspace and the image before the M4 exit tag; README status). D-76 points to D-300. §8 M4: added M4-20.
- **v44 (2026-12-13):** M5 planning after the M4 exit. Added D-301 (M4 exit result) and D-302…D-315 (M5 milestone and exit on `v0.6.0`; the three news add-ons and the test add-ons' numbers; the channel list, its table, zapping and favourites; DRM detection; the guide feed and the guide on the box; RTBF in wave 3; smoke checks; M5 waves; wave 1 details). D-47 points to D-310, D-50 to D-312. §8 M5: M5-01…M5-14 and the wave 2 and 3 titles.
- **v45 (2026-12-14):** M5 wave 2 planning after wave 1 merged. Added D-316 (wave 1 VM result), D-317 (wave 2 details: DRM check, the `test.drm` add-on, the guide sources, the new crates' functions, the app's guide and grid, smoke counts) and D-318 (M5 wave 2 order). §4.3: `epg_id`. §8 M5: M5-15…M5-30 replace the wave 2 titles.
- **v46 (2026-12-14):** Added D-319 (RTBF over the internet is DRM-only even with an account: no RTBF add-on in M5; RTBF's TNT planned after M5), D-320 (M5 wave 2 VM result) and D-321 (version 0.6.0 before the M5 exit tag). D-50, D-312 and D-314 point to them; D-76 points to D-321. §8 M5: M5-31 replaces the wave 3 title.
- **v47 (2026-12-14):** Added D-322 (RTBF route: RTBF's TNT in a milestone of its own after M5; Widevine the way Kodi does it rejected, with the reasons; a USB DVB-T2 tuner is needed and not chosen yet). D-312 points to it. §8 M5: added M5-32.
- **v48 (2026-12-14):** Added D-323 (RTBF parked: the box stays a Pi only, with no tuner or antenna, so RTBF over TNT is not planned and stays an open option). D-312 and D-322 point to it. §8 M5: added M5-33.
- **v49 (2026-12-14):** M6 planning after the M5 exit. Added D-324 (M5 exit result) and D-325…D-339 (M6 milestone and exit on `v0.7.0`; Home; the TMDB client; the image cache; details; search; Stremio add-ons in Settings; the Stremio client; streams and Play; the library; schema 2; smoke checks; M6 waves; wave 1 details). D-14 points to D-332, D-26 to D-327, D-28 to D-328, D-250 to D-327. §8 M6: M6-01…M6-10 and the wave 2–4 titles.
- **v50 (2026-12-14):** Added D-340 (the list's rows are 1600 px wide and a favourite's star is drawn after the name and always shows; a long name is cut with `…`). D-308 points to it. §8 M6: added M6-11.
- **v51 (2026-12-14):** M6 wave 2 planning after wave 1 merged. Added D-341 (wave 1 VM result), D-342 (wave 2 details: grids, details, Play saying `No streams found` until wave 3, search, Back, errors, the core queries and the app's modules) and D-343 (wave 2 order). §8 M6: M6-12…M6-21 replace the wave 2 titles.
- **v52 (2026-12-14):** M6 wave 3 planning after wave 2 merged. Added D-344 (wave 2 VM result), D-345 (wave 3 details: the test add-on with Big Buck Bunny from the Kodi mirror, the client, Settings, the keyboard's `/` and `:`, the VM's pre-added add-on, Stremio rows on Home, details from the add-on's meta, the stream list over the details, playing a stream on its own, search in catalogs, smoke checks) and D-346 (wave 3 order); O-31 (removing the VM's pre-added add-on). D-334 and D-337 point to D-345. §8 M6: M6-22…M6-43 replace the wave 3 titles.
- **v53 (2026-12-14):** M6 wave 4 planning after wave 3 merged. Added D-347 (wave 4 details: saving a stream's position, Resume / Start over over the stream list, Continue watching with one tile per series and Stremio titles found through the add-ons, the player's seek, version 0.7.0) and D-348 (wave 4 order). D-335 points to D-347. §8 M6: M6-44…M6-51 replace the wave 4 title; its decisions now run to D-348.
- **v54 (2026-12-15):** Added D-349 (new sources for Big Buck Bunny and Sintel, playback errors in words) and M6-52.
- **v55 (2026-12-15):** Added D-350 (RTBF Auvio live through Google's unmodified Widevine module, its licence position and what stays forbidden), D-351 (Auvio scope and automatic updates) and D-352 (design and feasibility test). D-20, D-322 and D-323 changed accordingly. §8: M6-53, M7 on hold, new M10.
- **v56 (2026-12-15):** M10 planning. Added D-353 (M10 starts after the public demo played; the La Une test moves before the Auvio wave; the engineer's choices), D-354 (the Widevine helper) and D-355 (M10 waves). D-352 points to D-353. §4: `egsob-widevine`. §8: M10-01…M10-20, M7 waits for M10.
- **v57 (2026-12-16):** M10 wave 2 planning after wave 1 merged. Added D-356 (wave 2 details: the licence screen, installing and updating Google's module, the helper's start) and D-357 (wave 2 order). D-354 points to D-356. §8 M10: M10-21…M10-32.
- **v58 (2026-12-16):** M10 wave 3 planning after the La Une test. Added D-358 (test result), D-359 (waves 3 to 5), D-360 (live streams in the helper), D-361 (add-on API 2), D-362 (the `rtbf.auvio` add-on), D-363 (real channels only), D-364 (guide sources), D-365 (wave 3 order) and O-32 (Arte). D-355 points to D-359. §4.3: API 2. §8 M10: M10-33…M10-54; cap waiver for M10-52.
- **v59 (2026-12-16):** Docker Hub refused GitHub's runners. Added D-366 (CI container from Fedora's registry); D-60 points to it. §8 M10: M10-55.
- **v60 (2026-12-17):** §8 M10: M10-56, after the first VM run of wave 3.
- **v61 (2026-12-17):** M10 wave 4 planning. Added D-367 (updates of shipped add-ons), D-368 (the `addons` release), D-369 (add-on updates on the box), D-370 (their checks), D-371 (applied when idle), D-372 (add-on pages; changes D-289 and D-362), D-373 (no Settings row on Live TV; changes D-269) and D-374 (wave 4 order); D-269, D-289 and D-362 point to them. §4.3: `account_label`, `test` and the add-on updates. §8 M10: M10-57…M10-76.
- **v62 (2026-12-17):** M11 planning, from the Base44 prototype. Added D-375 (M11's scope and no regression), D-376 (Inter; changes D-125), D-377 (theme), D-378 (the frame; changes D-327's menu), D-379 (sidebar keys; changes D-269 and D-327), D-380 (Add-ons section; changes D-269, D-289 and D-373), D-381 (motion), D-382…D-385 (waves 2 to 5), D-386 (no zap keys; answers O-33) and D-387 (wave 1 order); D-125, D-269, D-289, D-327 and D-373 point to them. §4.2: `ui/icons/`. §7: O-33. §8: M11 with M11-01…M11-24.
- **v63 (2026-12-17):** M11 wave 2 planning after wave 1 merged. Added D-388 (poster cards), D-389 (Home's banner), D-390 (the banner's buttons), D-391 (search results; changes D-331), D-392 (details layout; changes D-330) and D-393 (wave 2 order); D-330, D-331 and D-382 point to them. §8 M11: M11-25…M11-39.
- **v64 (2026-12-20):** Toolchain pin and MSRV bumped from 1.100.0 to 1.100.1, Fedora 44's current `rust` (D-77, D-85; M11-50). §8 M11: M11-50, before wave 3.
- **v65 (2026-12-20):** M11 wave 3 planning after wave 2 merged. Added D-394 (programmes on Live TV), D-395 (channel rows; changes D-257, D-305 and D-340), D-396 (the guide from every section; changes D-311), D-397 (the guide's look) and D-398 (wave 3 order); D-257, D-305, D-311, D-340 and D-383 point to them. §8 M11: M11-40…M11-49.
- **v66 (2026-12-20):** M11 wave 4 planning after wave 3 merged and its VM smoke test passed. Added D-399 (why a channel did not play), D-400 (Settings as a card), D-401 (the Add-ons page; changes D-289 and D-332), D-402 (its keys), D-403 (the look of the text entry and the licence screen; changes D-276 and D-356) and D-404 (wave 4 order); D-269, D-276, D-289, D-332, D-356, D-372 and D-384 point to them. §8 M11: M11-51…M11-67.
- **v67 (2026-12-20):** M11 wave 5 planning after wave 4 merged and its VM smoke test passed. Added D-405 (player overlay; changes D-192), D-406 (splash and error screen; changes D-126 and D-188), D-407 (M11 is 0.8.0, M10 ends with 0.9.0, changes D-359; M11 exit) and D-408 (wave 5 order); D-126, D-188, D-192 and D-385 point to them. §8 M11: M11-68…M11-77 and the exit run.
- **v68 (2026-12-20):** M10 wave 5 planning after M11 merged and its VM smoke test passed. Added D-409 (a protected channel that stops is opened again once), D-410 (zapping between protected channels, reasons in words), D-411 (memory and journal of live streams), D-412 (50 Hz is tried first), D-413 (0.9.0 and M10 exit, without the hour), D-414 (wave 5 order) and O-34; D-188, D-354, D-356, D-358 and D-359 point to them. §8 M10: M10-77…M10-86 and the exit run.
- **v69 (2026-12-20):** Added D-415 (a Widevine helper from before a clock jump is replaced; slow pieces are named in the journal) after the RTBF channels loaded slowly and stopped on the Pi. D-354 points to it, D-414 has the new order. §8 M10: M10-87…M10-89, before M10-86.
- **v70 (2026-12-20):** M7 planning after M10 and M11 were released (v0.9.0). Added D-416…D-432 (scope and 0.10.0; librqbit and its fork with a small patch; RAM cache; upload and end; sources; local HTTP; buffering overlay; VM check; clock wait, fuller log, mpv level, guide over the video, Bravia keys and live keys for wave 2; wave 1 order) and O-35, O-36; D-203, D-268, D-386, D-396 and D-415 point to them. §8 M7: M7-01…M7-12 and the Pi check.
- **v71 (2026-12-21):** M7 wave 2 planning and dry run. Added D-433…D-439 (order; mpv's level and the helper's; clock wait; fuller log lines; live keys; guide over the video with a 480×270 picture and 6 rows; wave 2 details); D-424…D-427 and D-429 point to them; O-35 now asks for Options and CH± and checks 0x32 and 0x35. §8 M7: M7-13…M7-38, epics E7.3…E7.5, and the VM smoke run and Pi check after wave 2.
- **v72 (2026-12-23):** M8 planning and dry run. Added D-440…D-452 (scope and 0.11.0; subtitle sources; picker; automatic subtitle; no key and daily limit; kept files; size; TV power; Bluetooth speakers; sound on a speaker; guide picture; CH±; order) and O-37…O-39; D-40, D-67, D-178 and D-249 point to them. §4.2: `egsob-bluetooth`. §8 M8: M8-01…M8-51.
