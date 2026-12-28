# EGSetOpBox

A personal TV set-top box: a Rust application with a 10-foot interface (Slint + libmpv) on a Raspberry Pi 4B, running a custom Fedora image built with KIWI NG and connected to a Sony Bravia 4K TV.

It plays live channels delivered as add-ons, browses movie and series catalogs, streams torrents, fetches subtitles from OpenSubtitles, and is controlled by the TV remote (HDMI-CEC), keyboard, mouse and a phone web remote.

## Status

Milestone M16 (Pi maintenance) is complete: with release `v0.16.0`, the Pi's system partition fills its card, the box cleans up after itself every night (old caches, add-on copies and kept programs; old guide programmes and resume positions; the database compacted once a week), the journal stays under 200 MB, and Settings → About shows the disk's used and free space. Before it, M15 (Channels & menu, `v0.15.0`) grouped the channels by language and numbered them 1 to 17, and the sidebar shows each section as the focus moves over it. M14 (Stremio account & add-on catalog, `v0.14.0`) signed in to a Stremio account, brought in its add-ons and listed a title's streams as Stremio does. M13 (World TV) is paused before its release, and M12 (Pi fixes) is not complete: its Bluetooth speaker cannot be tested at this moment and will be revisited; its other fixes are in. Before them, M8 (Subtitles, `v0.11.0`) brought subtitles from the stream, OpenSubtitles and the Stremio add-ons and a TV that stays off, M7 (Torrent streaming, `v0.10.0`) played a Stremio add-on's torrent streams from memory, and M10 (RTBF Auvio live, `v0.9.0`) played La Une, Tipik and La Trois with the viewer's Auvio account.

## Project documents

- [`EGSetOpBox-Chat-Master.md`](EGSetOpBox-Chat-Master.md) — decisions, architecture and backlog.
- [`EGSetOpBox-Issue-Master.md`](EGSetOpBox-Issue-Master.md) — GitHub issue format.
- [`EGSetOpBox-Code-Master.md`](EGSetOpBox-Code-Master.md) — implementation rules and quality gate.

## Build

In fedora-devel, the x86_64 Fedora 44 dev box (Chat Master D-129):

```sh
sudo dnf install rustup gcc gcc-c++ clang pkgconf-pkg-config \
    mpv-devel libdrm-devel mesa-libgbm-devel mesa-libEGL-devel \
    libinput-devel libseat-devel libxkbcommon-devel systemd-devel \
    fontconfig-devel freetype-devel sqlite-devel
rustup-init -y
cargo build --workspace
cargo test --workspace
cargo run -p egsob-app    # prints "egsob 0.16.0 (<git hash>, <build time> UTC)"
```

## Images and releases

Images are built on the laptop (the image host, with kiwi-ng, libvirt, `gh` and `createrepo_c`; Chat Master D-129, D-130), from copies of the repository's `os/` and `vm/` directories kept side by side. Both image builds download the patched `mpv-libs` from the GitHub release `mpv-0.41.0-5.fc44.egsob1` (Chat Master D-217). They also need admin's password hash, kept on the laptop and never in the repository (Chat Master D-273); create it once with `openssl passwd -6 > ~/.config/egsob/admin.hash` (after `mkdir -p ~/.config/egsob`).

1. Release: tag `main` as `vX.Y.Z` and push the tag. `.github/workflows/release.yml` builds the aarch64 `egsob` binary and uploads the artifact `egsob-aarch64`.
2. Pi image: `os/build-image.sh Pi` downloads the newest successful `egsob-aarch64` artifact with `gh` and builds the image into `~/.cache/egsob/kiwi/pi/`.
3. VM image: in fedora-devel, `cargo build --release -p egsob-app`; then on the laptop, `os/build-image.sh VM` copies that binary over SSH and builds the image into `~/.cache/egsob/kiwi/vm/`.

## Flashing the Pi and first boot

1. Check which device is the microSD card with `lsblk` (here `/dev/mmcblk0`). Everything on it is overwritten.
2. Write the image; only `dd` runs as root:

   ```sh
   xzcat ~/.cache/egsob/kiwi/pi/EGSetOpBox.aarch64-<version>-0.raw.xz | sudo dd of=/dev/mmcblk0 bs=4M conv=fsync status=progress
   ```

3. Mount the card's first partition (FAT, `/dev/mmcblk0p1`) and create `egsob-wifi.txt` in its root with two lines, `SSID=<name>` and `PSK=<passphrase>`. At boot the box imports it into NetworkManager and deletes it (Chat Master D-106). Unmount the card.
4. Boot the Pi on the Bravia (HDMI0) with a USB keyboard. Text initial-setup shows the timezone and the user `admin` already set (Chat Master D-104, D-273); press `c`. Afterwards the placeholder screen appears.
5. Log in with `ssh admin@egsob` (keys only; use the Pi's IP if the name does not resolve).

## VMs and smoke test

- [`docs/vm-libvirt.md`](docs/vm-libvirt.md) — the x86_64 image as the libvirt VM `egsob` in virt-manager.
- [`docs/vm-libvirt-aarch64.md`](docs/vm-libvirt-aarch64.md) — the Pi image in the emulated aarch64 VM `egsob-pi`.
- [`vm/smoke.sh`](vm/smoke.sh) — the smoke test against the VM `egsob`, run on the laptop.

## Legal

The torrent engine and the Stremio bridge are content-agnostic. This project ships no content sources; what is played is the user's responsibility. DRM is never circumvented. DRM-protected streams are not supported, except RTBF Auvio's live channels through Google's own Widevine module, which is not part of this project: the box downloads it from Google after its user accepts (Chat Master D-350).

## Licence

GPL-3.0-only — see [`LICENSE`](LICENSE). A personal, private-use project; it is not distributed as a product.
