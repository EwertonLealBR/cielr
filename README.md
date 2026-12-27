<img src="assets/icon.svg" width="64" height="64" alt="">

# cielR

A small coding-agent harness in Rust. It runs threads on a ChatGPT or a Claude subscription, and [Ciel](https://github.com/ashx-j/ciel) drives it over ACP on stdio. One process serves one route.

| Route | How it runs | Sign-in |
|---|---|---|
| `chatgpt` | cielR runs the agent loop itself | `cielr login chatgpt` |
| `claude` | cielR drives the installed Claude Code, 2.1.306 or later | `cielr login claude`, or the sign-in Claude Code already has |
| `openai` | cielR runs the agent loop itself | An API key, `cielr login openai` |
| `anthropic` | cielR runs the agent loop itself | An API key, `cielr login anthropic` |

It is an experiment. Expect it to change without notice. It has no telemetry and sends nothing to its author.

## Install

On Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/ashx-j/cielr/main/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ashx-j/cielr/main/install.ps1 | iex
```

It puts cielR in `~/.local/bin`, or in the folder that `CIELR_INSTALL_DIR` names. Run it again to update. Both need an x86-64 machine. The `claude` route also needs [Claude Code](https://code.claude.com/docs/en/setup).

## Use it in T3 Code

1. Open Settings, Providers, Add provider, then "Set up manually" and "Run a local command".
2. The command is `cielr`, or the full path of the binary, with the 1 argument `acp`.
3. Press "Sign in" and pick a subscription or an API key. A Claude Code that is signed in already needs nothing more.

"Manage" switches to another one later. A thread stays with the one it began on. To use 2 at the same time, add cielR a second time with the arguments `acp`, `--route` and the route's id.

## Try it without Ciel

```sh
cielr login chatgpt
cielr status --json --route chatgpt --refresh
echo "What does this project do?" | cielr run --print --route chatgpt --model <model id> --read-only
```

`cielr status --json` lists the model ids of a route. `--print` prints only the answer and keeps no session. Without it, cielR prints each event and the session id. Sessions, settings and sign-ins are in `~/.cielr`, or in the folder that `CIELR_HOME` names.

## Build and docs

- `AGENTS.md`: how to build and test it on Linux and Windows.
- `reference/contract.md`: how every command and ACP method behaves.
- `reference/climb.md`: how a change that should make cielR smaller or faster is judged.

cielR is under the [MIT license](LICENSE). `THIRD_PARTY_NOTICES` names the code it took from others.

Created in [T3 Code](https://t3.codes).
