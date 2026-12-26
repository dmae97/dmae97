<p align="center">
  <img src="https://raw.githubusercontent.com/dmae97/dmae97/main/assets/banner.svg?v=3" width="100%" alt="DMAE97 / Geunbin Yu - control systems for AI agents">
</p>

<p align="center">
  <strong>Independent AI researcher and developer</strong><br>
  Control systems for autonomous agents: DAG orchestration, MCP-native tooling, evidence-gated execution.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/STATUS-BUILDING%20OMK-22c55e?style=for-the-badge" alt="Status: building OMK">
  <img src="https://komarev.com/ghpvc/?username=dmae97&amp;label=PROFILE+VIEWS&amp;color=0e7490&amp;style=for-the-badge" alt="Profile views">
  <img src="https://img.shields.io/github/followers/dmae97?style=for-the-badge&amp;logo=github&amp;label=FOLLOWERS&amp;color=0e7490" alt="Followers">
  <img src="https://img.shields.io/github/stars/dmae97/omk?style=for-the-badge&amp;logo=github&amp;label=OMK+STARS&amp;color=6d28d9" alt="OMK stars">
</p>

<p align="center">
  <a href="https://arxiv.org/abs/2602.16873"><img src="https://img.shields.io/badge/arXiv-2602.16873-b31b1b?style=for-the-badge&amp;logo=arxiv&amp;logoColor=white" alt="AdaptOrch on arXiv"></a>
  <a href="https://orcid.org/0009-0006-2879-9514"><img src="https://img.shields.io/badge/ORCID-0009--0006--2879--9514-a6ce39?style=for-the-badge&amp;logo=orcid&amp;logoColor=white" alt="ORCID"></a>
  <a href="https://scholar.google.com/citations?user=3QymgisAAAAJ"><img src="https://img.shields.io/badge/Google%20Scholar-3QymgisAAAAJ-4285F4?style=for-the-badge&amp;logo=googlescholar&amp;logoColor=white" alt="Google Scholar"></a>
</p>

<p align="center">
  <a href="#about">About</a> /
  <a href="#stack">Stack</a> /
  <a href="#featured-systems">Systems</a> /
  <a href="#research">Research</a> /
  <a href="#github-telemetry">Telemetry</a> /
  <a href="#lab-notes">Lab notes</a> /
  <a href="#connect">Connect</a>
</p>

## About

I build the control layer for autonomous AI systems: how work is decomposed, routed across models and agents, checked against evidence, and recovered when a step fails. The focus is practical middleware and evaluation for multi-agent deployment, not another chat wrapper.

