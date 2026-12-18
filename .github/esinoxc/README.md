# @esinoxc/oxlint

[oxlint](https://oxc.rs) with one addition: JS plugins can see and report on the **whole file** of
`.vue`, `.svelte` and `.astro` files, not only the `<script>` blocks. That is what template linting
needs until oxlint ships language plugins
([oxc#30721](https://github.com/oxc-project/oxc/issues/30721)).

It is a temporary polyfill. Every release is the oxlint release with the same version number plus
one small patch, so moving back to stock oxlint only means removing the override.

## Install

Replace `oxlint` everywhere in the dependency tree, including the copy that Vite+ pins:

```yaml
# pnpm-workspace.yaml
overrides:
  oxlint: npm:@esinoxc/oxlint@1.98.0-1
```

With npm use `overrides` in `package.json`, with yarn `resolutions`. Keep the oxlint version equal
to the one your other tools expect. A `-<n>` suffix marks a fixed release of the same oxlint
version: `1.98.0` loads the stock native binary and does not work, use `1.98.0-1`.

## API for JS plugins

Three additions. They are feature-detectable, so a plugin can support stock oxlint too.

```js
const supported = "actualText" in context.sourceCode;
```

### `context.sourceCode.actualText`

The text of the whole file, without a BOM. For files that are linted as a whole (`.js`, `.ts`...) it
equals `sourceCode.text`.

### `context.sourceCode.actualOffset`

The UTF-16 offset of the current section (`sourceCode.text`) within `actualText`. `0` for whole
files.

### `context.report({ actualRange: [start, end] })`

Reports a range in `actualText` coordinates: UTF-16 offsets over the whole file. It takes the place
of `node` / `loc`; `message`, `messageId`, `data`, `fix` and `suggest` work as usual. Fixes and
suggestions of such a report use the same whole-file coordinates.

- A file with several `<script>` blocks runs each rule once per block. Identical reports with
  `actualRange` are kept once per file.
- `eslint-disable` comments in a `<script>` block apply to `actualRange` reports inside that block.
  oxlint does not read comments in templates, so a plugin has to handle those itself.

### Files without `<script>`

A partial file with no `<script>` block still runs JS plugins, on one empty section
(`sourceCode.text === ""`, `actualOffset === 0`). Stock oxlint skips such files.

## Platforms

Linux x64 and arm64 (glibc), Linux x64 (musl), macOS x64 and arm64, Windows x64.

## Maintenance

- Source: branch `esinoxc/<oxlint version>` of [Norbiros/oxc](https://github.com/Norbiros/oxc):
  the patch and this release tooling on top of the `oxlint_v<version>` tag. Most of the
  patch lives in `crates/oxc_linter/src/actual_source.rs`; the rest are small hooks.
- Release: push the tag `esinoxc-v<oxlint version>`, or `esinoxc-v<oxlint version>-<n>` to fix a
  release; `.github/workflows/esinoxc-release.yml` builds and publishes through npm trusted
  publishing. Every push to an `esinoxc/*` branch is a dry run. Semver sorts `<version>-<n>` below
  `<version>`, so after a `-<n>` release deprecate the broken one with `npm deprecate`.
- npm setup: `.github/esinoxc/setup-npm.sh` claims the package names and configures trusted
  publishing, once and after adding a platform.
- Upstream work this patch is based on: [oxc#20501](https://github.com/oxc-project/oxc/pull/20501)
  and [oxc#28720](https://github.com/oxc-project/oxc/pull/28720).
