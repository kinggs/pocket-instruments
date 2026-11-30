#!/bin/sh
# CI's Linux image (ci-linux.Dockerfile): pulled from GitHub's container registry if it is
# there, built (and pushed, if the token may) if not. Its tag is a hash of the files it is made
# from, so a change to any of them makes a new one. The Rack workflow's Linux job and the
# release's terminal job both call this; run from the repository root, in GitHub Actions:
#
#   GH_TOKEN=<the run's token> sh rack/ci-linux-image.sh     prints the image's name last
#
# A pull request from a fork, or a job whose token may only read packages, cannot push: it
# builds the image and uses it for that run only.
#
# SPDX-License-Identifier: MIT
set -eu
tag=$(cat rack/ci-linux.Dockerfile rack/ci-linux-setup.sh rust-toolchain.toml | sha256sum | cut -c1-16)
repo=$(echo "$GITHUB_REPOSITORY" | tr '[:upper:]' '[:lower:]')
image="ghcr.io/$repo/pi-rack-linux:$tag"
echo "$GH_TOKEN" | docker login ghcr.io -u "$GITHUB_ACTOR" --password-stdin >&2
start=$(date +%s)
if docker pull -q "$image" >&2; then
    how=pulled
else
    docker build -q -f rack/ci-linux.Dockerfile -t "$image" . >&2
    if docker push -q "$image" >&2; then how="built and pushed"; else how="built, not pushed (no write access to the registry)"; fi
fi
echo "Linux image $how in $(( $(date +%s) - start )) s: $image" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}" >&2
echo "$image"
