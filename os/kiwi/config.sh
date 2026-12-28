#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# KIWI config.sh: runs inside the image root after the packages are installed
# (Chat Master D-66, D-104, D-105).

set -euxo pipefail

# shellcheck source=/dev/null
test -f /.kconfig && . /.kconfig
# shellcheck source=/dev/null
test -f /.profile && . /.profile

# shellcheck disable=SC2154 # kiwi_profiles is set by /.profile
profiles="${kiwi_profiles:-}"
echo "Configure image for profile(s): ${profiles}"

#--------------------------------------
# Machine identity: generated on first boot
#--------------------------------------
rm -f /etc/machine-id
echo 'uninitialized' > /etc/machine-id
rm -f /var/lib/systemd/random-seed
echo 'egsob' > /etc/hostname

#--------------------------------------
# GRUB defaults (as Fedora's KIWI descriptions)
#--------------------------------------
{
	echo 'GRUB_DEFAULT=saved'
	echo 'GRUB_DISABLE_SUBMENU=true'
	echo 'GRUB_DISABLE_RECOVERY=true'
} >> /etc/default/grub

#--------------------------------------
# systemd-repart masked (D-135); the Pi's root grows with KIWI's oem-resize instead (D-508)
#--------------------------------------
systemctl mask systemd-repart.service

#--------------------------------------
# No dnf on the box: packages come only with the image (D-219, D-225)
#--------------------------------------
systemctl mask dnf-makecache.timer

#--------------------------------------
# Accounts (D-104): root locked, admin created by initial-setup
#--------------------------------------
passwd -d root
passwd -l root
systemctl enable initial-setup.service
touch /etc/reconfigSys
# initial-setup's answers, written by os/build-image.sh with admin's password
# hash (D-273): root only
chown root:root /root/anaconda-ks.cfg
chmod 0600 /root/anaconda-ks.cfg
chmod 0550 /root

#--------------------------------------
# SSH: keys only, no root, engineer keys preset for admin (D-66, D-104, D-135):
# image host (laptop) and dev box (fedora-devel)
#--------------------------------------
cat > /etc/ssh/sshd_config.d/40-egsob.conf << 'EOF'
PasswordAuthentication no
KbdInteractiveAuthentication no
PermitRootLogin no
AuthorizedKeysFile .ssh/authorized_keys /etc/ssh/authorized_keys.d/%u
EOF
install -d -m 0755 /etc/ssh/authorized_keys.d
cat > /etc/ssh/authorized_keys.d/admin << 'EOF'
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIByjUOCUuddmfoCSchNf4ZVy0WAqgFu6hnmh8TljEQ6+ grbonis@fedora
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOIk3Qf+zcoT3S/ylqqTlaJeOCKlQvLmLweXorRNNz1F
EOF
chmod 0644 /etc/ssh/authorized_keys.d/admin
systemctl enable sshd.service

#--------------------------------------
# RPM Fusion free and full ffmpeg (D-05, D-141): the release package brings the
# repository definitions and signing keys; ffmpeg is then installed signed
#--------------------------------------
dnf -y install "https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm"
dnf -y install --allowerasing ffmpeg ffmpeg-libs
dnf clean all

#--------------------------------------
# Wi-Fi from the boot-partition file (D-106)
#--------------------------------------
chmod 0755 /usr/libexec/egsob/wifi-import.sh
systemctl enable egsob-wifi-import.service

#--------------------------------------
# egsob binary (staged by os/build-image.sh), user (sysusers.d) and the TV
# interface service (D-122, D-123, D-130)
#--------------------------------------
test -x /usr/bin/egsob || { echo 'config.sh: /usr/bin/egsob missing; build with os/build-image.sh' >&2; exit 1; }
systemd-sysusers /usr/lib/sysusers.d/egsob.conf
systemctl enable egsob.service
# initial-setup empties /etc/hostname; this unit restores egsob (D-140)
systemctl enable egsob-hostname.service
# deno and yt-dlp, downloaded at boot and daily (D-196)
systemctl enable egsob-tools-update.timer
# caches, add-on copies and kept programs, removed daily at 04:00 (D-511)
systemctl enable egsob-maintain.timer
# Bluetooth speakers (M8): BlueZ finds and pairs them, and PipeWire with WirePlumber,
# run as egsob, plays on them; the TV's sound stays on ALSA (D-67)
systemctl enable bluetooth.service
systemctl enable egsob-pipewire.service egsob-wireplumber.service

