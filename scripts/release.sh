#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Builds the aarch64 release binary with .github/workflows/release.yml (Chat Master D-131,
# D-457) and downloads it.
#   scripts/release.sh            an untagged build of origin/main (manual dispatch)
#   scripts/release.sh vX.Y.Z     tags origin/main (annotated), pushes the tag and builds it
# The tag must be new and match the workspace version on origin/main. EGSOB_TAG_MESSAGE sets
# the tag's message (default "Release vX.Y.Z"). Needs git and a logged-in gh.
# The binary goes to target/aarch64-release/<tag or short commit>/egsob; the last two lines
# are "commit <short commit>" and the binary's path, for scripts/pi-deploy.sh.

set -euo pipefail

readonly WORKFLOW=release.yml
readonly ARTIFACT=egsob-aarch64

die() {
	echo "release: $*" >&2
	exit 1
}

require_tools() {
	local tool
	for tool in git gh; do
		command -v "${tool}" > /dev/null 2>&1 || die "${tool} is missing"
	done
}

# Checks that tag $1 is a new vX.Y.Z matching the workspace version at commit $2.
check_tag() {
	local tag="$1" commit="$2" version
	[[ "${tag}" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "tag ${tag} is not vX.Y.Z"
	[[ -z "$(git ls-remote --tags origin "refs/tags/${tag}")" ]] || die "tag ${tag} exists on origin"
	git rev-parse -q --verify "refs/tags/${tag}" > /dev/null && die "tag ${tag} exists here"
	version="$(git show "${commit}:Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)"
	[[ "${tag}" == "v${version}" ]] || die "tag ${tag} does not match version ${version}"
}

# Prints the id of the newest release run of commit $1 for event $2 created at or after $3.
find_run() {
	local commit="$1" event="$2" since="$3" run="" _
	for _ in $(seq 24); do
		run="$(gh run list --workflow "${WORKFLOW}" --event "${event}" --commit "${commit}" \
			--limit 5 --json databaseId,createdAt \
			--jq "[.[] | select(.createdAt >= \"${since}\")][0].databaseId // empty")"
		[[ -n "${run}" ]] && break
		sleep 5
	done
	[[ -n "${run}" ]] || die "no ${WORKFLOW} run for ${commit:0:7} after 2 minutes"
	echo "${run}"
}

main() {
	local tag="${1:-}" commit short since event name run out
	require_tools
	cd "$(git rev-parse --show-toplevel)"
	git fetch -q origin main
	commit="$(git rev-parse origin/main)"
	short="${commit:0:7}"
	since="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
	if [[ -n "${tag}" ]]; then
		check_tag "${tag}" "${commit}"
		git tag -a "${tag}" -m "${EGSOB_TAG_MESSAGE:-Release ${tag}}" "${commit}"
		git push -q origin "refs/tags/${tag}"
		event=push
		name="${tag}"
	else
		gh workflow run "${WORKFLOW}" --ref main
		event=workflow_dispatch
		name="${short}"
	fi
	run="$(find_run "${commit}" "${event}" "${since}")"
	echo "release: run ${run} for ${name} (${short})"
	gh run watch "${run}" --exit-status > /dev/null || die "run ${run} failed"
	out="target/aarch64-release/${name}"
	rm -rf "${out}"
	gh run download "${run}" --name "${ARTIFACT}" --dir "${out}"
	chmod 0755 "${out}/egsob"
	echo "commit ${short}"
	echo "${out}/egsob"
}

main "$@"
