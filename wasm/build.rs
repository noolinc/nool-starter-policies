use regex_lite::Regex;
use serde::Deserialize;
use std::{collections::BTreeSet, env, fs, path::PathBuf};

#[derive(Deserialize)]
struct Policy {
    inv_id: String,
    title: String,
    mode: Mode,
    when: Option<Conditions>,
    forbids: [Predicate; 1],
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Blocking,
    Warning,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conditions {
    all_of: Vec<Predicate>,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Predicate {
    Path { semantic_path_matches: String },
    Diff { diff_matches: String },
    MutationKind { mutation_kind_is: String },
    Not { not: Box<Predicate> },
}

fn checked(pattern: &str) -> &str {
    Regex::new(pattern).unwrap_or_else(|error| panic!("Invalid pattern {pattern}: {error}"));
    pattern
}

fn main() {
    println!("cargo:rerun-if-changed=../starter-policies");
    println!("cargo:rerun-if-env-changed=NOOL_STARTER_ENFORCE");
    let requested = env::var("NOOL_STARTER_ENFORCE").unwrap_or_default();
    let mut enforce: BTreeSet<_> = requested
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect();
    let mut paths: Vec<_> = fs::read_dir("../starter-policies")
        .expect("read starter-policies")
        .map(|entry| entry.expect("read policy entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    paths.sort();

    let mut table = String::from("&[\n");
    for path in paths {
        let yaml = fs::read_to_string(&path).expect("read policy");
        let policy: Policy = serde_yaml::from_str(&yaml)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let action = yaml
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("# "))
            .expect("policy must begin with a remediation comment");
        let (path_pattern, exclude, content_pattern, blocking) = match (
            policy.when,
            policy.forbids,
            policy.mode,
        ) {
            (
                Some(Conditions { all_of }),
                [
                    Predicate::Path {
                        semantic_path_matches,
                    },
                ],
                Mode::Blocking,
            ) => {
                let [Predicate::Not { not }] = all_of.as_slice() else {
                    panic!("Expected a deletion exemption in {}", path.display());
                };
                assert!(
                    matches!(not.as_ref(), Predicate::MutationKind { mutation_kind_is } if mutation_kind_is == "delete"),
                    "Expected a deletion exemption in {}",
                    path.display()
                );
                (semantic_path_matches, None, None, true)
            }
            (Some(Conditions { all_of }), [Predicate::Diff { diff_matches }], Mode::Warning) => {
                match all_of.as_slice() {
                    [
                        Predicate::Path {
                            semantic_path_matches,
                        },
                    ] => (
                        semantic_path_matches.clone(),
                        None,
                        Some(diff_matches),
                        false,
                    ),
                    [
                        Predicate::Path {
                            semantic_path_matches,
                        },
                        Predicate::Not { not },
                    ] => {
                        let Predicate::Path {
                            semantic_path_matches: excluded,
                        } = not.as_ref()
                        else {
                            panic!("Expected path exclusion in {}", path.display());
                        };
                        (
                            semantic_path_matches.clone(),
                            Some(excluded.clone()),
                            Some(diff_matches),
                            false,
                        )
                    }
                    _ => panic!("Unsupported path conditions in {}", path.display()),
                }
            }
            _ => panic!("Unsupported starter policy shape in {}", path.display()),
        };
        let blocking = enforce.remove(policy.inv_id.as_str()) || blocking;
        use std::fmt::Write;
        writeln!(
            table,
            "    Rule {{ id: {:?}, title: {:?}, action: {:?}, path: {:?}, exclude: {:?}, content: {:?}, blocking: {} }},",
            policy.inv_id, policy.title, action, checked(&path_pattern),
            exclude.as_deref().map(checked), content_pattern.as_deref().map(checked), blocking,
        ).expect("write rule");
    }
    assert!(enforce.is_empty(), "Unknown policy IDs: {enforce:?}");
    table.push_str("]\n");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(output.join("rules.rs"), table).expect("write rule table");
}