#--------------------------------------
# Raspberry Pi: U-Boot next to the Pi firmware on the ESP
#--------------------------------------
if [[ "${profiles}" == *"Pi"* ]]; then
	cp -a /usr/share/uboot/rpi_arm64/u-boot.bin /boot/efi/rpi-u-boot.bin
fi

#--------------------------------------
# Sound: ALSA's default device is the HDMI output, not PipeWire, which runs
# for Bluetooth speakers only (D-67, D-222). /etc/asound.conf is read after
# /etc/alsa/conf.d, so pcm.!default replaces any default set there.
#--------------------------------------
if [[ "${profiles}" == *"Pi"* ]]; then
	# The TV on HDMI 0, by card name: card numbers change between boots, and
	# the hdmi: device converts to the IEC958 frames vc4-hdmi needs
	cat > /etc/asound.conf << 'EOF'
pcm.!default "hdmi:CARD=vc4hdmi0,DEV=0"
ctl.!default { type hw card vc4hdmi0 }
EOF
fi
if [[ "${profiles}" == *"VM"* ]]; then
	# The VM's only sound card
	cat > /etc/asound.conf << 'EOF'
pcm.!default { type plug slave.pcm "hw:0,0" }
ctl.!default { type hw card 0 }
EOF
fi

#--------------------------------------
# VM: CEC emulation for the smoke test (D-107, D-134)
#--------------------------------------
if [[ "${profiles}" == *"VM"* ]]; then
	# vivid emulates an HDMI input (TV side) and output (box side) with CEC (D-51)
	echo 'vivid' > /etc/modules-load.d/vivid.conf
	# VM only: admin (wheel) drives the CEC adapters without sudo (D-107); egsob
	# owns cec1, vivid's HDMI output (box side), where it claims its address (D-254)
	cat > /etc/udev/rules.d/60-egsob-vm-cec.rules << 'EOF'
SUBSYSTEM=="cec", GROUP="wheel", MODE="0660"
SUBSYSTEM=="cec", KERNEL=="cec1", OWNER="egsob"
EOF
	# VM only: admin runs v4l2-ctl (vivid link) and cec-ctl --monitor as root
	# without a password, for the smoke test (D-138)
	echo 'admin ALL=(root) NOPASSWD: /usr/bin/cec-ctl, /usr/bin/v4l2-ctl' > /etc/sudoers.d/egsob-vm-cec
	# The smoke test starts the daily cleanup once (D-513)
	echo 'admin ALL=(root) NOPASSWD: /usr/bin/systemctl start egsob-maintain.service' > /etc/sudoers.d/egsob-vm-maintain
	chmod 0440 /etc/sudoers.d/egsob-vm-cec
	# VM only: 1920x1080 at any refresh rate; the virtual GPU may have no 60 Hz mode (D-202)
	install -d -m 0755 /usr/lib/systemd/system/egsob.service.d
	cat > /usr/lib/systemd/system/egsob.service.d/50-egsob-vm-mode.conf << 'EOF'
[Service]
Environment=SLINT_DRM_MODE=1920x1080
EOF
	# VM only: egsob uses vivid's HDMI output adapter; cec0 is the TV side (D-254)
	cat > /usr/lib/systemd/system/egsob.service.d/50-egsob-vm-cec.conf << 'EOF'
[Service]
Environment=EGSOB_CEC_DEVICE=/dev/cec1
EOF
	# VM only: egsob adds the repo's test Stremio add-on at start when it is not stored
	# yet, so the smoke test sees its catalog row without typing (D-337, D-345); to be
	# removed later, at the engineer's request (O-31)
	cat > /usr/lib/systemd/system/egsob.service.d/50-egsob-vm-stremio.conf << 'EOF'
[Service]
Environment=EGSOB_STREMIO_ADDON=https://raw.githubusercontent.com/ribeirogustavoti/EGSetOpBox/main/stremio/test/manifest.json
EOF
fi

systemctl set-default multi-user.target
