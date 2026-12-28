#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# VM smoke test against the libvirt VM "egsob" (Chat Master D-51, D-134).
# Run on the laptop (image host), as a member of the libvirt group, from the
# copied repository files (M1 checks: Chat Master D-169, D-212, D-237; M2: D-252;
# M3: D-271; M4: D-291; M5: D-313; M6: D-336, D-337; M10: D-369, D-411; M7: D-423;
# M16: D-513):
#   vm/smoke.sh
# Needs the VM from docs/vm-libvirt.md with initial-setup done. Starts the VM
# if it is off, runs the checks (no screenshot: QEMU cannot capture the 3D
# display, D-139; look at virt-manager instead), saves everything to
# ~/.cache/egsob/smoke/<UTC time>/ and exits non-zero if a check fails.
# EGSOB_VM selects another libvirt domain (default: egsob).

set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
domain="${EGSOB_VM:-egsob}"
virsh=(virsh -c qemu:///system)
out="${XDG_CACHE_HOME:-${HOME}/.cache}/egsob/smoke/$(date -u +%Y%m%dT%H%M%SZ)"
# Down then Up leaves the list's focus on the first item (D-252); Left then Right show the
# last group, then every channel again, with the focus on the first row (D-305).
keys=(down up left right)
# Channel 2, the Euronews add-on's YouTube live in Portuguese (D-304, D-496).
first_item="Euronews em Português"
failures=0
ip=""
# Journal lines from before this time do not count: the VM's time, in seconds since 1970,
# when the keys start.
since="@0"

mkdir -p "${out}"
exec > >(tee "${out}/smoke.log") 2>&1

result() {
	local name="$1" ok="$2"
	if [[ "${ok}" == "yes" ]]; then
		echo "PASS ${name}"
	else
		echo "FAIL ${name}"
		failures=$((failures + 1))
	fi
}

vm_ssh() {
	ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR \
		-o ConnectTimeout=5 -o BatchMode=yes "admin@${ip}" "$@"
}

# Runs vm/vivid-cec.sh inside the VM by piping it over SSH.
vivid() {
	vm_ssh bash -s -- "$@" < "${here}/vivid-cec.sh"
}

find_ip() {
	"${virsh[@]}" domifaddr "${domain}" 2> /dev/null |
		awk '/ipv4/ {sub(/\/.*/, "", $4); print $4; exit}'
}

wait_ready() {
	local timeout="$1" waited=0
	if [[ "$("${virsh[@]}" domstate "${domain}")" != "running" ]]; then
		"${virsh[@]}" start "${domain}"
	fi
	until ip="$(find_ip)" && [[ -n "${ip}" ]] && vm_ssh true 2> /dev/null; do
		((waited += 5))
		((waited < timeout)) || return 1
		sleep 5
	done
	echo "VM ${domain} ready at ${ip}"
}

check_version() {
	local actual
	actual="$(vm_ssh egsob 2>&1 || true)"
	echo "egsob prints: ${actual}"
	if [[ "${actual}" =~ ^egsob\ [0-9]+\.[0-9]+\.[0-9]+\ \( ]]; then result version yes; else result version no; fi
}

check_service() {
	local state
	state="$(vm_ssh systemctl is-active egsob 2>&1 || true)"
	echo "egsob.service: ${state}"
	if [[ "${state}" == "active" ]]; then result service yes; else result service no; fi
}

# PipeWire and WirePlumber run as egsob for Bluetooth speakers (M8); the VM has no adapter,
# so egsob says why its speakers' thread stopped.
check_bluetooth() {
	local state
	state="$(vm_ssh systemctl is-active egsob-pipewire egsob-wireplumber 2>&1 | paste -sd ' ' || true)"
	echo "egsob-pipewire, egsob-wireplumber: ${state}"
	if [[ "${state}" == "active active" ]]; then result pipewire yes; else result pipewire no; fi
	check_journal bluetooth "egsob: bluetooth: "
}

check_cec() {
	local pressed monitor_pid
	vivid setup
	vivid monitor 20 > "${out}/cec-monitor.log" 2>&1 &
	monitor_pid=$!
	sleep 3
	vivid send "${keys[@]}"
	wait "${monitor_pid}" || true
	pressed="$(grep -ci 'user_control_pressed' "${out}/cec-monitor.log" || true)"
	echo "USER_CONTROL_PRESSED received: ${pressed} of ${#keys[@]}"
	if ((pressed >= ${#keys[@]})); then result cec-keys yes; else result cec-keys no; fi
}

# Once Home shows, CEC Left, Down and Select from the TV open Live TV from the menu (D-327,
# D-337); once the list shows, CEC Down and Select play its second channel (D-252, D-496).
check_select() {
	check_journal home "egsob: home shown ("
	since="@$(vm_ssh date +%s)"
	vivid send left down select
	check_journal list "egsob: list shown"
	vivid send down select
}

# egsob's database and key file in its state directory (D-271).
check_data() {
	local key
	check_journal database "egsob: database ready (schema 3)"
	key="$(vm_ssh "stat -c '%a %U' /var/lib/egsob/secret.key" 2>&1 || true)"
	echo "secret.key: ${key}"
	if [[ "${key}" == "600 egsob" ]] && vm_ssh test -f /var/lib/egsob/egsob.db; then
		result data yes
	else
		result data no
	fi
}

check_mpv() {
	local package
	package="$(vm_ssh rpm -q mpv-libs 2>&1 || true)"
	echo "mpv-libs: ${package}"
	if [[ "${package}" == mpv-libs-* ]]; then result mpv-libs yes; else result mpv-libs no; fi
}

# Runs "$@" in the VM every 5 s until it succeeds, for at most $1 seconds.
vm_wait() {
	local timeout="$1" waited=0
	shift
	until vm_ssh "$@" > /dev/null 2>&1; do
		((waited += 5))
		((waited < timeout)) || return 1
		sleep 5
	done
}

check_tools() {
	local timer
	timer="$(vm_ssh systemctl is-active egsob-tools-update.timer 2>&1 || true)"
	echo "egsob-tools-update.timer: ${timer}"
	# The image ships both tools and tmpfiles copies them to /var/lib/egsob at boot (D-281).
	if [[ "${timer}" == "active" ]] && vm_ssh test -x /usr/lib/egsob/tools/deno/deno \
		-a -x /usr/lib/egsob/tools/yt-dlp/yt-dlp -a -x /var/lib/egsob/deno/deno \
		-a -x /var/lib/egsob/yt-dlp/yt-dlp; then
		result yt-dlp yes
	else
		result yt-dlp no
	fi
}

# The daily update, 2 min after boot, reads the release of the add-ons and finds the image's
# up to date, or installs a newer one (D-369): its line is `add-ons: up to date` or
# `add-ons: <id> <version> installed`.
check_addon_update() {
	local unit="journalctl -b -u egsob-tools-update.service --no-pager"
	if vm_wait 300 "${unit} | grep -qE 'add-ons: (up to date|.* installed)'"; then
		result addon-update yes
	else
		vm_ssh "${unit} | grep -F 'add-ons: '" || echo "no add-ons line yet"
		result addon-update no
	fi
}

# The daily cleanup's timer is active, and a run started now writes its line (D-511, D-513):
# `maintenance: <size> freed (…)`.
check_maintain() {
	local timer unit="journalctl -b -u egsob-maintain.service --no-pager"
	timer="$(vm_ssh systemctl is-active egsob-maintain.timer 2>&1 || true)"
	echo "egsob-maintain.timer: ${timer}"
	vm_ssh sudo -n systemctl start egsob-maintain.service || true
	if [[ "${timer}" == "active" ]] && vm_wait 60 "${unit} | grep -qE 'maintenance: .* freed'"; then
		result maintain yes
	else
		result maintain no
	fi
}

# Passes when egsob's journal lines (tag egsob) have the line $2 within 180 s: those of this
# boot from ${since} on.
check_journal() {
	local name="$1" line="$2"
	if vm_wait 180 "journalctl -b -t egsob --since '${since}' --no-pager | grep -qF '${line}'"; then
		echo "journal has: ${line}"
		result "${name}" yes
	else
		echo "journal lacks: ${line}"
		result "${name}" no
	fi
}

# No line of egsob's in this boot's journal holds an address (D-399, D-411): it could hold a
# token. Read once the first channel has played for a while, since a live stream's address is
# read again every few seconds.
check_addresses() {
	local journal lines
	sleep 20
	journal="$(vm_ssh journalctl -b -t egsob --no-pager 2> /dev/null || true)"
	lines="$(grep -cF '://' <<< "${journal}" || true)"
	echo "journal lines of egsob: $(wc -l <<< "${journal}"), with an address: ${lines}"
	if [[ "${journal}" == *"egsob: playing: "* && "${lines}" == "0" ]]; then
		result addresses yes
	else
		result addresses no
	fi
}

# From the video, Back goes to the list and Back again to the sidebar, Up to Home and OK opens
# it (M11). Its banner and rows come late and in no fixed order (the banner takes the focus
# when it shows), so after a pause Down goes past the last row, and OK opens each row's first
# title from the bottom up, Back and Up going to the row above, until egsob writes
# "details: Big Buck Bunny". Back is cec-ctl's `back` (0x0d): v4l-utils 1.32 has no `exit`
# and sends an unknown name as `select`.
open_bunny() {
	local rows i moves=()
	vivid send back back up select
	sleep 12
	rows="$(vm_ssh journalctl -t egsob --since "${since}" --no-pager 2> /dev/null |
		sed -n 's/.*egsob: home shown (\([0-9]*\) rows).*/\1/p' | tail -n 1 || true)"
	rows="${rows:-1}"
	for ((i = 0; i <= rows; i++)); do moves+=(down); done
	vivid send "${moves[@]}"
	for ((i = 0; i < rows; i++)); do
		vivid send select
		sleep 3
		if vm_ssh "journalctl -t egsob --since '${since}' --no-pager | grep -qF 'egsob: details: Big Buck Bunny'"; then
			return 0
		fi
		vivid send back up
	done
	return 1
}

# On Big Buck Bunny's details OK asks its streams, and the third, its torrent, plays (D-423);
# when it was watched before, OK answers the resume question. The streams come without a
# journal line, hence the pauses.
check_torrent() {
	since="@$(vm_ssh date +%s)"
	if open_bunny; then result torrent-details yes; else result torrent-details no; fi
	sleep 5
	vivid send select
	sleep 10
	vivid send down down select
	sleep 5
	if ! vm_ssh "journalctl -t egsob --since '${since}' --no-pager | grep -qF 'egsob: stremio stream: Big Buck Bunny'"; then
		vivid send select
	fi
	check_journal torrent-pick "egsob: stremio stream: Big Buck Bunny"
	check_journal torrent "egsob: torrent: Big Buck Bunny.mp4 ready"
	check_journal torrent-playing "egsob: playing: Big Buck Bunny"
}

collect() {
	vm_ssh journalctl -b --no-pager > "${out}/journal.txt" 2>&1 || true
	vm_ssh journalctl -b -t egsob --no-pager > "${out}/journal-egsob.txt" 2>&1 || true
}

main() {
	echo "Smoke test output: ${out}"
	if wait_ready 180; then result boot yes; else result boot no; exit 1; fi
	check_version
	check_service
	check_data
	# The image ships twelve add-ons: three news channels, RTBF Auvio, RTP, France 24, TV5Monde,
	# Euronews, Sky News, DW, RAI and Arte (D-291, D-304, D-464, D-468, D-469).
	check_journal addons "egsob: add-ons ready (12)"
	# Their sixteen channels (D-305, D-313, D-464, D-468).
	check_journal channels "egsob: channels ready (16)"
	# The guide feed is downloaded and stored at start (D-311, D-313).
	check_journal guide "egsob: guide ready ("
	# The image adds the test Stremio add-on, whose catalog becomes a row of Home (D-337,
	# D-345).
	check_journal stremio "egsob: stremio add-ons ready ("
	check_journal stremio-row 'egsob: stremio catalog "Blender open movies · EGSetOpBox test": 2 titles'
	# Arte's catalogs are rows of Home too (D-469, D-470).
	check_journal arte-row 'egsob: add-on catalog "Documentaries · Arte": '
	check_journal mode "Rendering at 1920x1080"
	check_bluetooth
	check_cec
	check_select
	check_mpv
	check_tools
	check_addon_update
	check_maintain
	check_journal playing "egsob: playing: ${first_item}"
	check_addresses
	check_torrent
	collect
	echo "Failures: ${failures}"
	((failures == 0))
}

main "$@"
