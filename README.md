# cielR

A small coding agent in Rust that runs on your ChatGPT or Claude subscription, or on an API key. It works in any app that speaks [ACP](https://agentclientprotocol.com), such as T3 Code, and from a terminal.

Its goal is to use as little memory and CPU as possible. Measured on Linux, a thread takes about 1.2 MiB of memory when it opens and 3.4 MiB after a turn, except on the `claude` route, which also runs Claude Code.

cielR is an experiment and can change without notice. It has no telemetry and no sandbox, so the commands the agent runs have your rights.

## Install

On Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/ashx-j/cielr/main/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ashx-j/cielr/main/install.ps1 | iex
```

Run the command again to update. Both builds are for x86-64, and there is none for macOS or ARM. On Windows, the agent runs its shell commands in the Git Bash of [Git for Windows](https://git-scm.com/download/win).

## Add it to T3 Code

1. Open Settings, Providers, Add provider, then "Set up manually" and "Run a local command".
2. The command is `cielr`, with the 1 argument `acp`.
3. Press "Sign in" and pick a subscription or an API key.

## Sign in from a terminal

| Route | Runs on | Sign-in |
|---|---|---|
| `chatgpt` | A ChatGPT subscription | `cielr login chatgpt` |
| `claude` | A Claude subscription, through [Claude Code](https://code.claude.com/docs/en/setup) 2.1.306 or later | `cielr login claude`, or Claude Code's own sign-in |
| `openai` | An OpenAI API key | `cielr login openai` |
| `anthropic` | An Anthropic API key | `cielr login anthropic` |

## License

[MIT](LICENSE). `THIRD_PARTY_NOTICES` names the code cielR took from others.
