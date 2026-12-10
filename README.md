<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="yungSNAT: Unmercenary Rust tools. Ad gloriam eius, non meam. Pixel art of a two-pan balance scale beside the yungSNAT wordmark in slab-serif block letters.">
  </picture>
</p>

<div align="center">

[Start here](#start-here) · [Coding-agent tools](#coding-agent-tools) · [Documents, privacy and more](#documents-privacy-and-more) · [Releases](#latest-releases)

[![VirusTotal lookup](.github/assets/badges/virustotal.svg)](https://www.virustotal.com/gui/home/search)

</div>

yungSNAT publishes free tools for coding agents, privacy and documents, mostly in Rust.
These are personal projects. For professional projects, see [ryanduguid](https://github.com/ryanduguid).

## Start here

These 3 tools run coding agents, track token use and check prose.

1. **[Reformed Agent](https://github.com/yungSNAT/reformed-agent)**: a Rust port of [Hermes Agent](https://github.com/NousResearch/hermes-agent), built on [Hermes Agent Ultra](https://github.com/sheawinkler/hermes-agent-ultra). It needs no Python or Node.js; tools that call another program, such as FFmpeg, still need that program. Unpack the archive for your system from the [v0.22.0 release](https://github.com/yungSNAT/reformed-agent/releases/tag/v0.22.0) and run `./hermes --version` and `./hermes tools list` in its folder: neither needs an API key.
2. **[BigSister](https://github.com/yungSNAT/BigSister)**: shows where a coding agent spends its tokens, from the transcripts it saves on your machine. Install the [latest release](https://github.com/yungSNAT/BigSister/releases/latest), then run `bigsister all --sample` for a full report on built-in synthetic sessions before you read your own.
3. **[Laconic](https://github.com/yungSNAT/Laconic)**: lints prose for Australian English house style and checks that an edit kept its facts. [Try it in your browser](https://yungsnat.github.io/Laconic/): your text never leaves the page.

Star the tool you use, or follow this account for new releases.

## Coding-agent tools

<p>
<a href="https://github.com/yungSNAT/Puritanical"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/puritanical-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/puritanical-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/puritanical-light.svg"><img src=".github/assets/cards/puritanical.svg" width="49%" alt="Puritanical card: No accretions: the smallest correct change, verified."></picture></a>
<a href="https://github.com/yungSNAT/Laconic"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/laconic-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/laconic-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/laconic-light.svg"><img src=".github/assets/cards/laconic.svg" width="49%" alt="Laconic card: Answer first. Built to keep facts. Australian English."></picture></a>
</p>

- [Puritanical](https://github.com/yungSNAT/Puritanical): the smallest correct change, verified. Rules and skills for 13 coding agents (including Claude Code, Codex and Gemini CLI), forked from Chisle. Try `node bin/install.js --only codex --dry-run` in a clone ([install](https://github.com/yungSNAT/Puritanical#install)), then drop `--dry-run` to install. [![Puritanical latest release](https://badgen.net/github/release/yungSNAT/Puritanical/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Puritanical/releases/latest)
- [Laconic](https://github.com/yungSNAT/Laconic): answer-first output and an AI-text humaniser in Australian English, for coding agents. Try `npx skills add yungSNAT/laconic --global --agent "*" --yes`. Or [check text in your browser](https://yungsnat.github.io/Laconic/). [![Laconic latest release](https://badgen.net/github/release/yungSNAT/Laconic/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Laconic/releases/latest)

<p>
<a href="https://github.com/yungSNAT/Alcuin"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/alcuin-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/alcuin-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/alcuin-light.svg"><img src=".github/assets/cards/alcuin.svg" width="49%" alt="Alcuin card: Ask ChatGPT about your code; keep every answer."></picture></a>
<a href="https://github.com/yungSNAT/BigSister"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/bigsister-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/bigsister-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/bigsister-light.svg"><img src=".github/assets/cards/bigsister.svg" width="49%" alt="BigSister card: Find where your coding agent's tokens go, from its own transcripts."></picture></a>
</p>

- [Alcuin](https://github.com/yungSNAT/Alcuin): ask ChatGPT, or the OpenAI or Azure OpenAI API, about your source files from a CLI or MCP server, and keep each answer. Try `alcuin --dry-run summary --files-report -p "Review this module" --file src/lib.rs` ([install](https://github.com/yungSNAT/Alcuin#install)). [![Alcuin latest release](https://badgen.net/github/release/yungSNAT/Alcuin/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/Alcuin/releases/latest)
- [BigSister](https://github.com/yungSNAT/BigSister): find where a coding agent's tokens go, from the transcripts Claude Code, Codex, pi, OpenCode, Gemini CLI, Qwen Code, Antigravity desktop and Cline save on your machine, plus OTLP/JSON traces. Try `bigsister all --sample` ([install](https://github.com/yungSNAT/BigSister#install)). [![BigSister latest release](https://badgen.net/github/release/yungSNAT/BigSister/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/BigSister/releases/latest)
- [reformed-agent](https://github.com/yungSNAT/reformed-agent): a Rust-first autonomous agent runtime, from Hermes Agent Ultra. [![reformed-agent latest release](https://badgen.net/github/release/yungSNAT/reformed-agent/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/reformed-agent/releases/latest)

## Documents, privacy and more

<p>
<a href="https://github.com/yungSNAT/HadesHelm"><picture><source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/cards/hadeshelm-phone-light.svg"><source media="(max-width: 600px)" srcset=".github/assets/cards/hadeshelm-phone.svg"><source media="(prefers-color-scheme: light)" srcset=".github/assets/cards/hadeshelm-light.svg"><img src=".github/assets/cards/hadeshelm.svg" width="49%" alt="HadesHelm card: Privacy Act requests to data brokers, sent by you."></picture></a>
</p>

- [HadesHelm](https://github.com/yungSNAT/HadesHelm): prepare Australian Privacy Act requests to data brokers, for you to send from your own mailbox, and track deadlines and replies. Try `cargo run --locked -- plan --pack start-here` in a clone ([install](https://github.com/yungSNAT/HadesHelm#install), [site](https://yungsnat.github.io/HadesHelm/)). [![HadesHelm latest release](https://badgen.net/github/release/yungSNAT/HadesHelm/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/HadesHelm/releases/latest)
- [PlutarchPages](https://github.com/yungSNAT/PlutarchPages): a pure Rust PDF workbench, from PdfCraft. [![PlutarchPages latest release](https://badgen.net/github/release/yungSNAT/PlutarchPages/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/PlutarchPages/releases/latest)
- [ApollinaireASCII](https://github.com/yungSNAT/ApollinaireASCII): a Rust library, CLI and browser editor for ASCII art, block lettering and animation, from RASCII. [Try the editor](https://yungsnat.github.io/ApollinaireASCII/). [![ApollinaireASCII latest release](https://badgen.net/github/release/yungSNAT/ApollinaireASCII/stable?label=release&color=66023C&labelColor=000000)](https://github.com/yungSNAT/ApollinaireASCII/releases/latest)

See [public forks and upstream contributions](https://github.com/yungSNAT/yungSNAT/blob/main/FORKS.md) for the directory listings and earlier proposals.

## Latest releases

The latest published release from each project, newest first. [Release workflow](https://github.com/yungSNAT/yungSNAT/blob/main/.github/workflows/releases.yml)

<!-- releases:start -->
- 7 Dec 2026: [Laconic laconic-check-v0.9.0](https://github.com/yungSNAT/Laconic/releases/tag/laconic-check-v0.9.0)
- 6 Dec 2026: [BigSister v0.5.0](https://github.com/yungSNAT/BigSister/releases/tag/v0.5.0)
- 6 Dec 2026: [HadesHelm v0.1.0](https://github.com/yungSNAT/HadesHelm/releases/tag/v0.1.0)
- 6 Dec 2026: [Puritanical v4.2.0](https://github.com/yungSNAT/Puritanical/releases/tag/v4.2.0)
- 6 Dec 2026: [ApollinaireASCII v0.5.0](https://github.com/yungSNAT/ApollinaireASCII/releases/tag/v0.5.0)
- 6 Dec 2026: [Alcuin v0.3.0](https://github.com/yungSNAT/Alcuin/releases/tag/v0.3.0)
- 24 Nov 2026: [reformed-agent v0.22.0](https://github.com/yungSNAT/reformed-agent/releases/tag/v0.22.0)
- 14 Nov 2026: [PlutarchPages v0.18.2](https://github.com/yungSNAT/PlutarchPages/releases/tag/v0.18.2)
<!-- releases:end -->

## Recent work

The most recently merged pull requests across the projects above, newest first. [Same workflow](https://github.com/yungSNAT/yungSNAT/blob/main/.github/workflows/releases.yml)

<!-- activity:start -->
- 10 Dec 2026: [reformed-agent #1003](https://github.com/yungSNAT/reformed-agent/pull/1003): feat\(tools\)\: add hardened Git checkpoint primitives \(T3C PR 09\)
- 10 Dec 2026: [reformed-agent #1012](https://github.com/yungSNAT/reformed-agent/pull/1012): feat\(agent\)\: add durable subagent continuation, execution budgets and…
- 10 Dec 2026: [reformed-agent #1005](https://github.com/yungSNAT/reformed-agent/pull/1005): feat\(auth\)\: add narrowing-only authorization grants and secret-safe…
- 10 Dec 2026: [reformed-agent #1013](https://github.com/yungSNAT/reformed-agent/pull/1013): Cover terminal recovery, session resume and model selection
- 10 Dec 2026: [BigSister #172](https://github.com/yungSNAT/BigSister/pull/172): feat\(adapters\)\: add Copilot VS Code and Copilot App SQLite adapters \(A2\)
- 9 Dec 2026: [reformed-agent #1010](https://github.com/yungSNAT/reformed-agent/pull/1010): Cover browser commands and malformed DevTools replies
- 9 Dec 2026: [reformed-agent #1000](https://github.com/yungSNAT/reformed-agent/pull/1000): feat\(telemetry\)\: emit OpenTelemetry GenAI semantic attributes on LLM and…
- 9 Dec 2026: [reformed-agent #1002](https://github.com/yungSNAT/reformed-agent/pull/1002): feat\(handoff\)\: add pure deterministic budgeted handoff builder \(T3C-2\)
<!-- activity:end -->

The banner's lettering and emblem are drawn from Cascadia Mono and Besley glyphs (SIL OFL 1.1).

---

<p align="center"><sub>Reusing this? It has no licence; beyond copyright exceptions and GitHub's terms, ask <a href="https://github.com/ryanduguid">Ryan Duguid</a> first. AI agents: see <a href="https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a> and the repository index in <a href="https://github.com/yungSNAT/yungSNAT/blob/main/llms.txt">llms.txt</a>.<br><i>Ad gloriam eius, non meam.</i></sub></p>
