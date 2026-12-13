#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Build an EGSetOpBox disk image on the image host, the laptop with kiwi-ng
# (Chat Master D-129, D-130). Keep this file next to the os/kiwi/ directory.
#
# Usage: os/build-image.sh VM|Pi
#   VM  copy target/release/egsob from the dev box over SSH, then
#       kiwi-ng system build (x86_64 qcow2)
#   Pi  download the newest successful "release" workflow artifact
#       (egsob-aarch64) with gh, then kiwi-ng system boxbuild (aarch64 raw)
# Both download the patched mpv-libs RPM for the image's architecture from the
# GitHub release mpv_release into a local repository (Chat Master D-217), and
# deno and yt-dlp for the image's architecture from their latest GitHub
# releases, checked against their published SHA-256 (Chat Master D-281).
# Both write initial-setup's answers (timezone, root locked, user admin) with
# admin's password hash from ~/.config/egsob/admin.hash, kept outside the
# repository (Chat Master D-273); create it once with
#   openssl passwd -6 > ~/.config/egsob/admin.hash
# Settings: EGSOB_DEV (SSH target of the dev box), EGSOB_DEV_REPO (repository
# path on the dev box, relative to its home directory).
# Output: ~/.cache/egsob/kiwi/vm or ~/.cache/egsob/kiwi/pi

set -euo pipefail

dev="${EGSOB_DEV:-grbonis@192.168.122.13}"
dev_repo="${EGSOB_DEV_REPO:-Development/EGSetOpBox}"
github_repo="ribeirogustavoti/EGSetOpBox"
# Patched mpv-libs (Chat Master D-215, D-217), built by .github/workflows/mpv.yml.
mpv_release="mpv-0.41.0-5.fc44.egsob1"
here="$(cd "$(dirname "$0")" && pwd)"
description="${here}/kiwi"
cache="${XDG_CACHE_HOME:-${HOME}/.cache}/egsob/kiwi"
admin_hash="${XDG_CONFIG_HOME:-${HOME}/.config}/egsob/admin.hash"
# The release files egsob's tool updater uses (Chat Master D-195, D-196).
yt_dlp_release="https://github.com/yt-dlp/yt-dlp/releases/latest/download/"
deno_release="https://github.com/denoland/deno/releases/latest/download/"
# Temporary copy of the description; global so the EXIT trap can still see it.
staged=""

die() {
	echo "build-image.sh: $*" >&2
	exit 1
}

fetch_vm_binary() {
	local dest="$1"
	echo "Copying ${dev}:${dev_repo}/target/release/egsob"
	scp -q "${dev}:${dev_repo}/target/release/egsob" "${dest}" ||
		die "no release binary on the dev box; run 'cargo build --release -p egsob-app' there"
}

fetch_pi_binary() {
	local dest="$1" run_id download
	run_id="$(gh run list -R "${github_repo}" --workflow release.yml --status success \
		--limit 1 --json databaseId --jq '.[0].databaseId')"
	[[ -n "${run_id}" ]] || die "no successful release.yml run; start one with 'gh workflow run release.yml'"
	echo "Downloading artifact egsob-aarch64 from run ${run_id}"
	download="$(mktemp -d)"
	gh run download "${run_id}" -R "${github_repo}" -n egsob-aarch64 -D "${download}"
	mv "${download}/egsob" "${dest}"
	rmdir "${download}"
}

fetch_mpv_libs() {
	local profile="$1" repo="$2" arch=aarch64
	[[ "${profile}" == "VM" ]] && arch=x86_64
	command -v createrepo_c >/dev/null || die "createrepo_c not found; run 'sudo dnf install createrepo_c'"
	echo "Downloading mpv-libs (${arch}) from release ${mpv_release}"
	mkdir -p "${repo}"
	gh release download "${mpv_release}" -R "${github_repo}" -p "mpv-libs-*.${arch}.rpm" -D "${repo}"
	createrepo_c --quiet "${repo}"
}

# Prints the SHA-256 that the sums file $1 publishes for file $2, after checking
# that $2 has it.
verify_sha256() {
	local sums="$1" file="$2" name expected actual
	name="$(basename "${file}")"
	expected="$(awk -v f="${name}" '{ n = $2; sub(/^\*/, "", n) } n == f && length($1) == 64 { print tolower($1); exit }' "${sums}")"
	[[ -n "${expected}" ]] || die "no SHA-256 for ${name} in $(basename "${sums}")"
	actual="$(sha256sum "${file}" | cut -d ' ' -f 1)"
	[[ "${actual}" == "${expected}" ]] || die "${name}: SHA-256 mismatch"
	echo "${expected}"
}

