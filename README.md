<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="yungSNAT: Unmercenary Rust tools. Ad gloriam eius, non meam. Pixel art of a two-pan balance scale beside the yungSNAT wordmark in slab-serif block letters.">
  </picture>
</p>

<div align="center">

[Start here](#start-here) · [Choose a tool](#choose-a-tool) · [Coding-agent tools](#coding-agent-tools) · [Writing, documents and privacy](#writing-documents-and-privacy) · [Install and verify](#install-and-verify) · [Releases](#latest-releases)

[![VirusTotal lookup](.github/assets/badges/virustotal.svg)](https://www.virustotal.com/gui/home/search)
[![Mutation score (profile anchors)](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FyungSNAT%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)

</div>

**yungSNAT** publishes 8 free, open source, local-first tools for coding agents, writing, PDF documents and Australian privacy, written mainly in Rust by [Ryan Duguid](https://github.com/ryanduguid). Run the command line tools locally or try the writing and ASCII editors in your browser. Some features, such as model requests, use external services. For Australian accounting software, see [ryanduguid](https://github.com/ryanduguid).

## Start here

Start with Reformed Agent to run a coding agent, BigSister to find wasted tokens or Laconic to check Australian English.

1. **[Reformed Agent](https://github.com/yungSNAT/reformed-agent)**: a Rust port of [Hermes Agent](https://github.com/NousResearch/hermes-agent), built on [Hermes Agent Ultra](https://github.com/sheawinkler/hermes-agent-ultra). It ships as standalone binaries and needs no Python or Node.js runtime; tools that call an external program, such as FFmpeg, still need that program. Unpack the archive for your system from the [latest release](https://github.com/yungSNAT/reformed-agent/releases/latest) and run `./hermes --version` and `./hermes tools list` in its folder: neither needs an API key.
2. **[BigSister](https://github.com/yungSNAT/BigSister)**: reports where a coding agent spends tokens and checks, directly from local transcripts without printing message text. Install the [latest release](https://github.com/yungSNAT/BigSister/releases/latest) or `brew install yungSNAT/tap/bigsister`, then run `bigsister all --sample` on built-in synthetic sessions before reading your own.
3. **[Laconic](https://github.com/yungSNAT/Laconic)**: lints prose for Australian English house style and checks that an edit kept its facts. [Try it in your browser](https://yungsnat.github.io/Laconic/): your text never leaves the page.

## Choose a tool

| What you want to do | Tool |
| --- | --- |
| Run an autonomous coding agent in Rust without Python or Node.js | [Reformed Agent](https://github.com/yungSNAT/reformed-agent) |
| Audit token waste from Claude Code, Codex, Antigravity or Copilot logs | [BigSister](https://github.com/yungSNAT/BigSister) |
| Keep coding agents to the smallest verified diff with no bloat | [Puritanical](https://github.com/yungSNAT/Puritanical) |
| Get a ChatGPT or OpenAI second-opinion code review via CLI or MCP | [Alcuin](https://github.com/yungSNAT/Alcuin) |
| Lint prose in Australian English and verify edits keep facts | [Laconic](https://github.com/yungSNAT/Laconic) |
| Prepare Australian Privacy Act data-broker requests from your own email | [HadesHelm](https://github.com/yungSNAT/HadesHelm) |
| Read, edit, OCR and permanently redact PDFs offline in Rust | [PlutarchPages](https://github.com/yungSNAT/PlutarchPages) |
| Create ASCII art, block lettering and animations in CLI or browser | [ApollinaireASCII](https://github.com/yungSNAT/ApollinaireASCII) |

## Coding-agent tools

<p>
<a href="https://github.com/yungSNAT/reformed-agent"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/reformed-agent-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/reformed-agent-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/reformed-agent-light.svg"><img src=".github/assets/cards/reformed-agent.svg" width="49%" alt="Reformed Agent card: A Rust port of Hermes Agent that runs without Python or Node.js."></picture></a>
<a href="https://github.com/yungSNAT/BigSister"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/bigsister-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/bigsister-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/bigsister-light.svg"><img src=".github/assets/cards/bigsister.svg" width="49%" alt="BigSister card: Find where your coding agent's tokens go, from its own transcripts."></picture></a>
</p>

<p>
<a href="https://github.com/yungSNAT/Puritanical"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/puritanical-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/puritanical-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/puritanical-light.svg"><img src=".github/assets/cards/puritanical.svg" width="49%" alt="Puritanical card: No accretions: the smallest correct change, verified."></picture></a>
<a href="https://github.com/yungSNAT/Alcuin"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/alcuin-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/alcuin-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/alcuin-light.svg"><img src=".github/assets/cards/alcuin.svg" width="49%" alt="Alcuin card: Ask ChatGPT about your code; keep every answer."></picture></a>
</p>

- [reformed-agent](https://github.com/yungSNAT/reformed-agent): autonomous coding-agent runtime written in Rust, ported from Hermes Agent via Hermes Agent Ultra. Includes CLI, TUI, MCP client and server, skills, cron automation and local desktop gateway with no Python or Node.js runtime required ([releases](https://github.com/yungSNAT/reformed-agent/releases/latest)). [![reformed-agent latest release](https://badgen.net/github/release/yungSNAT/reformed-agent/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/reformed-agent/releases/latest)
- [BigSister](https://github.com/yungSNAT/BigSister): local token forensics for Claude Code, Codex, Antigravity desktop, Copilot VS Code, Copilot App, pi, OpenCode, Gemini CLI, Qwen Code, Cline and OTLP/JSON traces. Never prints message text and makes no network calls unless `--prices-update` is passed. Try `bigsister all --sample` ([install](https://github.com/yungSNAT/BigSister#install)). [![BigSister latest release](https://badgen.net/github/release/yungSNAT/BigSister/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/BigSister/releases/latest)
- [Puritanical](https://github.com/yungSNAT/Puritanical): rules and skills for 13 coding agents (including Claude Code, Codex, Antigravity and Hermes Agent) that enforce the smallest verified change and block speculative bloat, forked from Chisle. Try `node bin/install.js --only codex --dry-run` in a clone ([install](https://github.com/yungSNAT/Puritanical#install)), then drop `--dry-run` to install. [![Puritanical latest release](https://badgen.net/github/release/yungSNAT/Puritanical/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Puritanical/releases/latest)
- [Alcuin](https://github.com/yungSNAT/Alcuin): Rust CLI and MCP server for asking ChatGPT, OpenAI or Azure OpenAI to review source files and saving each answer as a durable local session. Try `alcuin --dry-run summary --files-report -p "Review this module" --file src/lib.rs` ([install](https://github.com/yungSNAT/Alcuin#install)). [![Alcuin latest release](https://badgen.net/github/release/yungSNAT/Alcuin/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Alcuin/releases/latest)

## Writing, documents and privacy

<p>
<a href="https://github.com/yungSNAT/Laconic"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/laconic-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/laconic-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/laconic-light.svg"><img src=".github/assets/cards/laconic.svg" width="49%" alt="Laconic card: Answer first. Built to keep facts. Australian English."></picture></a>
<a href="https://github.com/yungSNAT/HadesHelm"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/hadeshelm-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/hadeshelm-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/hadeshelm-light.svg"><img src=".github/assets/cards/hadeshelm.svg" width="49%" alt="HadesHelm card: Privacy Act requests to data brokers, sent by you."></picture></a>
</p>

<p>
<a href="https://github.com/yungSNAT/PlutarchPages"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/plutarchpages-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/plutarchpages-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/plutarchpages-light.svg"><img src=".github/assets/cards/plutarchpages.svg" width="49%" alt="PlutarchPages card: Read, organise and secure PDFs locally, in pure Rust."></picture></a>
<a href="https://github.com/yungSNAT/ApollinaireASCII"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/apollinaireascii-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/apollinaireascii-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/apollinaireascii-light.svg"><img src=".github/assets/cards/apollinaireascii.svg" width="49%" alt="ApollinaireASCII card: Static art, lettering and animation in real ASCII text."></picture></a>
</p>

- [Laconic](https://github.com/yungSNAT/Laconic): Australian English prose linter (`laconic-check`), fact-preserving edit verifier and AI writing skill for Claude Code, Codex, Antigravity and Hermes Agent. Try `npx skills add yungSNAT/laconic --global --agent "*" --yes`, or [check text in your browser](https://yungsnat.github.io/Laconic/). [![Laconic latest release](https://badgen.net/github/release/yungSNAT/Laconic/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Laconic/releases/latest)
- [HadesHelm](https://github.com/yungSNAT/HadesHelm): local-first Australian Privacy Act CLI (formerly GhostSoap) that prepares data-broker access, correction and removal requests for you to send from your own mailbox, tracks deadlines and replies, and exports tamper-evident OAIC escalation bundles. Try `cargo run --locked -- plan --pack start-here` in a clone ([install](https://github.com/yungSNAT/HadesHelm#install), [site](https://yungsnat.github.io/HadesHelm/)). [![HadesHelm latest release](https://badgen.net/github/release/yungSNAT/HadesHelm/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/HadesHelm/releases/latest)
- [PlutarchPages](https://github.com/yungSNAT/PlutarchPages): pure Rust desktop PDF reader and editor for macOS, Windows, Linux, FreeBSD and the web, built on PdfCraft. Organises, splits, combines, OCRs and redacts PDFs locally without uploading documents ([downloads](https://github.com/yungSNAT/PlutarchPages/releases/latest)). [![PlutarchPages latest release](https://badgen.net/github/release/yungSNAT/PlutarchPages/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/PlutarchPages/releases/latest)
- [ApollinaireASCII](https://github.com/yungSNAT/ApollinaireASCII): Rust library, CLI and WebAssembly browser editor for static ASCII art, block lettering and animations, built on RASCII. [Try the browser editor](https://yungsnat.github.io/ApollinaireASCII/). [![ApollinaireASCII latest release](https://badgen.net/github/release/yungSNAT/ApollinaireASCII/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/ApollinaireASCII/releases/latest)

## Install and verify

- **Install with Homebrew** on macOS or Linux. Run `brew tap yungSNAT/tap` once, then install `alcuin`, `bigsister` or `hadeshelm`. For example, run `brew install yungSNAT/tap/bigsister`.
- **Download a binary** from the [latest release](#latest-releases) for your tool. Check the operating system and architecture in the filename. Compare the SHA-256 digest of the download with its checksum file or manifest. Available installers and attestations vary by project.
- **Try the browser tools** without installing anything. [Laconic](https://yungsnat.github.io/Laconic/) and [ApollinaireASCII](https://yungsnat.github.io/ApollinaireASCII/) run locally in the browser via WebAssembly.
- **Browse [public forks and upstream contributions](https://github.com/yungSNAT/yungSNAT/blob/main/FORKS.md)** for directory listings and earlier proposals.

## Latest releases

The latest published release from each project, newest first. [Release workflow](https://github.com/yungSNAT/yungSNAT/blob/main/.github/workflows/releases.yml)

<!-- releases:start -->
- 13 Dec 2026: [Puritanical v4.2.2](https://github.com/yungSNAT/Puritanical/releases/tag/v4.2.2)
- 13 Dec 2026: [HadesHelm v0.3.0](https://github.com/yungSNAT/HadesHelm/releases/tag/v0.3.0)
- 13 Dec 2026: [reformed-agent v0.23.1](https://github.com/yungSNAT/reformed-agent/releases/tag/v0.23.1)
- 12 Dec 2026: [Alcuin v0.3.1](https://github.com/yungSNAT/Alcuin/releases/tag/v0.3.1)
- 12 Dec 2026: [Laconic laconic-check-v0.10.0](https://github.com/yungSNAT/Laconic/releases/tag/laconic-check-v0.10.0)
- 12 Dec 2026: [BigSister v0.6.1](https://github.com/yungSNAT/BigSister/releases/tag/v0.6.1)
- 12 Dec 2026: [PlutarchPages v0.22.0](https://github.com/yungSNAT/PlutarchPages/releases/tag/v0.22.0)
- 11 Dec 2026: [ApollinaireASCII v0.6.0](https://github.com/yungSNAT/ApollinaireASCII/releases/tag/v0.6.0)
<!-- releases:end -->

## Recent work

The most recently merged pull requests across the projects above, newest first. [Same workflow](https://github.com/yungSNAT/yungSNAT/blob/main/.github/workflows/releases.yml)

<!-- activity:start -->
- 14 Dec 2026: [Laconic #293](https://github.com/yungSNAT/Laconic/pull/293): Add proofreading rules to laconic-check lint
- 14 Dec 2026: [reformed-agent #1148](https://github.com/yungSNAT/reformed-agent/pull/1148): ci\: run the full test suite on Linux arm64
- 14 Dec 2026: [reformed-agent #1146](https://github.com/yungSNAT/reformed-agent/pull/1146): fix\(agent\)\: point the truncated summary footer at the line the cut is on
- 14 Dec 2026: [reformed-agent #1128](https://github.com/yungSNAT/reformed-agent/pull/1128): build\(photon\)\: clear the sidecar\'s 6 dependency alerts
- 14 Dec 2026: [reformed-agent #1140](https://github.com/yungSNAT/reformed-agent/pull/1140): fix\(upstream-sync\)\: skip SQLite\'s checkpoint when a queue call closes…
- 14 Dec 2026: [BigSister #186](https://github.com/yungSNAT/BigSister/pull/186): docs\(benchmark\)\: re-check the v0.6.1 release against both tools
- 14 Dec 2026: [reformed-agent #1127](https://github.com/yungSNAT/reformed-agent/pull/1127): fix\(build\)\: keep the embedded revision fresh in linked worktrees
- 14 Dec 2026: [reformed-agent #1137](https://github.com/yungSNAT/reformed-agent/pull/1137): ci\(release\)\: publish a signed multi-arch container image to GHCR
<!-- activity:end -->

The banner's lettering and emblem are drawn from Cascadia Mono and Besley glyphs (SIL OFL 1.1).

---

<p align="center"><sub>Reusing this? It has no licence; beyond copyright exceptions and GitHub's terms, ask <a href="https://github.com/ryanduguid">Ryan Duguid</a> first. AI agents: see <a href="https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a> and the repository index in <a href="https://github.com/yungSNAT/yungSNAT/blob/main/llms.txt">llms.txt</a>.<br><i>Ad gloriam eius, non meam.</i></sub></p>
