# What would have prevented the last bad release?

Pick one incident your team remembers. Try the matching policy on a recent change and a routine change that should pass. Track genuine catches, false alarms and time spent resolving them before expanding coverage.

## Ask for evidence on the exact change

[Download the TOML recipe](config/change-evidence.toml). Merge only the relevant rows into your project's `[attestation.obligations]`. Start with warnings in a pilot repository. Preserve any stricter enforcement and existing trusted keys. Adapt the paths and assertion names to your CI jobs.

| Change | Evidence the checker should produce |
| --- | --- |
| Design tokens | Compare rendered components in supported themes and run keyboard and contrast checks. |
| Public contracts | Run the proposed provider against supported client versions. |
| Event schemas | Replay a representative sample of earlier events through the new reader. |
| Middleware | Inject timeouts and verify retry limits, idempotency and rejection behavior. |
| Schema cleanup | Verify deployed readers have moved off the retired fields and obtain reviewer approval. |
| Production infrastructure | Generate and review the plan for the target environment. |
| Production flags | Confirm a rollback target exists and the previous configuration can be restored. |
| Prompts | Compare the candidate against the approved baseline on a held-out evaluation set. |
| Security exceptions | Obtain independent approval after reviewing scope, owner and expiry. |
| Analytics | Check new event fields against the approved data collection schema. |
| Mobile storage | Upgrade a database created by the previous supported app release. |
| Billing ledger | Replay sample postings and reconcile totals, including reversals and duplicate delivery. |

These names are contracts between your CI and Nool. Your team supplies the checks. Configure trusted checker and reviewer keys using the [evidence guide](README.md#require-evidence-and-review). A passing result belongs to the tested knot. Inspect its obligations with `nool attest obligations <knot>`. Have CI record the actual result even when a check fails. For example, after a consumer suite has set `verdict` to `pass`, `fail` or `error`, run this in the checkout of the tested knot with the CI signing identity configured.

```sh
nool attest record --from-head --checker consumer-ci \
  --assertion consumer-compatibility --verdict "$verdict" --scope full
```

Arrange for the signed evidence to reach the pushing repository before switching to blocking. An absent assertion can mean the checker never ran. A changed test file alone provides no result.

## Keep risky changes independently reviewable

Each optional WASM profile rejects four combinations in a single proposal. Either side can land separately. Review the paths in the TOML first.

| Profile | Separate these changes |
| --- | --- |
| [Rollout TOML](../wasm/governance/profiles/rollout.toml) | Schema cleanup from expansion or service changes. Event schema deletion from producer or consumer edits. Production flag changes from implementation. Staging infrastructure from production infrastructure. |
| [Review integrity TOML](../wasm/governance/profiles/review-integrity.toml) | Ownership rules from governed code. Performance budgets from measured code. Evaluation sets or scoring from AI changes. Scanner exceptions from product or infrastructure changes. |

These checks enforce separation within one knot. Deployment order, independence of reviewers and successful rollout remain separate evidence requirements. Use these profiles where your deployment process supports separate changes.

Choose `rollout` or `review-integrity` in a disposable Nool repository with an authorized editor.

```sh
profile=rollout
base=https://raw.githubusercontent.com/noolinc/nool-starter-policies/main
dir=$(mktemp -d)
curl -fsSLo "$dir/nool_change_governance.wasm" \
  "$base/wasm/governance/$profile/nool_change_governance.wasm" &&
nool admin plugin install "$dir/nool_change_governance.wasm" --policy --version 0.1.0
```

These builds share the default governance component's name. Choose one build or [combine selected TOML blocks and rebuild](README.md#configure-the-wasm-bundle-with-toml). Try a workflow you already use. With the rollout profile, proposing `flags/production/search.yaml` alongside `apps/search/main.go` should return `ROLLOUT-FLAG-001`. Proposing the flag alone clears that rule.
