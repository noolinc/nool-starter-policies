#![allow(unsafe_op_in_unsafe_fn)]

use nool_aram_policy_sdk::{Policy, PolicyContext, PolicyResult, policy};
use nool_policy_abi::models::KnotPayload;

struct ChangeGovernance;

policy!(ChangeGovernance);

impl Policy for ChangeGovernance {
    fn name() -> &'static str {
        "nool_change_governance"
    }

    fn evaluate(ctx: &PolicyContext) -> PolicyResult {
        let mut change = Change::default();
        change.collect(&ctx.knot.transform.payload);
        if !change.has_files {
            return PolicyResult::allow();
        }

        check(&change).map_or_else(PolicyResult::allow, |(code, message)| {
            PolicyResult::deny(code, message)
        })
    }
}

#[derive(Default)]
struct Change {
    has_files: bool,
    ci: bool,
    product: bool,
    contract: bool,
    contract_test: bool,
    api_docs: bool,
    migration: bool,
    migration_runbook: bool,
    changelog: bool,
    retires_api: bool,
    ui_tokens: bool,
    visual_test: bool,
    middleware: bool,
    middleware_test: bool,
}

impl Change {
    fn collect(&mut self, payload: &KnotPayload<'_>) {
        match payload {
            KnotPayload::Mutation {
                kind,
                semantic_path,
                ..
            } => self.record(kind, semantic_path),
            KnotPayload::Synthesis(proposals) => {
                for proposal in proposals {
                    self.collect(&proposal.payload);
                }
            }
            _ => {}
        }
    }

    fn record(&mut self, kind: &str, path: &str) {
        self.has_files = true;
        self.ci |= path.starts_with(".github/workflows/");
        self.product |= path.starts_with("src/") || path.starts_with("services/");
        self.contract |= path.starts_with("api/contracts/");
        self.retires_api |= kind == "delete" && path.starts_with("api/contracts/");
        self.ui_tokens |= path.starts_with("ui/tokens/");
        self.middleware |= path.starts_with("middleware/policies/");
        self.migration |= path.starts_with("db/migrations/") && path.ends_with(".sql");
        if kind != "delete" {
            self.visual_test |= path.starts_with("tests/visual/");
            self.middleware_test |= path.starts_with("tests/integration/middleware/");
            self.contract_test |= path.starts_with("tests/contract/");
            self.api_docs |= path.starts_with("docs/api/") && path.ends_with(".md");
            self.migration_runbook |=
                path.starts_with("docs/runbooks/migrations/") && path.ends_with(".md");
            self.changelog |=
                path == "CHANGELOG.md" || (path.starts_with("changes/") && path.ends_with(".md"));
        }
    }
}

fn check(change: &Change) -> Option<(u32, &'static str)> {
    if change.ci && change.product {
        return Some((
            7101,
            "CHANGE-CI-002: Propose workflow changes separately from src/ and services/ changes so reviewers can assess changes to the checks independently.",
        ));
    }
    if change.contract && !(change.contract_test && change.api_docs) {
        return Some((
            7102,
            "CHANGE-API-001: Include a contract test under tests/contract/ and an API documentation update under docs/api/ in the same knot as the contract change.",
        ));
    }
    if change.migration && !change.migration_runbook {
        return Some((
            7103,
            "CHANGE-DB-002: Include a migration runbook under docs/runbooks/migrations/ in the same knot. Record rollout order, verification, and rollback or forward recovery.",
        ));
    }
    if change.retires_api && !change.changelog {
        return Some((
            7104,
            "CHANGE-RELEASE-001: Include a CHANGELOG.md update or a Markdown fragment under changes/ when removing a public API contract. Describe the affected consumers and upgrade steps.",
        ));
    }
    if change.ui_tokens && !change.visual_test {
        return Some((
            7105,
            "CHANGE-UI-001: Include a visual test or baseline manifest update under tests/visual/ with changes to shared UI tokens.",
        ));
    }
    if change.middleware && !change.middleware_test {
        return Some((
            7106,
            "CHANGE-MIDDLEWARE-001: Include an integration test under tests/integration/middleware/ with middleware policy changes. Exercise the affected failure or rejection path.",
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verdict(files: &[(&str, &str)]) -> Option<u32> {
        let mut change = Change::default();
        for (kind, path) in files {
            change.record(kind, path);
        }
        check(&change).map(|(code, _)| code)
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
}
