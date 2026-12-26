# Nool starter policies

**Search got slower. The benchmark still passed. What changed?**

Someone switched search from cached to live results and raised the latency budget from 100 ms to 250 ms in the same proposal. A 200 ms result now passes. Would you have spotted the budget change during review?

Nool can flag that combination before it lands. Here's what the [review integrity policy](wasm/governance/profiles/review-integrity.toml) reports in the demo below.

```text
REVIEW-PERF-001: Review performance budget changes independently from the implementation measured against them.
Found conflicting change: src/ or services/ or apps/.
```

[Try the demo](#try-the-demo) · [Choose an outcome](#choose-an-outcome) · [Policies by team](#policies-by-team) · [Install YAML](#quick-start) · [Download by language](#download-by-language)

## Try the demo

Use a fresh terminal with Nool and curl installed. This creates a temporary repository with two small configuration files. The policy checks which paths change together. You can try it without a benchmark runner or a Rust toolchain.

**1. Install the prebuilt review integrity policy in the demo repository.**

```sh
demo=$(mktemp -d) && cd "$demo" || exit 1
mkdir -p src benchmarks/budgets
echo 'limit_ms = 100' > benchmarks/budgets/search.toml
echo 'strategy = "cached"' > src/search.toml
nool init
nool admin contract grant --role editor --why "Try review policies in this demo"
base=https://raw.githubusercontent.com/noolinc/nool-starter-policies/main
curl -fsSLo "$demo/nool_change_governance.wasm" \
  "$base/wasm/governance/review-integrity/nool_change_governance.wasm" &&
nool admin plugin install "$demo/nool_change_governance.wasm" --policy
```

**2. Try to change search and its budget together.** Expect Nool to reject the proposal with `REVIEW-PERF-001`.

```sh
echo 'strategy = "live"' > src/search.toml
echo 'limit_ms = 250' > benchmarks/budgets/search.toml
nool propose --path src/search.toml --path benchmarks/budgets/search.toml \
  --intent "Use live search and raise the latency budget" \
  --why "Return fresher results" --solidify
```

**3. Propose just the search change.** You should see `Landed knot`. The budget edit stays in the working tree for separate review.

```sh
nool propose --path src/search.toml --intent "Use live search" \
  --why "Return fresher results" --solidify
```

The rule also flags tighter budgets and unrelated source edits in those directories. [Customize the paths](governance/README.md#configure-the-wasm-bundle-with-toml) to match the code each budget measures.

## Choose an outcome

| What could slip through review? | What the policy does | Get the policy |
| --- | --- | --- |
| An agent edits a prompt and its evaluation criteria together. | Splits prompt, agent or model edits from changes to scoring or held-out data. | [Review integrity](wasm/governance/profiles/review-integrity.toml) |
| A scanner exception lands alongside the code it exempts. | Requires a separate proposal for the exception. | [Review integrity](wasm/governance/profiles/review-integrity.toml) |
| A production feature flag ships with the implementation. | Keeps activation independently reversible. | [Rollout](wasm/governance/profiles/rollout.toml) |
| A team retires an event schema while changing its consumers. | Separates schema deletion from producer and consumer edits. | [Rollout](wasm/governance/profiles/rollout.toml) |
| A migration has a green CI run from an earlier revision. | Checks for signed dry-run evidence on the knot being published. | [Publication evidence](governance/config/publish-evidence.toml) |

[Install a prebuilt profile](governance/adoption.md#keep-risky-changes-independently-reviewable) or [combine checks in TOML](governance/README.md#configure-the-wasm-bundle-with-toml). The WASM profiles enforce which files can land together. For deployment order, test results or reviewer approval, [configure trusted evidence](governance/adoption.md#ask-for-evidence-on-the-exact-change) from your CI and reviewers. Evidence recipes start in warning mode.

## Policies by team

| Team | First outcome | Policy or configuration |
| --- | --- | --- |
| UI and design systems | Pair shared design token changes with a visual test or baseline update. | [Change governance WASM](wasm/governance/nool_change_governance.wasm) · `CHANGE-UI-001` |
| Backend and data | Include a runbook with a database migration and require signed dry-run evidence before publishing. | [Change governance WASM](wasm/governance/nool_change_governance.wasm) · `CHANGE-DB-002` for the runbook. [Publication evidence TOML](governance/config/publish-evidence.toml) for the signed dry run. |
| Middleware and platform | Pair retry, auth, or rate-limit policy changes with integration tests for the affected behavior. | [Change governance WASM](wasm/governance/nool_change_governance.wasm) · `CHANGE-MIDDLEWARE-001` |
| Full stack and API | Land contract changes with tests and docs. Include release notes when removing a contract. | [Change governance WASM](wasm/governance/nool_change_governance.wasm) · `CHANGE-API-001` and `CHANGE-RELEASE-001` |
| Any team | Flag test deletions, review workflow edits separately from product changes, and require approval for sensitive paths. | [Preserve tests YAML](governance/yaml/preserve-tests.yaml), [Change governance WASM](wasm/governance/nool_change_governance.wasm) · `CHANGE-CI-002`, and [Publication evidence TOML](governance/config/publish-evidence.toml), respectively. |

[Install the shared WASM bundle once](governance/README.md#install-the-change-governance-wasm) to enable all six change checks. The [governance setup guide](governance/README.md#require-evidence-and-review) shows how to merge the TOML recipe into `nool.toml` and configure trusted reviewers and checkers.

## Quick start

Run these commands from your project root. The example uses Python. Pick any adapter ID from the [download table](#download-by-language).

### 1. Prepare the repository

If you already use Nool, skip this step and use your repository's authorized editor. For a new repository you administer, run:

```sh
nool init
nool admin contract grant --role editor --why "Install starter policies"
```

### 2. Download one rule

```sh
adapter=python
mkdir -p policies
curl -fsSLo "policies/$adapter.yaml" \
  "https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/$adapter.yaml"
```

You can also download the YAML from the table and copy it into `policies/`. If your repo sets `[aram].policies_path`, use that directory instead.

### 3. Preview and enable it

```sh
nool policy list
nool policy test
nool admin plugin pin
```

`nool policy test` checks working-tree changes. The language rules start as warnings. Pinning lands the chosen set so teammates use the same rules.

Community loads up to three YAML rules and WASM modules combined. Team loads up to eleven. If you ran `nool init --governed`, check the three rules it already installed before adding more.

<details>
<summary>See your first warning with a Python fixture</summary>

After downloading the Python rule, run:

```sh
fixtures=$(mktemp -d)
cat > "$fixtures/python.toml" <<'EOF'
path = "src/runner.py"
content = 'subprocess.run(command, shell=True, check=True)'
stage = "pre-propose"
[expect]
STARTER-PYTHON-001 = "warn"
EOF
nool policy test --fixtures "$fixtures"
```

Expect a warning for running the command through the shell. To verify the fix, change the fixture content to `subprocess.run(["tool", arg], check=True)` and the expected verdict to `allow`.

</details>

## Download by language

The catalog covers all named adapters reported by Nool 8.1.1 and the generic fallback. Run `nool languages` to see the adapters on your machine. The optional **generic** guard applies across languages and blocks common runtime `.env` paths while allowing templates such as `.env.example`.

| Adapter ID | What it checks | Download |
| --- | --- | --- |
| [c](starter-policies/c.yaml) | Review calls to gets | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/c.yaml) |
| [clojure](starter-policies/clojure.yaml) | Review read-string on text inputs | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/clojure.yaml) |
| [cpp](starter-policies/cpp.yaml) | Review owning raw allocations | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/cpp.yaml) |
| [csharp](starter-policies/csharp.yaml) | Review synchronous Task waits | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/csharp.yaml) |
| [css](starter-policies/css.yaml) | Preserve visible keyboard focus | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/css.yaml) |
| [dart](starter-policies/dart.yaml) | Review public API use of dynamic containers | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/dart.yaml) |
| [elixir](starter-policies/elixir.yaml) | Review runtime atom creation | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/elixir.yaml) |
| [erlang](starter-policies/erlang.yaml) | Review runtime atom creation | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/erlang.yaml) |
| [generic](starter-policies/generic.yaml) | Keep local environment files out of source control | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/generic.yaml) |
| [go](starter-policies/go.yaml) | Review disabled TLS certificate verification | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/go.yaml) |
| [html](starter-policies/html.yaml) | Review inline event handlers | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/html.yaml) |
| [java](starter-policies/java.yaml) | Review native object deserialization | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/java.yaml) |
| [javascript](starter-policies/javascript.yaml) | Review eval calls | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/javascript.yaml) |
| [json](starter-policies/json.yaml) | Review wildcard CORS configuration | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/json.yaml) |
| [kotlin](starter-policies/kotlin.yaml) | Review non-null assertions | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/kotlin.yaml) |
| [lua](starter-policies/lua.yaml) | Review dynamic code loading | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/lua.yaml) |
| [markdown](starter-policies/markdown.yaml) | Review unfinished links | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/markdown.yaml) |
| [objective-c](starter-policies/objective-c.yaml) | Review synchronous URL loading | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/objective-c.yaml) |
| [php](starter-policies/php.yaml) | Review unsafe deserialization calls | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/php.yaml) |
| [powershell](starter-policies/powershell.yaml) | Review string evaluation | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/powershell.yaml) |
| [python](starter-policies/python.yaml) | Review subprocess shell execution | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/python.yaml) |
| [r](starter-policies/r.yaml) | Review parsed expressions passed to eval | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/r.yaml) |
| [ruby](starter-policies/ruby.yaml) | Review native object deserialization | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/ruby.yaml) |
| [rust](starter-policies/rust.yaml) | Review unwrap calls outside conventional test paths | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/rust.yaml) |
| [scala](starter-policies/scala.yaml) | Review unbounded blocking waits | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/scala.yaml) |
| [shell](starter-policies/shell.yaml) | Review eval in scripts | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/shell.yaml) |
| [svelte](starter-policies/svelte.yaml) | Review raw HTML rendering | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/svelte.yaml) |
| [swift](starter-policies/swift.yaml) | Review forced try outside conventional test paths | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/swift.yaml) |
| [toml](starter-policies/toml.yaml) | Review explicitly disabled certificate verification | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/toml.yaml) |
| [typescript](starter-policies/typescript.yaml) | Review unconditional type-check suppression | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/typescript.yaml) |
| [xml](starter-policies/xml.yaml) | Review external DTD references | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/xml.yaml) |
| [yaml](starter-policies/yaml.yaml) | Review write-all GitHub Actions permissions | [YAML](https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/starter-policies/yaml.yaml) |

