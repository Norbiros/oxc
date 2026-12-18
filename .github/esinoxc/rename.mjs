// Renames the oxlint packages to the `@esinoxc` scope before building, so the generated
// `bindings.js` loads `@esinoxc/oxlint-binding-*` and never the stock `@oxlint/binding-*`.
// Usage: node .github/esinoxc/rename.mjs

import { readFileSync, writeFileSync } from "node:fs";

const PACKAGE_NAME = "@esinoxc/oxlint";
const BINDING_PACKAGE_NAME = "@esinoxc/oxlint-binding";
const REPOSITORY = "git+https://github.com/Norbiros/oxc";
const TARGETS = [
  "x86_64-unknown-linux-gnu",
  "aarch64-unknown-linux-gnu",
  "x86_64-unknown-linux-musl",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
  "x86_64-pc-windows-msvc",
];

const UPSTREAM_VERSION = JSON.parse(readFileSync("npm/oxlint/package.json", "utf8")).version;

// A tag `esinoxc-v<oxlint version>-<n>` republishes a fixed fork of the same oxlint version.
function releaseVersion() {
  const ref = process.env.GITHUB_REF_NAME ?? "";
  if (!ref.startsWith("esinoxc-v")) return UPSTREAM_VERSION;
  const version = ref.slice("esinoxc-v".length);
  if (!new RegExp(`^${UPSTREAM_VERSION.replaceAll(".", "\\.")}(-(0|[1-9]\\d*))?$`).test(version)) {
    throw new Error(`tag ${ref} does not match oxlint ${UPSTREAM_VERSION}`);
  }
  return version;
}

const RELEASE_VERSION = releaseVersion();

function update(path, change) {
  const pkg = JSON.parse(readFileSync(path, "utf8"));
  change(pkg);
  writeFileSync(path, `${JSON.stringify(pkg, null, 2)}\n`);
}

update("apps/oxlint/package.json", (pkg) => {
  pkg.napi.packageName = BINDING_PACKAGE_NAME;
  pkg.napi.targets = TARGETS;
});

update("npm/oxlint/package.json", (pkg) => {
  pkg.name = PACKAGE_NAME;
  pkg.description = "oxlint with whole-file access for JS plugins (actualText, actualRange), built for esinoxc";
  pkg.homepage = `https://github.com/Norbiros/oxc/blob/esinoxc/${UPSTREAM_VERSION}/.github/esinoxc/README.md`;
  pkg.version = RELEASE_VERSION;
  pkg.bugs = "https://github.com/Norbiros/oxc/issues";
  pkg.repository = { type: "git", url: REPOSITORY, directory: "npm/oxlint" };
  pkg.napi.packageName = BINDING_PACKAGE_NAME;
  pkg.napi.targets = TARGETS;
  delete pkg.optionalDependencies;
});

// `napi build` regenerates `bindings.js` only in the build jobs; the publish job bundles the
// committed copy, which would otherwise load the stock binary from `@oxlint/binding-*`.
const BINDINGS = "apps/oxlint/src-js/bindings.js";
const bindings = readFileSync(BINDINGS, "utf8");
const renamed = bindings.replaceAll("@oxlint/binding-", `${BINDING_PACKAGE_NAME}-`);
if (renamed === bindings) throw new Error(`${BINDINGS}: no @oxlint/binding-* names to rename`);
writeFileSync(
  BINDINGS,
  renamed
    .replaceAll(`!== '${UPSTREAM_VERSION}'`, `!== '${RELEASE_VERSION}'`)
    .replaceAll(`expected ${UPSTREAM_VERSION} but`, `expected ${RELEASE_VERSION} but`),
);
