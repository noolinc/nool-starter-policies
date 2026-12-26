# Change governance policies

These policies use the proposed change set, its history, the entity graph, or signed evidence. They apply across language adapters. Match the examples to your repository's paths before enabling enforcement.

## Start with your team's changes

| Team | First checks to adopt | Example |
| --- | --- | --- |
| UI and design systems | Visual evidence for shared token changes and a language rule for CSS, Svelte, or Swift | A spacing or contrast token update includes a visual test or a baseline manifest in the same knot. |
| Backend and data | Migration retention, migration runbooks, and signed dry-run evidence | A database migration includes deployment order and recovery steps. CI attaches the rehearsal result to that exact knot. |
| Middleware and platform | Middleware integration tests, isolated workflow changes, and independent approval for sensitive paths | A retry, auth, or rate-limit policy change includes a test exercising the affected rejection or failure path. |
| Full stack and API | Contract tests, API docs, and consumer-facing changelog entries | A server contract change lands with evidence for its client-facing behavior. Removing the contract also requires release notes. |
| Any team | Test deletion, change rationale, and task rails | A refactor leaves a record of why it changed and stays within the paths its task allows. |

## Choose a first outcome

| Outcome | Install | What Nool checks |
| --- | --- | --- |
| Keep regression coverage visible | [Preserve tests](yaml/preserve-tests.yaml) | A change deletes a file under a test directory or with a conventional test filename. |
| Keep applied migrations reproducible | [Preserve migrations](yaml/preserve-migrations.yaml) | A change deletes a landed file under `db/migrations/`. Use the WASM runbook rule to review migration edits and additions. |
| Make changes to the checks visible | [CI review warning](yaml/review-ci.yaml) | A knot touches a GitHub Actions workflow. Use this as a review cue or install the WASM bundle to enforce separate knots. |
| Review shared design token changes | [Change governance WASM](../wasm/governance/nool_change_governance.wasm) | A change under `ui/tokens/` includes a visual test or baseline manifest update in the same knot. |
| Exercise middleware behavior | [Change governance WASM](../wasm/governance/nool_change_governance.wasm) | A change under `middleware/policies/` includes an integration test for the affected behavior in the same knot. |
| Keep public interfaces usable | [Change governance WASM](../wasm/governance/nool_change_governance.wasm) | A change to `api/contracts/` also includes a contract test and API documentation in the same knot. |
| Keep rollout and recovery together | [Change governance WASM](../wasm/governance/nool_change_governance.wasm) | A SQL migration change includes a migration runbook in the same knot. |
| Give consumers upgrade instructions | [Change governance WASM](../wasm/governance/nool_change_governance.wasm) | A knot that removes an API contract includes a changelog entry or change fragment. |
| Review changes to CI independently | [Change governance WASM](../wasm/governance/nool_change_governance.wasm) | A workflow change and a product source change under `src/` or `services/` land in separate knots. |
| Require reviewer and CI proof for sensitive work | [Publication evidence](config/publish-evidence.toml) | The exact knot carries the configured trusted assertions before `nool push`. |
| Route risk to the accountable reviewer | [Architect and security checkpoints](config/architecture-review.toml) | Architectural coupling increases trigger architect review, and sensitive paths trigger security review before push. |
| Track docs and tests for public APIs | [Graph relations](config/api-relations.toml) | Public and exported entities have evidence through the links in Nool's graph. |

## Install YAML guardrails

Initialize with `nool init` if needed. From the repository root, download a rule, inspect it, and pin the policy set with an authorized editor. This example starts with the test deletion rule.

```sh
base=https://raw.githubusercontent.com/noolinc/nool-starter-policies/main
mkdir -p policies
curl -fsSLo policies/preserve-tests.yaml "$base/governance/yaml/preserve-tests.yaml"
nool policy list
nool admin plugin pin
```

Use the configured `[aram].policies_path` if it differs from `policies/`. The examples start in warning mode. Inspect changes with `nool policy test --range <knot>` or run `nool check --base origin/main` in CI. A file-content fixture cannot express an actual deletion of a landed file.

## Install the change governance WASM

The bundle uses one policy slot and activates all six checks. Review the paths below first, then download and install the component in the repository.

```sh
base=https://raw.githubusercontent.com/noolinc/nool-starter-policies/main
wasm_dir=$(mktemp -d)
curl -fsSLo "$wasm_dir/nool_change_governance.wasm" \
  "$base/wasm/governance/nool_change_governance.wasm"
nool admin plugin install "$wasm_dir/nool_change_governance.wasm" --policy --version 0.1.0
```

| Scope | Rule |
| --- | --- |
| `.github/workflows/`, `src/`, `services/` | Propose workflow and product changes separately. |
| `api/contracts/` | Include changes under `tests/contract/` and Markdown under `docs/api/`. |
| `ui/tokens/` | Add or update a visual test or baseline manifest under `tests/visual/`. |
| `middleware/policies/` | Add or update an integration test under `tests/integration/middleware/`. |
| SQL under `db/migrations/` | Include a Markdown runbook under `docs/runbooks/migrations/`. |
| Deletion under `api/contracts/` | Update `CHANGELOG.md` or include a Markdown fragment under `changes/`. |

A companion file must be added or updated in the same knot. The bundle checks that the companion file exists in the change. Use review or evidence obligations to assess its quality. To adapt the paths, edit [the Rust policy](../wasm/governance/src/lib.rs) and run `bash wasm/build.sh --governance` from the pack checkout. The build needs the Nool SDK and the `wasm32-unknown-unknown` Rust target.

## Require evidence and review

Merge a TOML example into your existing `nool.toml` tables. Edit the paths, provide real reviewer and checker keys, and land the config separately.

```sh
nool propose --path nool.toml --kind config --intent "Configure change governance" \
  --justification "Review changes to sensitive paths before publishing" --solidify
```

- **Publication evidence.** Inspect the expected checks with `nool attest obligations <knot>`. Have CI record `migration-dry-run` only after a successful rehearsal. Use `nool approve <knot> --comment "Verified the change"` from an authorized independent reviewer for `human-approval`. Start in warning mode and move `[attestation].enforce` to `block` after the evidence is flowing.
- **Architecture and security review.** Grant the applicable `steer:architect` and `steer:ciso` roles, then resolve gates with the `nool steer` command printed by Nool. Run `nool audit steering --json` to inspect the coupling baseline before choosing a threshold.
- **Public API relations.** Review the discovered graph and run `nool verify --all` before enforcing graph-derived requirements. The signal depends on the quality of the adapter's discovered entities and links.
- **Change rationale.** Set `[gating].require_why = "warn"` to prompt contributors to record a reason with `nool propose --why`. Review the recorded context later with `nool why <knot>`.
- **Agent task rails.** For a task limited to a subsystem, set `nool task create --rails <paths>` to mark paths that the bound proposal must not touch. For example, an API client refactor can keep deployment and authentication paths outside the task's scope. A trusted reviewer can record a rail amendment when the scope genuinely changes.
