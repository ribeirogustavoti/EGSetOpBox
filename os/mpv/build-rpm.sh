#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Build Fedora 44's mpv with the upstream fence-leak fix and copy the
# mpv-libs RPM to OUTDIR (Chat Master D-215, D-217). Runs as root in a
# fedora:44 container (.github/workflows/mpv.yml).
#
# Usage: os/mpv/build-rpm.sh OUTDIR
set -euo pipefail

# The Fedora source RPM that is patched, and the suffix added to its release.
readonly MPV_NVR="mpv-0.41.0-5.fc44"
readonly EGSOB_SUFFIX="egsob1"

out="${1:?usage: os/mpv/build-rpm.sh OUTDIR}"
here="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "${out}"
out="$(cd "${out}" && pwd)"
top="${HOME}/rpmbuild"
spec="${top}/SPECS/mpv.spec"

dnf -y install rpm-build dnf5-plugins
work="$(mktemp -d)"
cd "${work}"
dnf -y download --srpm "${MPV_NVR}"
rpm -i "${MPV_NVR}.src.rpm"
cp "${here}/mpv-fence-leak.patch" "${top}/SOURCES/"

# %autosetup -p1 applies every Patch tag; the suffix makes the release sort
# after Fedora's (5.fc44.egsob1 > 5.fc44).
sed -i -e "s/^\(Release:[[:space:]]*.*\)$/\1.${EGSOB_SUFFIX}/" \
	-e '/^Source0:/a Patch100:       mpv-fence-leak.patch' "${spec}"
grep -q '^Patch100:' "${spec}"
grep -q "^Release:.*\.${EGSOB_SUFFIX}$" "${spec}"

dnf -y builddep "${spec}"
rpmbuild -bb "${spec}"
cp "${top}"/RPMS/*/mpv-libs-[0-9]*.rpm "${out}/"
ls -l "${out}"
