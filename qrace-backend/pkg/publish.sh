#!/usr/bin/env bash
# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# Uploads packages into the project's generic package registry, as tergite-backend under the
# tag's version, and lists them in published/ for the release job: from the repo root in a
# tag's pipeline, `pkg/publish.sh dist/*.deb`. Each job uploads what it built. CI provides
# CI_API_V4_URL, CI_PROJECT_ID, CI_JOB_TOKEN, CI_JOB_ID and CI_COMMIT_TAG.

set -euo pipefail

(($#)) || {
	echo "nothing to publish" >&2
	exit 1
}
registry="$CI_API_V4_URL/projects/$CI_PROJECT_ID/packages/generic/tergite-backend/${CI_COMMIT_TAG#v}"

mkdir -p published
for file in "$@"; do
	name=$(basename "$file")
	echo "-> $name"
	# the body says which limit refused it: an nginx page or GitLab's own message
	curl --fail-with-body --silent --show-error --header "JOB-TOKEN: $CI_JOB_TOKEN" \
		--write-out '\n' --upload-file "$file" "$registry/${name//+/%2B}"
	echo "$name" >>"published/$CI_JOB_ID"
done