- **Building** [OMK](https://github.com/dmae97/omk), an open-source TypeScript coding agent with model switching and test-backed goals.
- **Researching** [AdaptOrch](https://arxiv.org/abs/2602.16873), task-adaptive orchestration across parallel, sequential, hierarchical, and hybrid topologies.
- **Shipping** [AdaptOrch](https://adaptorch.com): an open-source [test gate](https://github.com/dmae97/adaptorch-skills/blob/main/docs/test-gate.md) that shows whether a change hid, skipped or rewrote a test, a [GitHub Action](https://github.com/dmae97/adaptorch-action) that flags risky pull request diffs, and a hosted [MCP service](https://github.com/dmae97/Adaptorch-MCP) that runs multi-step tasks and keeps a record of each run.
- **Interests** model routing, adaptive synthesis, verification-guided inference, and agent evaluation.

## Stack

<p align="center">
  <img src="https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&amp;logo=typescript&amp;logoColor=white" alt="TypeScript">
  <img src="https://img.shields.io/badge/Python-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white" alt="Python">
  <img src="https://img.shields.io/badge/JavaScript-F7DF1E?style=for-the-badge&amp;logo=javascript&amp;logoColor=black" alt="JavaScript">
  <img src="https://img.shields.io/badge/Node.js-5FA04E?style=for-the-badge&amp;logo=nodedotjs&amp;logoColor=white" alt="Node.js">
  <img src="https://img.shields.io/badge/MCP-111827?style=for-the-badge&amp;logo=protocolsdotio&amp;logoColor=22d3ee" alt="MCP">
  <img src="https://img.shields.io/badge/Multi--Agent%20DAG-111827?style=for-the-badge&amp;logo=dependabot&amp;logoColor=a78bfa" alt="Multi-agent DAG">
  <img src="https://img.shields.io/badge/Evidence--Gated-111827?style=for-the-badge&amp;logo=checkmarx&amp;logoColor=34d399" alt="Evidence-gated execution">
  <img src="https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&amp;logo=docker&amp;logoColor=white" alt="Docker">
  <img src="https://img.shields.io/badge/GitHub%20Actions-2088FF?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white" alt="GitHub Actions">
  <img src="https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&amp;logo=linux&amp;logoColor=black" alt="Linux">
  <img src="https://img.shields.io/badge/npm-CB3837?style=for-the-badge&amp;logo=npm&amp;logoColor=white" alt="npm">
</p>

| Layer | What I work with |
| --- | --- |
| Agent runtime | MCP servers, multi-agent DAGs, topology routing, adaptive synthesis, evidence ledgers |
| Interfaces | CLI tools, MCP clients, PyQt6 desktop tooling, crawling pipelines |
| Delivery | Docker, GitHub Actions, Linux, npm |
| Evaluation | tool-use checks, replayable runs, regression testing, reasoning-content handling |

## Featured systems

<table>
<tr>
<td width="50%" valign="top">
  <a href="https://github.com/dmae97/omk">
    <img src="https://github-readme-stats.vercel.app/api/pin/?username=dmae97&amp;repo=omk&amp;theme=tokyonight&amp;hide_border=true&amp;description_lines_count=3" width="100%" alt="OMK">
  </a>
</td>
<td width="50%" valign="top">
  <a href="https://github.com/dmae97/Adaptorch-MCP">
    <img src="https://github-readme-stats.vercel.app/api/pin/?username=dmae97&amp;repo=Adaptorch-MCP&amp;theme=tokyonight&amp;hide_border=true&amp;description_lines_count=3" width="100%" alt="AdaptOrch MCP">
  </a>
</td>
</tr>
<tr>
<td width="50%" valign="top">
  <a href="https://github.com/dmae97/omk-crawling">
    <img src="https://github-readme-stats.vercel.app/api/pin/?username=dmae97&amp;repo=omk-crawling&amp;theme=tokyonight&amp;hide_border=true&amp;description_lines_count=3" width="100%" alt="omk-crawling">
  </a>
</td>
<td width="50%" valign="top">
  <a href="https://github.com/dmae97/roblox-studio-mcp-server-updated">
    <img src="https://github-readme-stats.vercel.app/api/pin/?username=dmae97&amp;repo=roblox-studio-mcp-server-updated&amp;theme=tokyonight&amp;hide_border=true&amp;description_lines_count=3" width="100%" alt="Roblox Studio MCP">
  </a>
</td>
</tr>
</table>

**Try OMK**

```bash
npm install -g open-multi-agent-kit --ignore-scripts
cd your-project
omk
```

Requires Node.js 22.19 or newer. The first run opens `/login` for a subscription, API key, or local model.

**Try AdaptOrch**

Your agent says the tests passed. Did it fix the code, or the tests? This demo needs Git, Python 3.10+ and [uv](https://docs.astral.sh/uv/), and no account:

```bash
uvx --from git+https://github.com/dmae97/adaptorch-skills adaptorch-gate --demo
```

- In Claude Code, Codex, Grok Build and other agents: `npx skills add dmae97/adaptorch-skills --skill adaptorch-verify` installs the gate as an Agent Skill.
- On pull requests: [AdaptOrch PR Guard](https://github.com/dmae97/adaptorch-action) warns when source changes without tests, or when test files shrink next to added or edited source lines. It runs on your runner without an API key. From v1.3.0 it can run the gate too.
- Hosted multi-step runs: [AdaptOrch MCP](https://github.com/dmae97/Adaptorch-MCP), with plugins for Claude Code, Kimi Code and Grok Build. The Free plan covers 30 hosted runs a month and needs no credit card. [Current plans](https://adaptorch.com/pricing.txt)
- Integration & verification guides: [Claude Code](https://adaptorch.com/integrations/claude-code/) · [Grok Build (formerly Cursor)](https://adaptorch.com/integrations/cursor/) · [Codex](https://adaptorch.com/integrations/codex/) · [Verify AI Code](https://adaptorch.com/verify-ai-generated-code/) · [Agent Run Record](https://adaptorch.com/agent-run-record/) · [Demo](https://adaptorch.com/demo/)
- Tool comparisons: [AI PR review tools](https://adaptorch.com/compare/ai-pr-review-tools/) · [AdaptOrch vs Claude Code Review](https://adaptorch.com/compare/adaptorch-vs-claude-code-review/) · [vs CodeRabbit](https://adaptorch.com/compare/adaptorch-vs-coderabbit/) · [vs Copilot](https://adaptorch.com/compare/adaptorch-vs-copilot-code-review/)
- Agent-ready Markdown: `Accept: text/markdown` on `adaptorch.com` · [llms.txt](https://adaptorch.com/llms.txt) · [ai-catalog.json](https://adaptorch.com/.well-known/ai-catalog.json)

<details>
<summary><strong>More systems</strong></summary>

| Repository | Stack |
| --- | --- |
| [gamedev-all-in-one-mcp](https://github.com/dmae97/gamedev-all-in-one-mcp) | TypeScript |
| [roblex-studio-mcp-server](https://github.com/dmae97/roblex-studio-mcp-server) | TypeScript |
| [pi-extension-doctor](https://github.com/dmae97/pi-extension-doctor) | JavaScript |
| [lasercam-pro-ui-modernization](https://github.com/dmae97/lasercam-pro-ui-modernization) | Python |
| [HWP_HWPX_AI](https://github.com/dmae97/HWP_HWPX_AI) | Python |

[All repositories](https://github.com/dmae97?tab=repositories)

</details>

## Research

| Work | Venue | Links |
| --- | --- | --- |
| **AdaptOrch: Task-Adaptive Multi-Agent Orchestration in the Era of LLM Performance Convergence** | arXiv preprint, 2026 | [arXiv](https://arxiv.org/abs/2602.16873) / [DOI](https://doi.org/10.48550/arXiv.2602.16873) / [Project](https://adaptorch.com/research/) |
| **Cognitive State Engineering: A Neuro Computational Control Framework for Language Model Reasoning** | TechRxiv, 2025 | [DOI](https://doi.org/10.36227/techrxiv.175393512.21951930/v1) |
| **CoCo (Cognitive-Continuum) Theory: An Integrated Framework for the Physical Persistence of Emotional Memory from a Thermodynamic Information Theoretic Perspective** | Zenodo, 2025 | [DOI](https://doi.org/10.5281/zenodo.15789884) |
| **Shifting from Anthropocenrism to AI-Centric Philosophy Deconstructing Nihilism** | Preprint, 2025 | [ORCID](https://orcid.org/0009-0006-2879-9514) |

Full record: [ORCID](https://orcid.org/0009-0006-2879-9514) / [Google Scholar](https://scholar.google.com/citations?user=3QymgisAAAAJ)

## GitHub telemetry

<p align="center">
  <img width="49%" src="https://github-readme-stats.vercel.app/api?username=dmae97&amp;show_icons=true&amp;include_all_commits=true&amp;theme=tokyonight&amp;hide_border=true&amp;rank_icon=github&amp;custom_title=GitHub%20Stats" alt="GitHub stats">
  <img width="49%" src="https://github-readme-stats.vercel.app/api/top-langs/?username=dmae97&amp;layout=compact&amp;langs_count=8&amp;theme=tokyonight&amp;hide_border=true&amp;card_width=455" alt="Top languages">
</p>

<p align="center">
  <img width="100%" src="https://streak-stats.demolab.com?user=dmae97&amp;theme=tokyonight&amp;hide_border=true&amp;date_format=j%20M%5B%20Y%5D&amp;card_width=860" alt="GitHub streak">
</p>

<p align="center">
  <img width="100%" src="https://github-profile-summary-cards.vercel.app/api/cards/profile-details?username=dmae97&amp;theme=tokyonight" alt="Profile details">
</p>

<p align="center">
  <img width="49%" src="https://github-profile-summary-cards.vercel.app/api/cards/most-commit-language?username=dmae97&amp;theme=tokyonight" alt="Most commit language">
  <img width="49%" src="https://github-profile-summary-cards.vercel.app/api/cards/productive-time?username=dmae97&amp;theme=tokyonight&amp;utcOffset=9" alt="Productive time">
</p>

<p align="center">
  <img width="100%" src="https://ghchart.rshah.org/6d28d9/dmae97" alt="GitHub contribution chart">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/output/github-contribution-grid-snake-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/output/github-contribution-grid-snake.svg">
    <img width="100%" alt="Contribution snake" src="https://raw.githubusercontent.com/dmae97/dmae97/output/github-contribution-grid-snake.svg">
  </picture>
</p>

## Lab notes

- DAG topology routing, cycle detection, and bounded parallel execution
- Reasoning-content handling across Kimi, Z.ai, and DeepSeek
- Tool-use evaluation loops, replayable evidence, and regression testing
- Telegram gateways, hooks, and proactive agent scheduling
- Crawling escalation: curl_cffi, crawl4ai, scrapling, browser-use

## Connect

<p align="center">
  <a href="https://github.com/dmae97"><img src="https://img.shields.io/badge/GitHub-dmae97-181717?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="GitHub"></a>
  <a href="https://orcid.org/0009-0006-2879-9514"><img src="https://img.shields.io/badge/ORCID-0009--0006--2879--9514-a6ce39?style=for-the-badge&amp;logo=orcid&amp;logoColor=white" alt="ORCID"></a>
  <a href="https://scholar.google.com/citations?user=3QymgisAAAAJ"><img src="https://img.shields.io/badge/Google%20Scholar-3QymgisAAAAJ-4285F4?style=for-the-badge&amp;logo=googlescholar&amp;logoColor=white" alt="Google Scholar"></a>
  <a href="https://arxiv.org/abs/2602.16873"><img src="https://img.shields.io/badge/arXiv-2602.16873-b31b1b?style=for-the-badge&amp;logo=arxiv&amp;logoColor=white" alt="arXiv"></a>
  <a href="https://adaptorch.com"><img src="https://img.shields.io/badge/AdaptOrch-adaptorch.com-0891b2?style=for-the-badge" alt="AdaptOrch"></a>
  <a href="https://www.npmjs.com/package/open-multi-agent-kit"><img src="https://img.shields.io/badge/npm-open--multi--agent--kit-CB3837?style=for-the-badge&amp;logo=npm&amp;logoColor=white" alt="npm"></a>
</p>

<p align="center">
  <img src="https://quotes-github-readme.vercel.app/api?type=horizontal&amp;theme=tokyonight" alt="Dev quote">
</p>

<p align="center">
  <sub>Building in public. Issues and PRs are welcome on <a href="https://github.com/dmae97/omk">OMK</a>.</sub>
</p>
