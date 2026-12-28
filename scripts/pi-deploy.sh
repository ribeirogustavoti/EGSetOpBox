#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Swaps the program on the Pi without a new image (Chat Master D-456, D-457):
#   scripts/pi-deploy.sh <aarch64 egsob> <short commit>
# Sends the binary with egsob.service, egsob-pipewire.service, egsob-wireplumber.service,
# 90-egsob.conf, egsob-maintain.service, egsob-maintain.timer and the journal's 50-egsob.conf
# (D-509, D-511) as they are at <short commit> (the commit the binary was built from), clears
# the upload folder after the install (D-514), then runs the health check: after EGSOB_HEALTH_WAIT seconds (default 120) egsob must be active,
# print that commit, have no restart and no crash in its own lines since it started (they
# carry the tag egsob and belong to its login session, not to egsob.service: PAMName=login).
# A failed check leaves the update in place (roll forward, D-456) and exits 1.
# EGSOB_PI is the SSH host (default egsob-pi). Its helper offers these commands:
#   clear | upload <name> (file on stdin) | install | status | journal <lines> <unit> |
#   log <lines> (egsob's own lines since egsob.service last started)
# How the host is reached stays outside the repository (D-456).

set -euo pipefail

readonly FILES=(
	os/kiwi/root/usr/lib/systemd/system/egsob.service
	os/kiwi/root/usr/lib/systemd/system/egsob-pipewire.service
	os/kiwi/root/usr/lib/systemd/system/egsob-wireplumber.service
	os/kiwi/root/usr/share/wireplumber/wireplumber.conf.d/90-egsob.conf
	os/kiwi/root/usr/lib/systemd/system/egsob-maintain.service
	os/kiwi/root/usr/lib/systemd/system/egsob-maintain.timer
	os/kiwi/root/usr/lib/systemd/journald.conf.d/50-egsob.conf
)
readonly CRASH='panicked|segfault|core dumped'
pi=(ssh -o BatchMode=yes "${EGSOB_PI:-egsob-pi}")
# The staging directory, removed on exit (global: the trap runs after main returns).
dir=""

die() {
	echo "pi-deploy: $*" >&2
	exit 1
}

# Copies binary $1, the FILES at commit $2 and their SHA256SUMS to directory $3.
stage() {
	local binary="$1" commit="$2" dir="$3" file
	install -m 0755 "${binary}" "${dir}/egsob"
	for file in "${FILES[@]}"; do
		git show "${commit}:${file}" > "${dir}/$(basename "${file}")"
	done
	(cd "${dir}" && sha256sum -- * > SHA256SUMS)
}

send() {
	local dir="$1" file name
	"${pi[@]}" clear
	for file in "${dir}"/*; do
		name="$(basename "${file}")"
		"${pi[@]}" upload "${name}" < "${file}"
	done
	"${pi[@]}" install
	"${pi[@]}" clear
}

# Fails when egsob is not active, does not print commit $1, restarted, or crashed since it
# last started.
health() {
	local short="$1" status
	sleep "${EGSOB_HEALTH_WAIT:-120}"
	status="$("${pi[@]}" status)"
	echo "${status}"
	grep -q "(${short}," <<< "${status}" || die "health: another version"
	[[ "$(sed -n 2p <<< "${status}")" == active ]] || die "health: egsob is not active"
	grep -qx 'NRestarts=0' <<< "${status}" || die "health: egsob restarted"
	if "${pi[@]}" log 2000 | grep -E -i "${CRASH}"; then
		die "health: crash in the journal"
	fi
	echo "pi-deploy: health OK"
}

main() {
	local binary="${1:-}" commit="${2:-}" short
	[[ -f "${binary}" && -n "${commit}" ]] || die "usage: scripts/pi-deploy.sh <aarch64 egsob> <short commit>"
	file -b "${binary}" | grep -q 'ARM aarch64' || die "${binary} is not an aarch64 program"
	binary="$(realpath "${binary}")"
	cd "$(git rev-parse --show-toplevel)"
	short="$(git rev-parse --short=7 --verify "${commit}^{commit}")" || die "unknown commit ${commit}"
	dir="$(mktemp -d)"
	trap 'rm -rf "${dir}"' EXIT
	stage "${binary}" "${short}" "${dir}"
	send "${dir}"
	health "${short}"
}

main "$@"
