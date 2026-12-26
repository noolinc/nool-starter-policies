use serde::Deserialize;
use std::{collections::BTreeSet, env, fmt::Write, fs, path::PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    id: String,
    code: u32,
    message: String,
    trigger: Selector,
    #[serde(default)]
    require: Vec<Selector>,
    #[serde(default)]
    forbid: Vec<Selector>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Change {
    #[default]
    Any,
    Delete,
    AddOrUpdate,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selector {
    paths: Vec<String>,
    suffix: Option<String>,
    #[serde(default)]
    change: Change,
}

impl Selector {
    fn render(&self, id: &str) -> String {
        assert!(
            !self.paths.is_empty(),
            "{id}: selector needs at least one path"
        );
        for path in &self.paths {
            assert!(
                !path.contains(['\\', ':', '*', '?', '[', ']', '{', '}'])
                    && !path.chars().any(char::is_control)
                    && path
                        .trim_end_matches('/')
                        .split('/')
                        .all(|part| { !part.is_empty() && part != "." && part != ".." })
                    && !path.contains("//"),
                "{id}: {path:?} must be an exact repository-relative path or a directory ending in /"
            );
        }
        if let Some(suffix) = &self.suffix {
            assert!(
                suffix.starts_with('.')
                    && suffix.len() > 1
                    && !suffix.contains(['/', '\\', '*', '?'])
                    && !suffix.chars().any(char::is_whitespace),
                "{id}: use a filename suffix such as .md"
            );
        }
        let deleted = match self.change {
            Change::Any => None,
            Change::Delete => Some(true),
            Change::AddOrUpdate => Some(false),
        };
        format!(
            "Selector {{ paths: &{:?}, suffix: {:?}, deleted: {deleted:?} }}",
            self.paths, self.suffix
        )
    }
}

fn render(profile: Profile) -> String {
    assert!(
        !profile.rules.is_empty(),
        "profile must contain at least one rule"
    );
    let mut ids = BTreeSet::new();
    let mut codes = BTreeSet::new();
    let mut output = String::from("&[\n");

    for rule in &profile.rules {
        let id = &rule.id;
        assert!(
            !id.is_empty()
                && id
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-'),
            "invalid rule id {id:?}: use uppercase letters, digits, and hyphens"
        );
        assert!(ids.insert(id), "duplicate rule id {id}");
        assert!(
            rule.code != 0 && codes.insert(rule.code),
            "{id}: reason code must be nonzero and unique"
        );
        assert!(!rule.message.trim().is_empty(), "{id}: message is required");
        assert!(
            !rule.require.is_empty() || !rule.forbid.is_empty(),
            "{id}: declare at least one require or forbid selector"
        );
        assert!(
            rule.require
                .iter()
                .all(|selector| !matches!(selector.change, Change::Delete)),
            "{id}: a deleted file cannot satisfy a required companion"
        );
        let require = rule
            .require
            .iter()
            .map(|selector| selector.render(id))
            .collect::<Vec<_>>()
            .join(", ");
        let forbid = rule
            .forbid
            .iter()
            .map(|selector| selector.render(id))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            output,
            "    Rule {{ id: {id:?}, code: {}, message: {:?}, trigger: {}, require: &[{require}], forbid: &[{forbid}] }},",
            rule.code, rule.message, rule.trigger.render(id)
        ).expect("write generated rule");
    }
    output.push_str("]\n");
    output
}

fn main() {
    println!("cargo:rerun-if-changed=policy.toml");
    println!("cargo:rerun-if-changed=default.toml");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    for (input, generated) in [
        ("policy.toml", "rules.rs"),
        ("default.toml", "default_rules.rs"),
    ] {
        let text = fs::read_to_string(input).unwrap_or_else(|error| panic!("{input}: {error}"));
        let profile = toml::from_str(&text).unwrap_or_else(|error| panic!("{input}: {error}"));
        fs::write(output.join(generated), render(profile)).expect("write generated rules");
    }
}
