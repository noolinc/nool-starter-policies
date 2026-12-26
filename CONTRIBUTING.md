# Contributing to Nool starter policies

Open a GitHub issue for a policy idea, a missed case, or a noisy rule. Include the adapter or team workflow, an example that should match, an example that should pass, and the action a contributor can take to resolve a finding. Use synthetic examples with no credentials or private data.

## Choose where to make the change

| Change | Location |
| --- | --- |
| Language-specific path or text warning | [starter-policies/](starter-policies/) |
| Standalone YAML rule based on a change's lifecycle | [governance/yaml/](governance/yaml/) |
| Trusted evidence, review, or graph configuration | [governance/config/](governance/config/) |
| Change-level check or role-specific WASM configuration | [wasm/governance/](wasm/governance/) and its [TOML profiles](wasm/governance/profiles/) |

Keep existing policy IDs and reason codes stable. For a new policy, use a unique ID and describe the remediation in its message. Start broad source-pattern rules in warning mode. For an enforced change-level rule, document the path scope and show what satisfies it. Update the quick start or catalog when the way users install or configure a policy changes.

## Verify the change

- **YAML.** In a disposable Nool repository, copy the changed file into `policies/` and run `nool policy list`. Use `nool policy test --fixtures <directory>` for a match, a clean case, and an out-of-scope path. See the [README fixture example](README.md#quick-start). For a deletion or other change lifecycle check, test a real knot with `nool policy test --range <knot>`.
- **TOML and WASM.** Install the Rust `wasm32-unknown-unknown` target and Nool policy SDK, then run the relevant build below. Test the resulting artifact in a disposable repository with one proposal it should deny and one it should allow. For a profile change, include a case that proves the configured path is used.
- **Documentation.** Follow any changed copy-paste command in a disposable repository and confirm the linked files exist.

```sh
# Build the language component without overwriting the checked-in artifact.
bash wasm/build.sh /tmp/nool_starter.wasm

# Run the governance unit tests and build a selected profile.
NOOL_POLICY_RUN_TESTS=1 bash wasm/build.sh --governance \
  --config wasm/governance/profiles/backend.toml /tmp/nool_change_governance.wasm
```

Open a pull request describing the expected behavior and verification. Include the affected policy IDs. When changing a prebuilt component's default behavior, rebuild it with the default profile and include the updated artifact.

Project contributions are licensed under [Apache License 2.0](LICENSE).
