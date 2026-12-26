#![allow(unsafe_op_in_unsafe_fn)]

use std::sync::{LazyLock, OnceLock};

use nool_aram_policy_sdk::{Policy, PolicyContext, PolicyResult, policy};
use nool_policy_abi::models::KnotPayload;
use regex_lite::Regex;

struct Rule {
    id: &'static str,
    title: &'static str,
    action: &'static str,
    path: &'static str,
    exclude: Option<&'static str>,
    content: Option<&'static str>,
    blocking: bool,
}

const RULES: &[Rule] = include!(concat!(env!("OUT_DIR"), "/rules.rs"));

struct CompiledRule {
    rule: &'static Rule,
    path: Regex,
    exclude: Option<Regex>,
    content: OnceLock<Option<Regex>>,
}

static RULES_BY_PATH: LazyLock<Vec<CompiledRule>> = LazyLock::new(|| {
    RULES
        .iter()
        .map(|rule| CompiledRule {
            rule,
            path: compile(rule.path),
            exclude: rule.exclude.map(compile),
            content: OnceLock::new(),
        })
        .collect()
});

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).expect("patterns validated at build time")
}

struct Starter;

policy!(Starter);

impl Policy for Starter {
    fn name() -> &'static str {
        "nool_starter"
    }

    fn evaluate(ctx: &PolicyContext) -> PolicyResult {
        evaluate_payload(&ctx.knot.transform.payload)
    }
}

fn evaluate_payload(payload: &KnotPayload<'_>) -> PolicyResult {
    match payload {
        KnotPayload::Mutation {
            kind,
            semantic_path,
            diff,
        } if kind != "delete" => evaluate_file(semantic_path, diff),
        KnotPayload::Synthesis(proposals) => {
            for proposal in proposals {
                let verdict = evaluate_payload(&proposal.payload);
                if !verdict.is_allowed() {
                    return verdict;
                }
            }
            PolicyResult::allow()
        }
        _ => PolicyResult::allow(),
    }
}

fn evaluate_file(path: &str, content: &[u8]) -> PolicyResult {
    let source = std::str::from_utf8(content).ok();
    for compiled in RULES_BY_PATH.iter() {
        if !compiled.path.is_match(path)
            || compiled
                .exclude
                .as_ref()
                .is_some_and(|exclude| exclude.is_match(path))
        {
            continue;
        }
        let rule = compiled.rule;
        let matches = match compiled.content.get_or_init(|| rule.content.map(compile)) {
            Some(pattern) => source.is_some_and(|text| pattern.is_match(text)),
            None => true,
        };
        if !matches {
            continue;
        }
        let message = format!("{} · {path} · {}. {}", rule.id, rule.title, rule.action);
        if rule.blocking {
            return PolicyResult::deny(403, message);
        }
        PolicyContext::emit_warning(&message, None);
    }
    PolicyResult::allow()
}