## WASM bundles

- [Change governance WASM](wasm/governance/nool_change_governance.wasm) applies six change-level checks in one policy slot. [Install the prebuilt bundle](governance/README.md#install-the-change-governance-wasm) or [build one from a team TOML profile](governance/README.md#configure-the-wasm-bundle-with-toml).
- [Language starter WASM](wasm/nool_starter.wasm) bundles all 32 catalog rules into one slot. Use it in place of overlapping YAML rules.

<details>
<summary>Install or rebuild the language starter WASM</summary>

From a Nool repository with an authorized editor:

```sh
wasm_dir=$(mktemp -d)
curl -fsSLo "$wasm_dir/nool_starter.wasm" \
  https://raw.githubusercontent.com/noolinc/nool-starter-policies/main/wasm/nool_starter.wasm
nool admin plugin install "$wasm_dir/nool_starter.wasm" --policy --version 0.1.0 --no-land
nool policy test
nool admin plugin pin
```

The stock component blocks common runtime `.env` paths and emits the other findings through Nool's advisory API. In the Nool 8.1.1 CLI tested here, the sampled WASM advisory was absent from fixture and landing output. Use YAML for visible warnings, or build the component to enforce selected rule IDs.

From a checkout of this pack:

```sh
rustup target add wasm32-unknown-unknown
NOOL_STARTER_ENFORCE=STARTER-YAML-001,STARTER-GO-001 \
  bash wasm/build.sh /tmp/nool_starter.wasm
```

The build uses the SDK installed by Nool's policy scaffolder. If needed, run `nool admin plugin init --plugin-type policy sdk-bootstrap` in a scratch directory or set `NOOL_SDK_DIR` to the directory containing both SDK crates. Install the rebuilt file with the same plugin command.

</details>

## Registry and CI

<details>
<summary>Pin a selected language rule to an upstream revision</summary>

```sh
nool policy registry add starter \
  --url https://github.com/noolinc/nool-starter-policies.git \
  --path starter-policies --rules python.yaml
nool policy registry check
```

Run the landing command printed by `registry add` to record the rules and lock. Pass comma-separated filenames for multiple adapters. Use the registry or the direct download for any given rule.

</details>

In CI, fetch the base branch and run `nool check --base origin/main` to judge changes against the rules already landed there. The language rules look for paths and text patterns and can flag existing text in a touched file. Review their warnings alongside your compiler, tests, and scanners before switching a rule to blocking.

Verified with Nool 8.1.1. The YAML catalog and both language WASM build modes passed 100 fixtures each. All six change governance checks refused incomplete proposals and accepted the corresponding complete proposals.

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md) to propose a policy or test a change. The project's own code, policies, and documentation are licensed under [Apache License 2.0](LICENSE). The Nool SDK and third-party dependencies retain their respective license terms.
