# Nool starter policies

One rule for each of the 31 named adapters reported by Nool 8.1.1, plus a shared environment-file rule for the generic fallback. Start with one code-review warning and one repository guardrail. Run `nool languages --check-toolchains` in your project to see the adapters and toolchains available there.

## Install individual YAML rules

Run these commands from a disposable checkout or the root of the repository you want to onboard. Set `STARTER_PACK` to the absolute path of this directory.

```sh
nool init
# For a new repository you administer, when no editor is already authorized:
nool admin contract grant --role editor --why "Install starter policies"
mkdir -p policies
cp "$STARTER_PACK"/starter-policies/{generic,python}.yaml policies/
nool policy list
nool policy test
nool admin plugin pin
```

Replace `python` with the adapter you use. Skip initialization and the self-grant in an existing governed repository and use its authorized editor and configured `[aram].policies_path`. `nool admin plugin pin` lands the chosen set so other replicas use it. Community loads up to three YAML rules and WASM modules combined, Team up to eleven. `nool init --governed` already installs three rules, including a credential policy that covers common environment-file paths. Check the rules already loaded before adding more.

The YAML language rules start in warning mode. The shared rule blocks adding or updating common runtime `.env` filenames, permits deletion, and allows templates such as `.env.example`. It applies across languages. Keep a dedicated secret scanner for credential values and filenames outside this rule's scope.

## Install the WASM bundle

The prebuilt component covers all 32 catalog entries in one policy slot. Install it from a Nool repository with an authorized editor.

```sh
nool admin plugin install "$STARTER_PACK/wasm/nool_starter.wasm" --policy --version 0.1.0 --no-land
nool policy test
nool admin plugin pin
```

Install either the bundle or the corresponding YAML rules to avoid duplicate checks. The component returns a denial for common runtime `.env` paths and sends the other findings to Nool through its advisory API. In the Nool 8.1.1 CLI tested here, advisory-only WASM matches returned an `allow` fixture verdict and did not appear in the sampled landing output. Use YAML for visible first-week warnings. For rules you have already tuned, the WASM build can enforce specific policy IDs and return a denial with the path and remediation.

```sh
rustup target add wasm32-unknown-unknown
NOOL_STARTER_ENFORCE=STARTER-YAML-001,STARTER-GO-001 \
  bash "$STARTER_PACK/wasm/build.sh" /tmp/nool_starter.wasm
```

The build reads the YAML catalog and uses the SDK installed by Nool's policy scaffolder. If the SDK is missing, run `nool admin plugin init --plugin-type policy sdk-bootstrap` in a scratch directory or set `NOOL_SDK_DIR` to a directory containing both SDK crates. Omit the output argument to write `wasm/nool_starter.wasm`. Install the rebuilt component by passing its path to the install command above.

## Check the signal before enforcing

Create a fixture directory outside the repository and save this as `python.toml` after installing the Python YAML rule.

```toml
path = "src/runner.py"
content = 'subprocess.run(command, shell=True, check=True)'
stage = "pre-propose"
[expect]
STARTER-PYTHON-001 = "warn"
```

Run `nool policy test --fixtures <directory>`. Replace the fixture's content with `subprocess.run(["tool", arg], check=True)` and change its expected verdict to `allow` to verify the suggested fix. For a WASM rule explicitly built for enforcement, use `nool_starter = "deny"` in the matching case and `nool_starter = "allow"` in the clean case. In CI, `nool check --base origin/main` evaluates the proposed change against the rules from the fetched base branch.

Review warnings on ordinary changes before converting a rule to blocking. These checks match paths and text. They can flag existing text in a file you touched, comments, examples, and legitimate exceptions, and can miss formatting variations or indirect calls. Keep the project's compiler, linter, tests and security scanners in the existing validation flow.

## Verification

Tested with Nool 8.1.1 in disposable repositories. Both installation paths landed successfully. The YAML catalog passed 100 fixtures across 32 rules. The default WASM build and a test build with all IDs enforced each passed the same 100 scenarios. The enforcement build reported the expected rule ID in all 32 matching cases.

## Policy catalog

