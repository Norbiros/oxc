//! Files of any type the linter cannot load itself (YAML, JSON, CSS, ...), linted only by JS plugins
//! through `sourceCode.actualText`.
//!
//! Such a file is linted only if an override names it in `files` and enables a JS plugin rule there.
//! Top-level rules, native rules and catch-all overrides like `src/**` do not apply to it.

use std::{path::Path, sync::Arc};

use rustc_hash::FxHashMap;

use crate::{
    config::{Config, ConfigStore, ResolvedLinterState},
    loader::Loader,
};

pub fn is_data_file(path: &Path) -> bool {
    !Loader::can_load(path)
}

impl Config {
    pub(crate) fn resolve_data_file(&self, path: &Path) -> ResolvedLinterState {
        let config_dir =
            self.base.config.path.as_ref().and_then(|config_path| config_path.parent());
        let relative_path = config_dir
            .and_then(|dir| path.strip_prefix(dir).ok())
            .unwrap_or(path)
            .to_string_lossy();

        let mut external_rules = FxHashMap::default();
        for config in self.overrides.iter().filter(|config| {
            !config.rules.external_rules.is_empty()
                && config.files.is_explicit_match(&relative_path)
                && !config.exclude_files.is_match(&relative_path)
        }) {
            for &(rule_id, options_id, severity) in &config.rules.external_rules {
                external_rules.insert(rule_id, (options_id, severity));
            }
        }

        ResolvedLinterState {
            rules: Arc::from([]),
            config: Arc::clone(&self.base.config),
            external_rules: external_rules
                .into_iter()
                .filter(|(_, (_, severity))| severity.is_warn_deny())
                .map(|(rule_id, (options_id, severity))| (rule_id, options_id, severity))
                .collect(),
            react_compiler_env_options: Arc::default(),
        }
    }
}

impl ConfigStore {
    /// `false` for a data file which no JS plugin rule is enabled for.
    pub fn should_lint(&self, path: &Path) -> bool {
        !is_data_file(path) || !self.resolve(path).external_rules.is_empty()
    }
}

#[cfg(test)]
mod test {
    use std::path::Path;

    use rustc_hash::FxHashMap;
    use serde_json::json;

    use super::is_data_file;
    use crate::{ConfigStore, ConfigStoreBuilder, ExternalPluginStore, Oxlintrc};

    fn config_store(config: serde_json::Value) -> ConfigStore {
        let mut plugins = ExternalPluginStore::new(true);
        plugins.register_plugin("./js.js".into(), "js".into(), 0, vec!["a".into(), "b".into()]);
        let oxlintrc: Oxlintrc = serde_json::from_value(config).unwrap();
        let config = ConfigStoreBuilder::from_oxlintrc(true, oxlintrc, None, &mut plugins, None)
            .unwrap()
            .build(&mut plugins)
            .unwrap();
        ConfigStore::new(config, FxHashMap::default(), plugins)
    }

    #[test]
    fn test_is_data_file() {
        assert!(is_data_file(Path::new("a/pnpm-workspace.yaml")));
        assert!(is_data_file(Path::new("Dockerfile")));
        assert!(is_data_file(Path::new(".env.local")));
        assert!(!is_data_file(Path::new("App.vue")));
        assert!(!is_data_file(Path::new("types.d.ts")));
    }

    #[test]
    fn test_data_files_need_an_override_naming_them() {
        let store = config_store(json!({
            "rules": { "js/a": "error", "no-debugger": "error" },
            "overrides": [
                { "files": ["src/**", "*"], "rules": { "js/b": "error" } },
                { "files": ["*.yml"], "rules": { "no-debugger": "error" } },
                {
                    "files": ["*.yaml"],
                    "excludeFiles": ["pnpm-lock.yaml"],
                    "rules": { "js/b": "error", "unicorn/filename-case": "error" }
                },
                { "files": ["off.yaml"], "rules": { "js/b": "off" } },
                { "files": ["Dockerfile", "*.toml"], "rules": { "js/b": "error" } }
            ]
        }));

        for path in ["src/index.js", "src/pnpm-workspace.yaml", "src/Dockerfile", "a.toml"] {
            assert!(store.should_lint(Path::new(path)), "{path}");
        }
        for path in
            ["src/en.json", "src/logo.png", "ci.yml", "pnpm-lock.yaml", "off.yaml", "LICENSE"]
        {
            assert!(!store.should_lint(Path::new(path)), "{path}");
        }

        let resolved = store.resolve(Path::new("src/pnpm-workspace.yaml"));
        assert!(resolved.rules.is_empty());
        let [(rule_id, ..)] = *resolved.external_rules else { panic!("expected one rule") };
        assert_eq!(store.resolve_plugin_rule_names(rule_id), ("js", "b"));
    }
}