# Puts deno and yt-dlp into $2 (the image's /usr/lib/egsob/tools), as the tool
# updater installs them; tmpfiles copies them to /var/lib/egsob at boot (D-281).
fetch_tools() {
	local profile="$1" dest="$2" arch=aarch64 yt_dlp deno download hash
	[[ "${profile}" == "VM" ]] && arch=x86_64
	command -v unzip >/dev/null || die "unzip not found; run 'sudo dnf install unzip'"
	yt_dlp=yt-dlp_linux_aarch64
	[[ "${arch}" == "x86_64" ]] && yt_dlp=yt-dlp_linux
	deno="deno-${arch}-unknown-linux-gnu.zip"
	echo "Downloading ${yt_dlp} and ${deno}"
	download="$(mktemp -d)"
	curl -fsSL -o "${download}/SHA2-256SUMS" "${yt_dlp_release}SHA2-256SUMS"
	curl -fsSL -o "${download}/${yt_dlp}" "${yt_dlp_release}${yt_dlp}"
	verify_sha256 "${download}/SHA2-256SUMS" "${download}/${yt_dlp}" > /dev/null
	curl -fsSL -o "${download}/${deno}.sha256sum" "${deno_release}${deno}.sha256sum"
	curl -fsSL -o "${download}/${deno}" "${deno_release}${deno}"
	hash="$(verify_sha256 "${download}/${deno}.sha256sum" "${download}/${deno}")"
	mkdir -p "${dest}/yt-dlp" "${dest}/deno"
	install -m 0755 "${download}/${yt_dlp}" "${dest}/yt-dlp/yt-dlp"
	unzip -q -o "${download}/${deno}" deno -d "${dest}/deno"
	chmod 0755 "${dest}/deno/deno"
	printf '%s\n' "${hash}" > "${dest}/deno/deno.zip.sha256"
	rm -rf "${download}"
}

# Writes the kickstart initial-setup reads on first boot (D-273), so only "c"
# is left to press.
write_kickstart() {
	local dest="$1" hash
	[[ -s "${admin_hash}" ]] || die "no ${admin_hash}; create it once with: openssl passwd -6 > ${admin_hash}"
	hash="$(head -n 1 "${admin_hash}")"
	[[ "${hash}" == "\$6\$"* ]] || die "${admin_hash} must hold a SHA-512 crypt hash (openssl passwd -6)"
	mkdir -p "$(dirname "${dest}")"
	(
		umask 077
		printf '%s\n' \
			'timezone Europe/Brussels --utc' \
			'rootpw --lock' \
			"user --name=admin --groups=wheel --iscrypted --password=${hash}" > "${dest}"
	)
}

stage() {
	local profile="$1" staged="$2" binary
	cp -a "${description}/." "${staged}/"
	write_kickstart "${staged}/root/root/anaconda-ks.cfg"
	fetch_mpv_libs "${profile}" "${staged}/mpv-libs"
	fetch_tools "${profile}" "${staged}/root/usr/lib/egsob/tools"
	binary="${staged}/root/usr/bin/egsob"
	mkdir -p "$(dirname "${binary}")"
	if [[ "${profile}" == "VM" ]]; then fetch_vm_binary "${binary}"; else fetch_pi_binary "${binary}"; fi
	chmod 0755 "${binary}"
}

build() {
	local profile="$1" staged="$2" out="$3"
	sudo rm -rf "${out}"
	if [[ "${profile}" == "VM" ]]; then
		sudo kiwi-ng --profile=VM --type=oem --kiwi-file=egsob.kiwi system build \
			--description "${staged}" --target-dir "${out}"
	else
		sudo kiwi-ng --profile=Pi --type=oem --kiwi-file=egsob.kiwi system boxbuild \
			--box universal --aarch64 --machine virt --cpu cortex-a72 --box-smp-cpus 4 \
			--box-memory 8G --no-accel -- --description "${staged}" --target-dir "${out}"
	fi
	sudo chown -R "$(id -u):$(id -g)" "${out}"
}

main() {
	local profile="${1:-}" out
	[[ "${profile}" == "VM" || "${profile}" == "Pi" ]] || { sed -n '4,22p' "$0" >&2; exit 2; }
	[[ -f "${description}/egsob.kiwi" ]] || die "${description}/egsob.kiwi not found"
	staged="$(mktemp -d)"
	trap 'rm -rf "${staged}"' EXIT
	stage "${profile}" "${staged}"
	out="${cache}/$(tr '[:upper:]' '[:lower:]' <<< "${profile}")"
	build "${profile}" "${staged}" "${out}"
	echo "Image ready in ${out}:"
	ls -l "${out}"
}

main "$@"