| Adapter | Rule | Suggested fix |
| --- | --- | --- |
| [c](starter-policies/c.yaml) | Review calls to gets | Use fgets with the destination size and handle EOF. |
| [clojure](starter-policies/clojure.yaml) | Review read-string on text inputs | Use clojure.edn/read-string for EDN data and validate the shape. |
| [cpp](starter-policies/cpp.yaml) | Review owning raw allocations | Prefer make_unique for exclusive ownership and use a value or container when possible. |
| [csharp](starter-policies/csharp.yaml) | Review synchronous Task waits | Await the task at an async boundary to avoid blocking the caller. |
| [css](starter-policies/css.yaml) | Preserve visible keyboard focus | Provide a visible :focus-visible style when suppressing the default outline. |
| [dart](starter-policies/dart.yaml) | Review public API use of dynamic containers | Use a typed model or validate Object? values at the boundary. |
| [elixir](starter-policies/elixir.yaml) | Review runtime atom creation | Use an explicit allowlist or keep external identifiers as strings. |
| [erlang](starter-policies/erlang.yaml) | Review runtime atom creation | Use a fixed lookup table for identifiers from outside the application. |
| [generic](starter-policies/generic.yaml) | Keep local environment files out of source control | Commit a documented .env.example with placeholders and keep runtime values in a secret store. |
| [go](starter-policies/go.yaml) | Review disabled TLS certificate verification | Use the system trust store or supply the expected CA through RootCAs. |
| [html](starter-policies/html.yaml) | Review inline event handlers | Attach event listeners in JavaScript so the page can use a strict Content Security Policy. |
| [java](starter-policies/java.yaml) | Review native object deserialization | Prefer an explicit data format with schema validation at external boundaries. |
| [javascript](starter-policies/javascript.yaml) | Review eval calls | Use JSON.parse for JSON data or dispatch through a fixed map of permitted handlers. |
| [json](starter-policies/json.yaml) | Review wildcard CORS configuration | Use explicit trusted origins where browser access should be restricted. |
| [kotlin](starter-policies/kotlin.yaml) | Review non-null assertions | Use a safe call or requireNotNull with a message describing the violated contract. |
| [lua](starter-policies/lua.yaml) | Review dynamic code loading | Parse configuration as data and dispatch only to registered functions. |
| [markdown](starter-policies/markdown.yaml) | Review unfinished links | Replace the placeholder with a valid destination or remove the link. |
| [objective-c](starter-policies/objective-c.yaml) | Review synchronous URL loading | Use NSURLSession and handle completion asynchronously. |
| [php](starter-policies/php.yaml) | Review unsafe deserialization calls | Use JSON with schema validation for data crossing a trust boundary. |
| [powershell](starter-policies/powershell.yaml) | Review string evaluation | Invoke the intended command with separate arguments or use a fixed dispatch table. |
| [python](starter-policies/python.yaml) | Review subprocess shell execution | Pass an argument list to subprocess and leave shell execution disabled. |
| [r](starter-policies/r.yaml) | Review parsed expressions passed to eval | Use typed data inputs or a named function selected from a fixed mapping. |
| [ruby](starter-policies/ruby.yaml) | Review native object deserialization | Use JSON.parse and validate the result for external data. |
| [rust](starter-policies/rust.yaml) | Review unwrap calls outside conventional test paths | Return or propagate a Result and add context where failure can occur. |
| [scala](starter-policies/scala.yaml) | Review unbounded blocking waits | Compose the Future or use a bounded timeout at a justified synchronous boundary. |
| [shell](starter-policies/shell.yaml) | Review eval in scripts | Call the command directly with properly quoted arguments or use an array in Bash. |
| [svelte](starter-policies/svelte.yaml) | Review raw HTML rendering | Use escaped interpolation for text. For intentional markup, sanitize at the trust boundary. |
| [swift](starter-policies/swift.yaml) | Review forced try outside conventional test paths | Propagate errors with try or recover in a do/catch block. |
| [toml](starter-policies/toml.yaml) | Review explicitly disabled certificate verification | Enable verification and configure the intended trust roots when needed. |
| [typescript](starter-policies/typescript.yaml) | Review unconditional type-check suppression | Fix the type or use a narrow @ts-expect-error with a reason when a suppression is warranted. |
| [xml](starter-policies/xml.yaml) | Review external DTD references | Prefer a local schema and disable external entity resolution in the consuming parser. |
| [yaml](starter-policies/yaml.yaml) | Review write-all GitHub Actions permissions | Declare the least-privilege permissions needed by the workflow or job. |
