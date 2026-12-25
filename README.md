<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="yungSNAT: Unmercenary Rust tools. Ad gloriam eius, non meam. Pixel art of a two-pan balance scale beside the yungSNAT wordmark in slab-serif block letters.">
  </picture>
</p>

<div align="center">

[Start here](#start-here) · [Choose a tool](#choose-a-tool) · [Coding agents and catalogue search](#coding-agents-and-catalogue-search) · [Writing, documents and privacy](#writing-documents-and-privacy) · [Install and verify](#install-and-verify) · [Releases](#latest-releases)

[![Profile checks](https://github.com/yungSNAT/yungSNAT/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/yungSNAT/yungSNAT/actions/workflows/check.yml?query=branch%3Amain) [![Codecov](https://codecov.io/gh/yungSNAT/yungSNAT/branch/main/graph/badge.svg)](https://app.codecov.io/gh/yungSNAT/yungSNAT/tree/main) [![Mutation score (profile anchors)](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FyungSNAT%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md) [![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_EquityBot3&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_EquityBot3) [![Codacy code quality](https://app.codacy.com/project/badge/Grade/4129fef9b4a74cdcad002414727c1854)](https://app.codacy.com/gh/yungSNAT/yungSNAT/dashboard)

</div>

**yungSNAT** publishes 8 free, open source, local-first tools for coding agents, catalogue search, writing, PDF documents and Australian privacy, written mainly in Rust by [Ryan Duguid](https://github.com/ryanduguid). Run the command line tools locally or try the writing and ASCII editors in your browser. Some features, such as model requests, use external services. For Australian accounting software, see [ryanduguid](https://github.com/ryanduguid).

## Start here

Start with Reformed Agent to run a coding agent, BigSister to find wasted tokens or Laconic to check Australian English.

1. **[Reformed Agent](https://github.com/yungSNAT/reformed-agent)** is a Rust port of [Hermes Agent](https://github.com/NousResearch/hermes-agent) built on [Hermes Agent Ultra](https://github.com/sheawinkler/hermes-agent-ultra). The standalone binary needs no Python or Node.js runtime. Tools that call external programs such as FFmpeg still need those programs. Unpack the [latest release](https://github.com/yungSNAT/reformed-agent/releases/latest) for your system. Run `./reformed --version` and `./reformed tools list` in that folder. Neither command needs an API key.
2. **[BigSister](https://github.com/yungSNAT/BigSister)**: reports where a coding agent spends tokens and checks, directly from local transcripts without printing message text. Install the [latest release](https://github.com/yungSNAT/BigSister/releases/latest) or `brew install yungSNAT/tap/bigsister`, then run `bigsister all --sample` on built-in synthetic sessions before reading your own.
3. **[Laconic](https://github.com/yungSNAT/Laconic)**: lints prose for Australian English house style and checks that an edit kept its facts. [Try it in your browser](https://yungsnat.github.io/Laconic/): your text never leaves the page.

## Choose a tool

| What you want to do | Tool |
| --- | --- |
| Run an autonomous coding agent in Rust without Python or Node.js | [Reformed Agent](https://github.com/yungSNAT/reformed-agent) |
| Audit token waste from Claude Code, Codex, Antigravity or Copilot logs | [BigSister](https://github.com/yungSNAT/BigSister) |
| Keep coding agents to the smallest verified diff with no bloat | [Puritanical](https://github.com/yungSNAT/Puritanical) |
| Search public Yupoo catalogues together on your computer | [DiogenesLamp](https://github.com/yungSNAT/DiogenesLamp) |
| Lint prose in Australian English and verify edits keep facts | [Laconic](https://github.com/yungSNAT/Laconic) |
| Prepare Australian Privacy Act data-broker requests from your own email | [HadesHelm](https://github.com/yungSNAT/HadesHelm) |
| Read, edit, OCR and permanently redact PDFs offline in Rust | [PlutarchPages](https://github.com/yungSNAT/PlutarchPages) |
| Create ASCII art, block lettering and animations in CLI or browser | [ApollinaireASCII](https://github.com/yungSNAT/ApollinaireASCII) |

## Coding agents and catalogue search

<p>
<a href="https://github.com/yungSNAT/reformed-agent"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/reformed-agent-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/reformed-agent-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/reformed-agent-light.svg"><img src=".github/assets/cards/reformed-agent.svg" width="49%" alt="Reformed Agent card: A Rust port of Hermes Agent that runs without Python or Node.js."></picture></a>
<a href="https://github.com/yungSNAT/BigSister"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/bigsister-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/bigsister-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/bigsister-light.svg"><img src=".github/assets/cards/bigsister.svg" width="49%" alt="BigSister card: Find where your coding agent's tokens go, from its own transcripts."></picture></a>
</p>

<p>
<a href="https://github.com/yungSNAT/Puritanical"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/puritanical-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/puritanical-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/puritanical-light.svg"><img src=".github/assets/cards/puritanical.svg" width="49%" alt="Puritanical card: No accretions: the smallest correct change, verified."></picture></a>
<a href="https://github.com/yungSNAT/DiogenesLamp"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/diogenes-lamp-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/diogenes-lamp-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/diogenes-lamp-light.svg"><img src=".github/assets/cards/diogenes-lamp.svg" width="49%" alt="DiogenesLamp. Search Yupoo catalogues together on your computer."></picture></a>
</p>

- [reformed-agent](https://github.com/yungSNAT/reformed-agent): autonomous coding-agent runtime written in Rust, ported from Hermes Agent via Hermes Agent Ultra. Includes CLI, TUI, MCP client and server, skills, cron automation and local desktop gateway with no Python or Node.js runtime required ([releases](https://github.com/yungSNAT/reformed-agent/releases/latest)). [![reformed-agent latest release](https://badgen.net/github/release/yungSNAT/reformed-agent/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/reformed-agent/releases/latest)
- [BigSister](https://github.com/yungSNAT/BigSister): local token forensics for Claude Code, Codex, Antigravity (desktop and CLI), Copilot (CLI, VS Code and App), Cursor, pi, OpenCode, Gemini CLI, Qwen Code, Cline, Hermes Agent, Reformed Agent, OpenClaw and OTLP/JSON traces. Never prints message text and makes no network calls unless `--prices-update` is passed. Try `bigsister all --sample` ([install](https://github.com/yungSNAT/BigSister#install)). [![BigSister latest release](https://badgen.net/github/release/yungSNAT/BigSister/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/BigSister/releases/latest)
- [Puritanical](https://github.com/yungSNAT/Puritanical): rules and skills for 13 coding agents (including Claude Code, Codex, Antigravity and Hermes Agent) that enforce the smallest verified change and block speculative bloat, forked from Chisle. Try `node bin/install.js --only codex --dry-run` in a clone or `npx @yungsnat/puritanical --only codex --dry-run` ([install](https://github.com/yungSNAT/Puritanical#install)), then drop `--dry-run` to install. [![Puritanical latest release](https://badgen.net/github/release/yungSNAT/Puritanical/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Puritanical/releases/latest)
- [DiogenesLamp](https://github.com/yungSNAT/DiogenesLamp) indexes covers and titles from public Yupoo albums for local search. [Install DiogenesLamp](https://github.com/yungSNAT/DiogenesLamp#install) and try `lamp demo` with synthetic data. [![DiogenesLamp latest release](https://badgen.net/github/release/yungSNAT/DiogenesLamp/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/DiogenesLamp/releases/latest)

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

- **Install with Homebrew** on macOS or Linux. Run `brew tap yungSNAT/tap` once, then install `apollinaire`, `bigsister`, `hadeshelm`, `laconic-check` or `reformed-agent`. For example, run `brew install yungSNAT/tap/bigsister`.
- **Download a binary** from the [latest release](#latest-releases) for your tool. Check the operating system and architecture in the filename. Compare the SHA-256 digest of the download with its checksum file or manifest. Available installers and attestations vary by project.
- **Try the browser tools** without installing anything. [Laconic](https://yungsnat.github.io/Laconic/) and [ApollinaireASCII](https://yungsnat.github.io/ApollinaireASCII/) run locally in the browser via WebAssembly.
- **Browse [public forks and upstream contributions](https://github.com/yungSNAT/yungSNAT/blob/main/FORKS.md)** for directory listings and earlier proposals.

## Latest releases

Each project’s latest release at the last profile refresh, newest first. The [daily workflow](https://github.com/yungSNAT/yungSNAT/blob/main/.github/workflows/releases.yml) proposes updates to both lists.

<!-- releases:start -->
- 25 Dec 2026: [DiogenesLamp v0.1.7](https://github.com/yungSNAT/DiogenesLamp/releases/tag/v0.1.7)
- 25 Dec 2026: [reformed-agent v0.25.9](https://github.com/yungSNAT/reformed-agent/releases/tag/v0.25.9)
- 25 Dec 2026: [Laconic laconic-check-v0.15.1](https://github.com/yungSNAT/Laconic/releases/tag/laconic-check-v0.15.1)
- 25 Dec 2026: [PlutarchPages v0.24.3](https://github.com/yungSNAT/PlutarchPages/releases/tag/v0.24.3)
- 23 Dec 2026: [ApollinaireASCII v0.12.0](https://github.com/yungSNAT/ApollinaireASCII/releases/tag/v0.12.0)
- 23 Dec 2026: [Puritanical v4.5.3](https://github.com/yungSNAT/Puritanical/releases/tag/v4.5.3)
- 22 Dec 2026: [BigSister v0.12.0](https://github.com/yungSNAT/BigSister/releases/tag/v0.12.0)
- 22 Dec 2026: [HadesHelm v0.6.1](https://github.com/yungSNAT/HadesHelm/releases/tag/v0.6.1)
<!-- releases:end -->

## Recent work

The 8 most recent pull requests merged across these projects at the last profile refresh.

<!-- activity:start -->
- 25 Dec 2026: [PlutarchPages #473](https://github.com/yungSNAT/PlutarchPages/pull/473): Compare FormCalc lists using their first non-null value
- 25 Dec 2026: [DiogenesLamp #22](https://github.com/yungSNAT/DiogenesLamp/pull/22): fix\(ci\)\: keep test \(macos-latest\) check name when skipping docs…
- 25 Dec 2026: [PlutarchPages #450](https://github.com/yungSNAT/PlutarchPages/pull/450): Make text reading order and directed baseline rules explicit
- 25 Dec 2026: [reformed-agent #1732](https://github.com/yungSNAT/reformed-agent/pull/1732): fix\(gateway\)\: block protected credential files in media delivery
- 25 Dec 2026: [ApollinaireASCII #295](https://github.com/yungSNAT/ApollinaireASCII/pull/295): Wrap narrow Mermaid labels instead of silently truncating
- 25 Dec 2026: [PlutarchPages #457](https://github.com/yungSNAT/PlutarchPages/pull/457): Reuse the document matcher for PDF strings and names
- 25 Dec 2026: [ApollinaireASCII #293](https://github.com/yungSNAT/ApollinaireASCII/pull/293): Accept Mermaid 13 front matter, titles and plain architecture headers
- 25 Dec 2026: [PlutarchPages #466](https://github.com/yungSNAT/PlutarchPages/pull/466): Use exact palette colours for the whole interface
<!-- activity:end -->

The banner's lettering and emblem are drawn from Cascadia Mono and Besley glyphs (SIL OFL 1.1).

---

<p align="center"><sub>Reusing this? It has no licence; beyond copyright exceptions and GitHub's terms, ask <a href="https://github.com/ryanduguid">Ryan Duguid</a> first. AI agents: see <a href="https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a> and the repository index in <a href="https://github.com/yungSNAT/yungSNAT/blob/main/llms.txt">llms.txt</a>.<br><i>Ad gloriam eius, non meam.</i></sub></p>
