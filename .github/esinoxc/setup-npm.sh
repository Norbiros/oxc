#!/usr/bin/env bash
# One-time npm setup: claims the package names with a 0.0.0 placeholder, then lets
# `esinoxc-release.yml` publish them through OIDC trusted publishing (no token).
# Run after `npm login`. Re-run after adding a platform to TARGETS in rename.mjs.

set -euo pipefail

packages=(
  @esinoxc/oxlint
  @esinoxc/oxlint-binding-linux-x64-gnu
  @esinoxc/oxlint-binding-linux-arm64-gnu
  @esinoxc/oxlint-binding-linux-x64-musl
  @esinoxc/oxlint-binding-darwin-x64
  @esinoxc/oxlint-binding-darwin-arm64
  @esinoxc/oxlint-binding-win32-x64-msvc
)

npx --yes fledgling add "${packages[@]}" --new --skip-trust --yes

for package in "${packages[@]}"; do
  # Scoped packages start restricted, and `publish --access public` only applies to new packages.
  npm access set status=public "$package"
  npm trust github "$package" \
    --repository Norbiros/oxc \
    --file esinoxc-release.yml \
    --environment npm \
    --allow-publish \
    --yes
done
