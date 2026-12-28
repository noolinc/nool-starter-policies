# Change governance policies

These policies use the proposed change set, its history, the entity graph, or signed evidence. They apply across language adapters. Match the examples to your repository's paths before enabling enforcement.

[Explore release and review policies](adoption.md) for signed CI evidence, independent changes to evaluation criteria, and safer rollouts.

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
| Notice migrations that lose data | [Review destructive migrations](yaml/review-destructive-migrations.yaml) | A `.sql` file under `migrations/` or `migrate/` drops a table, schema, database or column, truncates a table, or deletes rows without `WHERE`. |
| Keep money exact | [Review money arithmetic](yaml/review-money-arithmetic.yaml) | Billing, payment, checkout, pricing, invoice or money code uses floating point. |
| Keep banned packages and layers out | [Review dependencies](yaml/review-dependencies.yaml) | A manifest names a banned package, or code under `domain/` imports `infra`. Edit the package list and layer names first. |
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

The migration, money and dependency rules match text in the whole new content of each changed file. They catch the usual ways of writing a finding, and report one already in a file whenever that file is edited. The `not_covers` line in each lists known gaps. In the Nool 8.1.1 CLI tested here, `nool propose` records a YAML warning without printing it. Use `nool policy test` or `nool check` to see warnings.

To run a rule's [fixtures](fixtures/), copy the rule into `policies/` in a disposable Nool repository and point at a checkout of this pack:

```sh
nool policy test --fixtures /path/to/nool-starter-policies/governance/fixtures/review-money-arithmetic
```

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

A companion file must be added or updated in the same knot. The bundle checks that the companion file exists in the change. Use review or evidence obligations to assess its quality.

### Configure the WASM bundle with TOML

Copy the profile closest to the check you want to pilot. Each profile is self-contained.

| Profile | Enabled checks |
| --- | --- |
| [UI](../wasm/governance/profiles/ui.toml) | Shared tokens need a visual test or baseline update. |
| [Backend](../wasm/governance/profiles/backend.toml) | SQL migrations need a runbook. |
| [Middleware](../wasm/governance/profiles/middleware.toml) | Middleware policy changes need an integration test. |
| [Full stack](../wasm/governance/profiles/full-stack.toml) | API contract changes need tests and docs. Removals also need release notes. |
| [Common](../wasm/governance/profiles/common.toml) | Workflow and product source changes land separately. |
| [Default](../wasm/governance/profiles/default.toml) | All six checks, as shipped in the prebuilt component. |

From a checkout of this pack, copy a profile and edit its paths to fit your project:

```sh
cp wasm/governance/profiles/backend.toml ./my-governance.toml
rustup target add wasm32-unknown-unknown
wasm_dir=$(mktemp -d)
bash wasm/build.sh --governance --config ./my-governance.toml \
  "$wasm_dir/nool_change_governance.wasm"
```

From your project repository, install the resulting component with an authorized editor:

```sh
nool admin plugin install "$wasm_dir/nool_change_governance.wasm" \
  --policy --version 0.1.0 --no-land
nool policy test
nool admin plugin pin
```

The build embeds the TOML in the component. To change it, rebuild and install the new artifact under the same filename. Keep the profile under version control so reviewers can see the configuration behind the component. The build needs the Nool SDK, as described in the [root README](../README.md#wasm-bundles).

Each `[[rules]]` block enables one check. Remove a block to omit that check or copy blocks from other profiles to combine them. Each needs a unique `id` and numeric `code`. The build rejects unknown keys and invalid paths.

- `trigger` scopes when the check runs. `require` lists companion groups that must each have an added or updated file in the same knot. `forbid` lists groups that must stay out of that knot.
- Within one group, any listed path can satisfy the selector. Use a project-relative filename for an exact match or a directory with a trailing slash for all its descendants. Add `suffix = ".md"` to narrow either match.
- Set `change = "delete"` or `change = "add-or-update"` on a trigger or forbidden selector to restrict it to that kind of change. The default is `"any"`. Required companions must always be added or updated.
- `message` tells the contributor what to do. The denial also lists the configured paths for missing or conflicting files.

Start in a disposable checkout and try a proposal that should fail and one with the required companion files. For example, the backend profile should reject a migration on its own and accept it with a runbook. Signed dry-run evidence is a separate publication obligation described below.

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
