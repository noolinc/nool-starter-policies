#![allow(unsafe_op_in_unsafe_fn)]

use nool_aram_policy_sdk::{Policy, PolicyContext, PolicyResult, policy};
use nool_policy_abi::models::KnotPayload;

struct ChangeGovernance;

policy!(ChangeGovernance);

const RULES: &[Rule] = include!(concat!(env!("OUT_DIR"), "/rules.rs"));

impl Policy for ChangeGovernance {
    fn name() -> &'static str {
        "nool_change_governance"
    }

    fn evaluate(ctx: &PolicyContext) -> PolicyResult {
        let mut changes = Vec::new();
        collect(&ctx.knot.transform.payload, &mut changes);
        for rule in RULES {
            if rule.violates(&changes) {
                return PolicyResult::deny(rule.code, rule.message(&changes));
            }
        }
        PolicyResult::allow()
    }
}

#[derive(Clone, Copy)]
struct FileChange<'a> {
    path: &'a str,
    deleted: bool,
}

fn collect<'a>(payload: &'a KnotPayload<'_>, changes: &mut Vec<FileChange<'a>>) {
    match payload {
        KnotPayload::Mutation {
            kind,
            semantic_path,
            ..
        } => changes.push(FileChange {
            path: semantic_path,
            deleted: kind == "delete",
        }),
        KnotPayload::Synthesis(proposals) => {
            for proposal in proposals {
                collect(&proposal.payload, changes);
            }
        }
        _ => {}
    }
}

struct Selector {
    paths: &'static [&'static str],
    suffix: Option<&'static str>,
    deleted: Option<bool>,
}

impl Selector {
    fn matches(&self, file: FileChange<'_>) -> bool {
        self.deleted.is_none_or(|deleted| file.deleted == deleted)
            && self.suffix.is_none_or(|suffix| file.path.ends_with(suffix))
            && self.paths.iter().any(|path| {
                if path.ends_with('/') {
                    file.path.starts_with(path)
                } else {
                    file.path == *path
                }
            })
    }

    fn describe(&self) -> String {
        let mut description = self.paths.join(" or ");
        if let Some(suffix) = self.suffix {
            description.push_str(&format!(" (filename ending in {suffix})"));
        }
        description
    }
}

struct Rule {
    id: &'static str,
    code: u32,
    message: &'static str,
    trigger: Selector,
    require: &'static [Selector],
    forbid: &'static [Selector],
}

impl Rule {
    fn missing_required(selector: &Selector, changes: &[FileChange<'_>]) -> bool {
        !changes
            .iter()
            .any(|file| !file.deleted && selector.matches(*file))
    }

    fn has_forbidden(selector: &Selector, changes: &[FileChange<'_>]) -> bool {
        changes.iter().any(|file| selector.matches(*file))
    }

    fn violates(&self, changes: &[FileChange<'_>]) -> bool {
        self.has_trigger(changes)
            && (self
                .require
                .iter()
                .any(|selector| Self::missing_required(selector, changes))
                || self
                    .forbid
                    .iter()
                    .any(|selector| Self::has_forbidden(selector, changes)))
    }

    fn has_trigger(&self, changes: &[FileChange<'_>]) -> bool {
        changes.iter().any(|file| self.trigger.matches(*file))
    }

    fn message(&self, changes: &[FileChange<'_>]) -> String {
        let mut message = format!("{}: {}", self.id, self.message);
        for selector in self.require {
            if Self::missing_required(selector, changes) {
                message.push_str(&format!(" Missing companion: {}.", selector.describe()));
            }
        }
        for selector in self.forbid {
            if Self::has_forbidden(selector, changes) {
                message.push_str(&format!(
                    " Found conflicting change: {}.",
                    selector.describe()
                ));
            }
        }
        message
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verdict(files: &[(&str, &str)]) -> Option<u32> {
        let rules: &[Rule] = include!(concat!(env!("OUT_DIR"), "/default_rules.rs"));
        let changes: Vec<_> = files
            .iter()
            .map(|(kind, path)| FileChange {
                path,
                deleted: *kind == "delete",
            })
            .collect();
        rules
            .iter()
            .find(|rule| rule.violates(&changes))
            .map(|rule| rule.code)
    }

    #[test]
    fn contract_requires_both_companions() {
        let contract = ("modify", "api/contracts/billing.json");
        let test = ("create", "tests/contract/billing_test.py");
        let docs = ("modify", "docs/api/billing.md");
        assert_eq!(verdict(&[contract, test]), Some(7102));
        assert_eq!(verdict(&[contract, docs]), Some(7102));
        assert_eq!(verdict(&[contract, test, ("delete", docs.1)]), Some(7102));
        assert_eq!(verdict(&[contract, test, docs]), None);
    }

    #[test]
    fn isolates_workflow_edits_from_product_changes() {
        let workflow = ("modify", ".github/workflows/ci.yml");
        assert_eq!(verdict(&[workflow]), None);
        assert_eq!(verdict(&[workflow, ("delete", "src/main.rs")]), Some(7101));
        assert_eq!(verdict(&[workflow, ("modify", "docs/ci.md")]), None);
    }

    #[test]
    fn requires_a_migration_runbook_and_api_retirement_notes() {
        let migration = ("create", "db/migrations/001.sql");
        let runbook = ("modify", "docs/runbooks/migrations/001.md");
        assert_eq!(verdict(&[migration]), Some(7103));
        assert_eq!(verdict(&[migration, runbook]), None);
        let retired = ("delete", "api/contracts/old-account.json");
        let test = ("modify", "tests/contract/account_test.py");
        let docs = ("modify", "docs/api/account.md");
        assert_eq!(verdict(&[retired, test, docs]), Some(7104));
        assert_eq!(
            verdict(&[retired, test, docs, ("delete", "CHANGELOG.md")]),
            Some(7104)
        );
        assert_eq!(
            verdict(&[retired, test, docs, ("create", "changes/account.md")]),
            None
        );
    }

    #[test]
    fn exact_files_directory_boundaries_and_suffixes_are_distinct() {
        let path = Selector {
            paths: &["design/tokens/", "theme.toml"],
            suffix: None,
            deleted: Some(false),
        };
        assert!(path.matches(FileChange {
            path: "design/tokens/colors.json",
            deleted: false
        }));
        assert!(path.matches(FileChange {
            path: "theme.toml",
            deleted: false
        }));
        assert!(!path.matches(FileChange {
            path: "design/tokens-old/colors.json",
            deleted: false
        }));
        assert!(!path.matches(FileChange {
            path: "packages/theme.toml",
            deleted: false
        }));
        assert!(!path.matches(FileChange {
            path: "theme.toml",
            deleted: true
        }));
        let notes = Selector {
            paths: &["docs/"],
            suffix: Some(".md"),
            deleted: None,
        };
        assert!(notes.matches(FileChange {
            path: "docs/setup.md",
            deleted: false
        }));
        assert!(!notes.matches(FileChange {
            path: "docs/setup.txt",
            deleted: false
        }));
    }
}
