<p>
<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/main/assets/hero-dark.png">
  <source media="(prefers-reduced-motion: reduce)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/main/assets/hero-light.png">
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/main/assets/hero-dark.webp">
  <img src="https://raw.githubusercontent.com/dmae97/dmae97/main/assets/hero-light.webp" width="100%" alt="Geun-bin Yu, CTO at Classicmate. Execution infrastructure for multi-agent systems.">
</picture>
</p>

CTO at **Classicmate**. I build execution infrastructure for multi-agent systems and local post-training pipelines for small language models.

[Systems](#systems) · [Try it](#try-it) · [Research](#research) · [Telemetry](#telemetry) · [3D model](#3d-model) · [Links](#links)

<p><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/pipeline-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/pipeline-light.svg" width="100%" alt="A run: intent, route, parallel agents, merge, verify, receipt. A failed check goes back to routing."></picture></p>

### Systems

<p>
<a href="https://github.com/dmae97/omk"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-omk-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-omk-light.svg" width="49%" alt="OMK"></picture></a>
<a href="https://github.com/dmae97/Adaptorch-MCP"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-adaptorch-mcp-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-adaptorch-mcp-light.svg" width="49%" alt="AdaptOrch MCP"></picture></a>
<a href="https://github.com/dmae97/omk-crawling"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-omk-crawling-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-omk-crawling-light.svg" width="49%" alt="omk-crawling"></picture></a>
<a href="https://github.com/dmae97/roblox-studio-mcp-server-updated"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-roblox-studio-mcp-server-updated-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/repo-roblox-studio-mcp-server-updated-light.svg" width="49%" alt="Roblox Studio MCP"></picture></a>
</p>

**[AdaptOrch](https://adaptorch.com)**<br>
Multi-agent orchestration over MCP. Routes a task DAG to a parallel, sequential, hierarchical or hybrid topology and records an execution receipt. Host-orchestrated runs use the model already configured in the client. [MCP server and SDK](https://github.com/dmae97/Adaptorch-MCP) · [GitHub Action](https://github.com/dmae97/adaptorch-action)

**[OMK, Open Multi-Agent Kit](https://github.com/dmae97/omk)**<br>
CLI harness for coding agents, MIT. A hard fork of [Pi](https://github.com/badlogic/pi-mono) that adds an OS sandbox for built-in Bash, locked test verification gates and git worktree isolation.

**Small-model post-training**<br>
Iterative synthetic-data generation and post-training on 4B-class base models under local compute limits. Experimental, with no public weights or benchmarks yet.

<details>
<summary><b>Technical focus</b></summary>
<br>

**Agent infrastructure**<br>
Model Context Protocol, DAG scheduling, execution sandboxing, verification harnesses

**Local ML systems**<br>
4B-class post-training, synthetic trajectory filtering, training and inference on ROCm and WSL2

</details>

### Try it

**OMK** needs Node.js 22.19 or newer. The first run opens `/login`.

```bash
npm install -g open-multi-agent-kit --ignore-scripts
cd your-project
omk
```

**AdaptOrch for Claude Code** needs [`uv`](https://docs.astral.sh/uv/) and an [AdaptOrch account](https://adaptorch.com/app/signup).

```bash
claude plugin marketplace add dmae97/Adaptorch-MCP
claude plugin install adaptorch@adaptorch
```

### Research

| Work | Venue | Links |
| --- | --- | --- |
| **AdaptOrch: Task-Adaptive Multi-Agent Orchestration in the Era of LLM Performance Convergence** | arXiv preprint, 2026 | [arXiv](https://arxiv.org/abs/2602.16873) / [DOI](https://doi.org/10.48550/arXiv.2602.16873) / [Project](https://adaptorch.com/research/) |

<details>
<summary><b>Earlier preprints</b></summary>
<br>

| Work | Venue | Links |
| --- | --- | --- |
| **Cognitive State Engineering: A Neuro Computational Control Framework for Language Model Reasoning** | TechRxiv, 2025 | [DOI](https://doi.org/10.36227/techrxiv.175393512.21951930/v1) |
| **CoCo (Cognitive-Continuum) Theory: An Integrated Framework for the Physical Persistence of Emotional Memory from a Thermodynamic Information Theoretic Perspective** | Zenodo, 2025 | [DOI](https://doi.org/10.5281/zenodo.15789884) |
| **Shifting from Anthropocenrism to AI-Centric Philosophy Deconstructing Nihilism** | Preprint, 2025 | [ORCID](https://orcid.org/0009-0006-2879-9514) |

</details>

### Telemetry

<p><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/skyline-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/skyline-light.svg" width="100%" alt="Contributions in the last 12 months as a 3D skyline"></picture></p>
<p><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dmae97/dmae97/cards/telemetry-dark.svg"><img src="https://raw.githubusercontent.com/dmae97/dmae97/cards/telemetry-light.svg" width="100%" alt="Public repository totals and languages by code size"></picture></p>

Redrawn daily by [a small Rust program](cards/src/main.rs) in this repository. [Open the skyline in 3D](https://github.com/dmae97/dmae97/blob/cards/skyline.stl).

### 3D model

Drag to rotate, scroll to zoom.

```stl
solid dial
facet normal -0.09 1 0
outer loop
vertex 0 3.3 0
vertex -0.57 3.25 0
vertex -0.57 3.25 0.3
endloop
endfacet
facet normal -0.09 1 0
outer loop
vertex 0 3.3 0
vertex -0.57 3.25 0.3
vertex 0 3.3 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -0.57 3.25 0
vertex 0 3.3 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 0 3.3 0.3
vertex -0.57 3.25 0.3
endloop
endfacet
facet normal -0.26 0.97 0
outer loop
vertex -0.57 3.25 0
vertex -1.13 3.1 0
vertex -1.13 3.1 0.3
endloop
endfacet
facet normal -0.26 0.97 0
outer loop
vertex -0.57 3.25 0
vertex -1.13 3.1 0.3
vertex -0.57 3.25 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -1.13 3.1 0
vertex -0.57 3.25 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -0.57 3.25 0.3
vertex -1.13 3.1 0.3
endloop
endfacet
facet normal -0.42 0.91 0
outer loop
vertex -1.13 3.1 0
vertex -1.65 2.86 0
vertex -1.65 2.86 0.3
endloop
endfacet
facet normal -0.42 0.91 0
outer loop
vertex -1.13 3.1 0
vertex -1.65 2.86 0.3
vertex -1.13 3.1 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -1.65 2.86 0
vertex -1.13 3.1 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -1.13 3.1 0.3
vertex -1.65 2.86 0.3
endloop
endfacet
facet normal -0.57 0.82 0
outer loop
vertex -1.65 2.86 0
vertex -2.12 2.53 0
vertex -2.12 2.53 0.3
endloop
endfacet
facet normal -0.57 0.82 0
outer loop
vertex -1.65 2.86 0
vertex -2.12 2.53 0.3
vertex -1.65 2.86 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -2.12 2.53 0
vertex -1.65 2.86 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -1.65 2.86 0.3
vertex -2.12 2.53 0.3
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex -2.12 2.53 0
vertex -2.53 2.12 0
vertex -2.53 2.12 0.3
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex -2.12 2.53 0
vertex -2.53 2.12 0.3
vertex -2.12 2.53 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -2.53 2.12 0
vertex -2.12 2.53 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -2.12 2.53 0.3
vertex -2.53 2.12 0.3
endloop
endfacet
facet normal -0.82 0.57 0
outer loop
vertex -2.53 2.12 0
vertex -2.86 1.65 0
vertex -2.86 1.65 0.3
endloop
endfacet
facet normal -0.82 0.57 0
outer loop
vertex -2.53 2.12 0
vertex -2.86 1.65 0.3
vertex -2.53 2.12 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -2.86 1.65 0
vertex -2.53 2.12 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -2.53 2.12 0.3
vertex -2.86 1.65 0.3
endloop
endfacet
facet normal -0.91 0.42 0
outer loop
vertex -2.86 1.65 0
vertex -3.1 1.13 0
vertex -3.1 1.13 0.3
endloop
endfacet
facet normal -0.91 0.42 0
outer loop
vertex -2.86 1.65 0
vertex -3.1 1.13 0.3
vertex -2.86 1.65 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -3.1 1.13 0
vertex -2.86 1.65 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -2.86 1.65 0.3
vertex -3.1 1.13 0.3
endloop
endfacet
facet normal -0.97 0.26 0
outer loop
vertex -3.1 1.13 0
vertex -3.25 0.57 0
vertex -3.25 0.57 0.3
endloop
endfacet
facet normal -0.97 0.26 0
outer loop
vertex -3.1 1.13 0
vertex -3.25 0.57 0.3
vertex -3.1 1.13 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -3.25 0.57 0
vertex -3.1 1.13 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -3.1 1.13 0.3
vertex -3.25 0.57 0.3
endloop
endfacet
facet normal -1 0.09 0
outer loop
vertex -3.25 0.57 0
vertex -3.3 0 0
vertex -3.3 0 0.3
endloop
endfacet
facet normal -1 0.09 0
outer loop
vertex -3.25 0.57 0
vertex -3.3 0 0.3
vertex -3.25 0.57 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -3.3 0 0
vertex -3.25 0.57 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -3.25 0.57 0.3
vertex -3.3 0 0.3
endloop
endfacet
facet normal -1 -0.09 0
outer loop
vertex -3.3 0 0
vertex -3.25 -0.57 0
vertex -3.25 -0.57 0.3
endloop
endfacet
facet normal -1 -0.09 0
outer loop
vertex -3.3 0 0
vertex -3.25 -0.57 0.3
vertex -3.3 0 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -3.25 -0.57 0
vertex -3.3 0 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -3.3 0 0.3
vertex -3.25 -0.57 0.3
endloop
endfacet
facet normal -0.97 -0.26 0
outer loop
vertex -3.25 -0.57 0
vertex -3.1 -1.13 0
vertex -3.1 -1.13 0.3
endloop
endfacet
facet normal -0.97 -0.26 0
outer loop
vertex -3.25 -0.57 0
vertex -3.1 -1.13 0.3
vertex -3.25 -0.57 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -3.1 -1.13 0
vertex -3.25 -0.57 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -3.25 -0.57 0.3
vertex -3.1 -1.13 0.3
endloop
endfacet
facet normal -0.91 -0.42 0
outer loop
vertex -3.1 -1.13 0
vertex -2.86 -1.65 0
vertex -2.86 -1.65 0.3
endloop
endfacet
facet normal -0.91 -0.42 0
outer loop
vertex -3.1 -1.13 0
vertex -2.86 -1.65 0.3
vertex -3.1 -1.13 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -2.86 -1.65 0
vertex -3.1 -1.13 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -3.1 -1.13 0.3
vertex -2.86 -1.65 0.3
endloop
endfacet
facet normal -0.82 -0.57 0
outer loop
vertex -2.86 -1.65 0
vertex -2.53 -2.12 0
vertex -2.53 -2.12 0.3
endloop
endfacet
facet normal -0.82 -0.57 0
outer loop
vertex -2.86 -1.65 0
vertex -2.53 -2.12 0.3
vertex -2.86 -1.65 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -2.53 -2.12 0
vertex -2.86 -1.65 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -2.86 -1.65 0.3
vertex -2.53 -2.12 0.3
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -2.53 -2.12 0
vertex -2.12 -2.53 0
vertex -2.12 -2.53 0.3
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -2.53 -2.12 0
vertex -2.12 -2.53 0.3
vertex -2.53 -2.12 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -2.12 -2.53 0
vertex -2.53 -2.12 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -2.53 -2.12 0.3
vertex -2.12 -2.53 0.3
endloop
endfacet
facet normal -0.57 -0.82 0
outer loop
vertex -2.12 -2.53 0
vertex -1.65 -2.86 0
vertex -1.65 -2.86 0.3
endloop
endfacet
facet normal -0.57 -0.82 0
outer loop
vertex -2.12 -2.53 0
vertex -1.65 -2.86 0.3
vertex -2.12 -2.53 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -1.65 -2.86 0
vertex -2.12 -2.53 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -2.12 -2.53 0.3
vertex -1.65 -2.86 0.3
endloop
endfacet
facet normal -0.42 -0.91 0
outer loop
vertex -1.65 -2.86 0
vertex -1.13 -3.1 0
vertex -1.13 -3.1 0.3
endloop
endfacet
facet normal -0.42 -0.91 0
outer loop
vertex -1.65 -2.86 0
vertex -1.13 -3.1 0.3
vertex -1.65 -2.86 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -1.13 -3.1 0
vertex -1.65 -2.86 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -1.65 -2.86 0.3
vertex -1.13 -3.1 0.3
endloop
endfacet
facet normal -0.26 -0.97 0
outer loop
vertex -1.13 -3.1 0
vertex -0.57 -3.25 0
vertex -0.57 -3.25 0.3
endloop
endfacet
facet normal -0.26 -0.97 0
outer loop
vertex -1.13 -3.1 0
vertex -0.57 -3.25 0.3
vertex -1.13 -3.1 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex -0.57 -3.25 0
vertex -1.13 -3.1 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -1.13 -3.1 0.3
vertex -0.57 -3.25 0.3
endloop
endfacet
facet normal -0.09 -1 0
outer loop
vertex -0.57 -3.25 0
vertex 0 -3.3 0
vertex 0 -3.3 0.3
endloop
endfacet
facet normal -0.09 -1 0
outer loop
vertex -0.57 -3.25 0
vertex 0 -3.3 0.3
vertex -0.57 -3.25 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 0 -3.3 0
vertex -0.57 -3.25 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex -0.57 -3.25 0.3
vertex 0 -3.3 0.3
endloop
endfacet
facet normal 0.09 -1 0
outer loop
vertex 0 -3.3 0
vertex 0.57 -3.25 0
vertex 0.57 -3.25 0.3
endloop
endfacet
facet normal 0.09 -1 0
outer loop
vertex 0 -3.3 0
vertex 0.57 -3.25 0.3
vertex 0 -3.3 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 0.57 -3.25 0
vertex 0 -3.3 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 0 -3.3 0.3
vertex 0.57 -3.25 0.3
endloop
endfacet
facet normal 0.26 -0.97 0
outer loop
vertex 0.57 -3.25 0
vertex 1.13 -3.1 0
vertex 1.13 -3.1 0.3
endloop
endfacet
facet normal 0.26 -0.97 0
outer loop
vertex 0.57 -3.25 0
vertex 1.13 -3.1 0.3
vertex 0.57 -3.25 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 1.13 -3.1 0
vertex 0.57 -3.25 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 0.57 -3.25 0.3
vertex 1.13 -3.1 0.3
endloop
endfacet
facet normal 0.42 -0.91 0
outer loop
vertex 1.13 -3.1 0
vertex 1.65 -2.86 0
vertex 1.65 -2.86 0.3
endloop
endfacet
facet normal 0.42 -0.91 0
outer loop
vertex 1.13 -3.1 0
vertex 1.65 -2.86 0.3
vertex 1.13 -3.1 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 1.65 -2.86 0
vertex 1.13 -3.1 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 1.13 -3.1 0.3
vertex 1.65 -2.86 0.3
endloop
endfacet
facet normal 0.57 -0.82 0
outer loop
vertex 1.65 -2.86 0
vertex 2.12 -2.53 0
vertex 2.12 -2.53 0.3
endloop
endfacet
facet normal 0.57 -0.82 0
outer loop
vertex 1.65 -2.86 0
vertex 2.12 -2.53 0.3
vertex 1.65 -2.86 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 2.12 -2.53 0
vertex 1.65 -2.86 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 1.65 -2.86 0.3
vertex 2.12 -2.53 0.3
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 2.12 -2.53 0
vertex 2.53 -2.12 0
vertex 2.53 -2.12 0.3
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 2.12 -2.53 0
vertex 2.53 -2.12 0.3
vertex 2.12 -2.53 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 2.53 -2.12 0
vertex 2.12 -2.53 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 2.12 -2.53 0.3
vertex 2.53 -2.12 0.3
endloop
endfacet
facet normal 0.82 -0.57 0
outer loop
vertex 2.53 -2.12 0
vertex 2.86 -1.65 0
vertex 2.86 -1.65 0.3
endloop
endfacet
facet normal 0.82 -0.57 0
outer loop
vertex 2.53 -2.12 0
vertex 2.86 -1.65 0.3
vertex 2.53 -2.12 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 2.86 -1.65 0
vertex 2.53 -2.12 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 2.53 -2.12 0.3
vertex 2.86 -1.65 0.3
endloop
endfacet
facet normal 0.91 -0.42 0
outer loop
vertex 2.86 -1.65 0
vertex 3.1 -1.13 0
vertex 3.1 -1.13 0.3
endloop
endfacet
facet normal 0.91 -0.42 0
outer loop
vertex 2.86 -1.65 0
vertex 3.1 -1.13 0.3
vertex 2.86 -1.65 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 3.1 -1.13 0
vertex 2.86 -1.65 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 2.86 -1.65 0.3
vertex 3.1 -1.13 0.3
endloop
endfacet
facet normal 0.97 -0.26 0
outer loop
vertex 3.1 -1.13 0
vertex 3.25 -0.57 0
vertex 3.25 -0.57 0.3
endloop
endfacet
facet normal 0.97 -0.26 0
outer loop
vertex 3.1 -1.13 0
vertex 3.25 -0.57 0.3
vertex 3.1 -1.13 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 3.25 -0.57 0
vertex 3.1 -1.13 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 3.1 -1.13 0.3
vertex 3.25 -0.57 0.3
endloop
endfacet
facet normal 1 -0.09 0
outer loop
vertex 3.25 -0.57 0
vertex 3.3 0 0
vertex 3.3 0 0.3
endloop
endfacet
facet normal 1 -0.09 0
outer loop
vertex 3.25 -0.57 0
vertex 3.3 0 0.3
vertex 3.25 -0.57 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 3.3 0 0
vertex 3.25 -0.57 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 3.25 -0.57 0.3
vertex 3.3 0 0.3
endloop
endfacet
facet normal 1 0.09 0
outer loop
vertex 3.3 0 0
vertex 3.25 0.57 0
vertex 3.25 0.57 0.3
endloop
endfacet
facet normal 1 0.09 0
outer loop
vertex 3.3 0 0
vertex 3.25 0.57 0.3
vertex 3.3 0 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 3.25 0.57 0
vertex 3.3 0 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 3.3 0 0.3
vertex 3.25 0.57 0.3
endloop
endfacet
facet normal 0.97 0.26 0
outer loop
vertex 3.25 0.57 0
vertex 3.1 1.13 0
vertex 3.1 1.13 0.3
endloop
endfacet
facet normal 0.97 0.26 0
outer loop
vertex 3.25 0.57 0
vertex 3.1 1.13 0.3
vertex 3.25 0.57 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 3.1 1.13 0
vertex 3.25 0.57 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 3.25 0.57 0.3
vertex 3.1 1.13 0.3
endloop
endfacet
facet normal 0.91 0.42 0
outer loop
vertex 3.1 1.13 0
vertex 2.86 1.65 0
vertex 2.86 1.65 0.3
endloop
endfacet
facet normal 0.91 0.42 0
outer loop
vertex 3.1 1.13 0
vertex 2.86 1.65 0.3
vertex 3.1 1.13 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 2.86 1.65 0
vertex 3.1 1.13 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 3.1 1.13 0.3
vertex 2.86 1.65 0.3
endloop
endfacet
facet normal 0.82 0.57 0
outer loop
vertex 2.86 1.65 0
vertex 2.53 2.12 0
vertex 2.53 2.12 0.3
endloop
endfacet
facet normal 0.82 0.57 0
outer loop
vertex 2.86 1.65 0
vertex 2.53 2.12 0.3
vertex 2.86 1.65 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 2.53 2.12 0
vertex 2.86 1.65 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 2.86 1.65 0.3
vertex 2.53 2.12 0.3
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 2.53 2.12 0
vertex 2.12 2.53 0
vertex 2.12 2.53 0.3
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 2.53 2.12 0
vertex 2.12 2.53 0.3
vertex 2.53 2.12 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 2.12 2.53 0
vertex 2.53 2.12 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 2.53 2.12 0.3
vertex 2.12 2.53 0.3
endloop
endfacet
facet normal 0.57 0.82 0
outer loop
vertex 2.12 2.53 0
vertex 1.65 2.86 0
vertex 1.65 2.86 0.3
endloop
endfacet
facet normal 0.57 0.82 0
outer loop
vertex 2.12 2.53 0
vertex 1.65 2.86 0.3
vertex 2.12 2.53 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 1.65 2.86 0
vertex 2.12 2.53 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 2.12 2.53 0.3
vertex 1.65 2.86 0.3
endloop
endfacet
facet normal 0.42 0.91 0
outer loop
vertex 1.65 2.86 0
vertex 1.13 3.1 0
vertex 1.13 3.1 0.3
endloop
endfacet
facet normal 0.42 0.91 0
outer loop
vertex 1.65 2.86 0
vertex 1.13 3.1 0.3
vertex 1.65 2.86 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 1.13 3.1 0
vertex 1.65 2.86 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 1.65 2.86 0.3
vertex 1.13 3.1 0.3
endloop
endfacet
facet normal 0.26 0.97 0
outer loop
vertex 1.13 3.1 0
vertex 0.57 3.25 0
vertex 0.57 3.25 0.3
endloop
endfacet
facet normal 0.26 0.97 0
outer loop
vertex 1.13 3.1 0
vertex 0.57 3.25 0.3
vertex 1.13 3.1 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 0.57 3.25 0
vertex 1.13 3.1 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 1.13 3.1 0.3
vertex 0.57 3.25 0.3
endloop
endfacet
facet normal 0.09 1 0
outer loop
vertex 0.57 3.25 0
vertex 0 3.3 0
vertex 0 3.3 0.3
endloop
endfacet
facet normal 0.09 1 0
outer loop
vertex 0.57 3.25 0
vertex 0 3.3 0.3
vertex 0.57 3.25 0.3
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0
vertex 0 3.3 0
vertex 0.57 3.25 0
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.3
vertex 0.57 3.25 0.3
vertex 0 3.3 0.3
endloop
endfacet
facet normal -0.2 0.98 0
outer loop
vertex 0 0.62 0.28
vertex -0.24 0.57 0.28
vertex -0.24 0.57 0.44
endloop
endfacet
facet normal -0.2 0.98 0
outer loop
vertex 0 0.62 0.28
vertex -0.24 0.57 0.44
vertex 0 0.62 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.24 0.57 0.28
vertex 0 0.62 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0 0.62 0.44
vertex -0.24 0.57 0.44
endloop
endfacet
facet normal -0.56 0.83 0
outer loop
vertex -0.24 0.57 0.28
vertex -0.44 0.44 0.28
vertex -0.44 0.44 0.44
endloop
endfacet
facet normal -0.56 0.83 0
outer loop
vertex -0.24 0.57 0.28
vertex -0.44 0.44 0.44
vertex -0.24 0.57 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.44 0.44 0.28
vertex -0.24 0.57 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.24 0.57 0.44
vertex -0.44 0.44 0.44
endloop
endfacet
facet normal -0.83 0.56 0
outer loop
vertex -0.44 0.44 0.28
vertex -0.57 0.24 0.28
vertex -0.57 0.24 0.44
endloop
endfacet
facet normal -0.83 0.56 0
outer loop
vertex -0.44 0.44 0.28
vertex -0.57 0.24 0.44
vertex -0.44 0.44 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.57 0.24 0.28
vertex -0.44 0.44 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.44 0.44 0.44
vertex -0.57 0.24 0.44
endloop
endfacet
facet normal -0.98 0.2 0
outer loop
vertex -0.57 0.24 0.28
vertex -0.62 0 0.28
vertex -0.62 0 0.44
endloop
endfacet
facet normal -0.98 0.2 0
outer loop
vertex -0.57 0.24 0.28
vertex -0.62 0 0.44
vertex -0.57 0.24 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.62 0 0.28
vertex -0.57 0.24 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.57 0.24 0.44
vertex -0.62 0 0.44
endloop
endfacet
facet normal -0.98 -0.2 0
outer loop
vertex -0.62 0 0.28
vertex -0.57 -0.24 0.28
vertex -0.57 -0.24 0.44
endloop
endfacet
facet normal -0.98 -0.2 0
outer loop
vertex -0.62 0 0.28
vertex -0.57 -0.24 0.44
vertex -0.62 0 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.57 -0.24 0.28
vertex -0.62 0 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.62 0 0.44
vertex -0.57 -0.24 0.44
endloop
endfacet
facet normal -0.83 -0.56 0
outer loop
vertex -0.57 -0.24 0.28
vertex -0.44 -0.44 0.28
vertex -0.44 -0.44 0.44
endloop
endfacet
facet normal -0.83 -0.56 0
outer loop
vertex -0.57 -0.24 0.28
vertex -0.44 -0.44 0.44
vertex -0.57 -0.24 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.44 -0.44 0.28
vertex -0.57 -0.24 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.57 -0.24 0.44
vertex -0.44 -0.44 0.44
endloop
endfacet
facet normal -0.56 -0.83 0
outer loop
vertex -0.44 -0.44 0.28
vertex -0.24 -0.57 0.28
vertex -0.24 -0.57 0.44
endloop
endfacet
facet normal -0.56 -0.83 0
outer loop
vertex -0.44 -0.44 0.28
vertex -0.24 -0.57 0.44
vertex -0.44 -0.44 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex -0.24 -0.57 0.28
vertex -0.44 -0.44 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.44 -0.44 0.44
vertex -0.24 -0.57 0.44
endloop
endfacet
facet normal -0.2 -0.98 0
outer loop
vertex -0.24 -0.57 0.28
vertex 0 -0.62 0.28
vertex 0 -0.62 0.44
endloop
endfacet
facet normal -0.2 -0.98 0
outer loop
vertex -0.24 -0.57 0.28
vertex 0 -0.62 0.44
vertex -0.24 -0.57 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0 -0.62 0.28
vertex -0.24 -0.57 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex -0.24 -0.57 0.44
vertex 0 -0.62 0.44
endloop
endfacet
facet normal 0.2 -0.98 0
outer loop
vertex 0 -0.62 0.28
vertex 0.24 -0.57 0.28
vertex 0.24 -0.57 0.44
endloop
endfacet
facet normal 0.2 -0.98 0
outer loop
vertex 0 -0.62 0.28
vertex 0.24 -0.57 0.44
vertex 0 -0.62 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.24 -0.57 0.28
vertex 0 -0.62 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0 -0.62 0.44
vertex 0.24 -0.57 0.44
endloop
endfacet
facet normal 0.56 -0.83 0
outer loop
vertex 0.24 -0.57 0.28
vertex 0.44 -0.44 0.28
vertex 0.44 -0.44 0.44
endloop
endfacet
facet normal 0.56 -0.83 0
outer loop
vertex 0.24 -0.57 0.28
vertex 0.44 -0.44 0.44
vertex 0.24 -0.57 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.44 -0.44 0.28
vertex 0.24 -0.57 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.24 -0.57 0.44
vertex 0.44 -0.44 0.44
endloop
endfacet
facet normal 0.83 -0.56 0
outer loop
vertex 0.44 -0.44 0.28
vertex 0.57 -0.24 0.28
vertex 0.57 -0.24 0.44
endloop
endfacet
facet normal 0.83 -0.56 0
outer loop
vertex 0.44 -0.44 0.28
vertex 0.57 -0.24 0.44
vertex 0.44 -0.44 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.57 -0.24 0.28
vertex 0.44 -0.44 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.44 -0.44 0.44
vertex 0.57 -0.24 0.44
endloop
endfacet
facet normal 0.98 -0.2 0
outer loop
vertex 0.57 -0.24 0.28
vertex 0.62 0 0.28
vertex 0.62 0 0.44
endloop
endfacet
facet normal 0.98 -0.2 0
outer loop
vertex 0.57 -0.24 0.28
vertex 0.62 0 0.44
vertex 0.57 -0.24 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.62 0 0.28
vertex 0.57 -0.24 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.57 -0.24 0.44
vertex 0.62 0 0.44
endloop
endfacet
facet normal 0.98 0.2 0
outer loop
vertex 0.62 0 0.28
vertex 0.57 0.24 0.28
vertex 0.57 0.24 0.44
endloop
endfacet
facet normal 0.98 0.2 0
outer loop
vertex 0.62 0 0.28
vertex 0.57 0.24 0.44
vertex 0.62 0 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.57 0.24 0.28
vertex 0.62 0 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.62 0 0.44
vertex 0.57 0.24 0.44
endloop
endfacet
facet normal 0.83 0.56 0
outer loop
vertex 0.57 0.24 0.28
vertex 0.44 0.44 0.28
vertex 0.44 0.44 0.44
endloop
endfacet
facet normal 0.83 0.56 0
outer loop
vertex 0.57 0.24 0.28
vertex 0.44 0.44 0.44
vertex 0.57 0.24 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.44 0.44 0.28
vertex 0.57 0.24 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.57 0.24 0.44
vertex 0.44 0.44 0.44
endloop
endfacet
facet normal 0.56 0.83 0
outer loop
vertex 0.44 0.44 0.28
vertex 0.24 0.57 0.28
vertex 0.24 0.57 0.44
endloop
endfacet
facet normal 0.56 0.83 0
outer loop
vertex 0.44 0.44 0.28
vertex 0.24 0.57 0.44
vertex 0.44 0.44 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0.24 0.57 0.28
vertex 0.44 0.44 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.44 0.44 0.44
vertex 0.24 0.57 0.44
endloop
endfacet
facet normal 0.2 0.98 0
outer loop
vertex 0.24 0.57 0.28
vertex 0 0.62 0.28
vertex 0 0.62 0.44
endloop
endfacet
facet normal 0.2 0.98 0
outer loop
vertex 0.24 0.57 0.28
vertex 0 0.62 0.44
vertex 0.24 0.57 0.44
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 0 0.28
vertex 0 0.62 0.28
vertex 0.24 0.57 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 0 0.44
vertex 0.24 0.57 0.44
vertex 0 0.62 0.44
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex 0 0 1.08
vertex 0.25 0 0.97
vertex 0.18 0.18 0.97
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex 0 0 1.08
vertex 0.18 0.18 0.97
vertex 0 0.25 0.97
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex 0 0 1.08
vertex 0 0.25 0.97
vertex -0.18 0.18 0.97
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex 0 0 1.08
vertex -0.18 0.18 0.97
vertex -0.25 0 0.97
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex 0 0 1.08
vertex -0.25 0 0.97
vertex -0.18 -0.18 0.97
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex 0 0 1.08
vertex -0.18 -0.18 0.97
vertex 0 -0.25 0.97
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex 0 0 1.08
vertex 0 -0.25 0.97
vertex 0.18 -0.18 0.97
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex 0 0 1.08
vertex 0.18 -0.18 0.97
vertex 0.25 0 0.97
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 0.25 0 0.97
vertex 0.36 0 0.72
vertex 0.25 0.25 0.72
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 0.25 0 0.97
vertex 0.25 0.25 0.72
vertex 0.18 0.18 0.97
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 0.18 0.18 0.97
vertex 0.25 0.25 0.72
vertex 0 0.36 0.72
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 0.18 0.18 0.97
vertex 0 0.36 0.72
vertex 0 0.25 0.97
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 0 0.25 0.97
vertex 0 0.36 0.72
vertex -0.25 0.25 0.72
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 0 0.25 0.97
vertex -0.25 0.25 0.72
vertex -0.18 0.18 0.97
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -0.18 0.18 0.97
vertex -0.25 0.25 0.72
vertex -0.36 0 0.72
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -0.18 0.18 0.97
vertex -0.36 0 0.72
vertex -0.25 0 0.97
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -0.25 0 0.97
vertex -0.36 0 0.72
vertex -0.25 -0.25 0.72
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -0.25 0 0.97
vertex -0.25 -0.25 0.72
vertex -0.18 -0.18 0.97
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -0.18 -0.18 0.97
vertex -0.25 -0.25 0.72
vertex 0 -0.36 0.72
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -0.18 -0.18 0.97
vertex 0 -0.36 0.72
vertex 0 -0.25 0.97
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 0 -0.25 0.97
vertex 0 -0.36 0.72
vertex 0.25 -0.25 0.72
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 0 -0.25 0.97
vertex 0.25 -0.25 0.72
vertex 0.18 -0.18 0.97
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 0.18 -0.18 0.97
vertex 0.25 -0.25 0.72
vertex 0.36 0 0.72
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 0.18 -0.18 0.97
vertex 0.36 0 0.72
vertex 0.25 0 0.97
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 0.36 0 0.72
vertex 0.25 0 0.47
vertex 0.18 0.18 0.47
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 0.36 0 0.72
vertex 0.18 0.18 0.47
vertex 0.25 0.25 0.72
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 0.25 0.25 0.72
vertex 0.18 0.18 0.47
vertex 0 0.25 0.47
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 0.25 0.25 0.72
vertex 0 0.25 0.47
vertex 0 0.36 0.72
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 0 0.36 0.72
vertex 0 0.25 0.47
vertex -0.18 0.18 0.47
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 0 0.36 0.72
vertex -0.18 0.18 0.47
vertex -0.25 0.25 0.72
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -0.25 0.25 0.72
vertex -0.18 0.18 0.47
vertex -0.25 0 0.47
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -0.25 0.25 0.72
vertex -0.25 0 0.47
vertex -0.36 0 0.72
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -0.36 0 0.72
vertex -0.25 0 0.47
vertex -0.18 -0.18 0.47
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -0.36 0 0.72
vertex -0.18 -0.18 0.47
vertex -0.25 -0.25 0.72
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -0.25 -0.25 0.72
vertex -0.18 -0.18 0.47
vertex 0 -0.25 0.47
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -0.25 -0.25 0.72
vertex 0 -0.25 0.47
vertex 0 -0.36 0.72
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 0 -0.36 0.72
vertex 0 -0.25 0.47
vertex 0.18 -0.18 0.47
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 0 -0.36 0.72
vertex 0.18 -0.18 0.47
vertex 0.25 -0.25 0.72
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 0.25 -0.25 0.72
vertex 0.18 -0.18 0.47
vertex 0.25 0 0.47
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 0.25 -0.25 0.72
vertex 0.25 0 0.47
vertex 0.36 0 0.72
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex 0.25 0 0.47
vertex 0 0 0.36
vertex 0.18 0.18 0.47
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex 0.18 0.18 0.47
vertex 0 0 0.36
vertex 0 0.25 0.47
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex 0 0.25 0.47
vertex 0 0 0.36
vertex -0.18 0.18 0.47
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex -0.18 0.18 0.47
vertex 0 0 0.36
vertex -0.25 0 0.47
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex -0.25 0 0.47
vertex 0 0 0.36
vertex -0.18 -0.18 0.47
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex -0.18 -0.18 0.47
vertex 0 0 0.36
vertex 0 -0.25 0.47
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex 0 -0.25 0.47
vertex 0 0 0.36
vertex 0.18 -0.18 0.47
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex 0.18 -0.18 0.47
vertex 0 0 0.36
vertex 0.25 0 0.47
endloop
endfacet
facet normal 0.71 0.28 -0.65
outer loop
vertex 0.05 0 0.72
vertex 0 0.02 0.67
vertex 0 1.97 1.5
endloop
endfacet
facet normal 0.71 0.28 -0.65
outer loop
vertex 0.05 0 0.72
vertex 0 1.97 1.5
vertex 0.05 1.95 1.55
endloop
endfacet
facet normal 0 -0.92 -0.39
outer loop
vertex 0 0 0.72
vertex 0 0.02 0.67
vertex 0.05 0 0.72
endloop
endfacet
facet normal 0 0.92 0.39
outer loop
vertex 0 1.95 1.55
vertex 0.05 1.95 1.55
vertex 0 1.97 1.5
endloop
endfacet
facet normal -0.71 0.28 -0.65
outer loop
vertex 0 0.02 0.67
vertex -0.05 0 0.72
vertex -0.05 1.95 1.55
endloop
endfacet
facet normal -0.71 0.28 -0.65
outer loop
vertex 0 0.02 0.67
vertex -0.05 1.95 1.55
vertex 0 1.97 1.5
endloop
endfacet
facet normal 0 -0.92 -0.39
outer loop
vertex 0 0 0.72
vertex -0.05 0 0.72
vertex 0 0.02 0.67
endloop
endfacet
facet normal 0 0.92 0.39
outer loop
vertex 0 1.95 1.55
vertex 0 1.97 1.5
vertex -0.05 1.95 1.55
endloop
endfacet
facet normal -0.71 -0.28 0.65
outer loop
vertex -0.05 0 0.72
vertex 0 -0.02 0.77
vertex 0 1.93 1.6
endloop
endfacet
facet normal -0.71 -0.28 0.65
outer loop
vertex -0.05 0 0.72
vertex 0 1.93 1.6
vertex -0.05 1.95 1.55
endloop
endfacet
facet normal 0 -0.92 -0.39
outer loop
vertex 0 0 0.72
vertex 0 -0.02 0.77
vertex -0.05 0 0.72
endloop
endfacet
facet normal 0 0.92 0.39
outer loop
vertex 0 1.95 1.55
vertex -0.05 1.95 1.55
vertex 0 1.93 1.6
endloop
endfacet
facet normal 0.71 -0.28 0.65
outer loop
vertex 0 -0.02 0.77
vertex 0.05 0 0.72
vertex 0.05 1.95 1.55
endloop
endfacet
facet normal 0.71 -0.28 0.65
outer loop
vertex 0 -0.02 0.77
vertex 0.05 1.95 1.55
vertex 0 1.93 1.6
endloop
endfacet
facet normal 0 -0.92 -0.39
outer loop
vertex 0 0 0.72
vertex 0.05 0 0.72
vertex 0 -0.02 0.77
endloop
endfacet
facet normal 0 0.92 0.39
outer loop
vertex 0 1.95 1.55
vertex 0 1.93 1.6
vertex 0.05 1.95 1.55
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 0 1.99 0.28
vertex -0.04 1.95 0.28
vertex -0.04 1.95 1.55
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 0 1.99 0.28
vertex -0.04 1.95 1.55
vertex 0 1.99 1.55
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 1.95 0.28
vertex -0.04 1.95 0.28
vertex 0 1.99 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 1.95 1.55
vertex 0 1.99 1.55
vertex -0.04 1.95 1.55
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -0.04 1.95 0.28
vertex 0 1.91 0.28
vertex 0 1.91 1.55
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -0.04 1.95 0.28
vertex 0 1.91 1.55
vertex -0.04 1.95 1.55
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 1.95 0.28
vertex 0 1.91 0.28
vertex -0.04 1.95 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 1.95 1.55
vertex -0.04 1.95 1.55
vertex 0 1.91 1.55
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 0 1.91 0.28
vertex 0.04 1.95 0.28
vertex 0.04 1.95 1.55
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 0 1.91 0.28
vertex 0.04 1.95 1.55
vertex 0 1.91 1.55
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 1.95 0.28
vertex 0.04 1.95 0.28
vertex 0 1.91 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 1.95 1.55
vertex 0 1.91 1.55
vertex 0.04 1.95 1.55
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 0.04 1.95 0.28
vertex 0 1.99 0.28
vertex 0 1.99 1.55
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 0.04 1.95 0.28
vertex 0 1.99 1.55
vertex 0.04 1.95 1.55
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 1.95 0.28
vertex 0 1.99 0.28
vertex 0.04 1.95 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 1.95 1.55
vertex 0.04 1.95 1.55
vertex 0 1.99 1.55
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex 0 1.95 1.77
vertex 0.15 1.95 1.7
vertex 0.11 2.06 1.7
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex 0 1.95 1.77
vertex 0.11 2.06 1.7
vertex 0 2.1 1.7
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex 0 1.95 1.77
vertex 0 2.1 1.7
vertex -0.11 2.06 1.7
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex 0 1.95 1.77
vertex -0.11 2.06 1.7
vertex -0.15 1.95 1.7
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex 0 1.95 1.77
vertex -0.15 1.95 1.7
vertex -0.11 1.84 1.7
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex 0 1.95 1.77
vertex -0.11 1.84 1.7
vertex 0 1.8 1.7
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex 0 1.95 1.77
vertex 0 1.8 1.7
vertex 0.11 1.84 1.7
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex 0 1.95 1.77
vertex 0.11 1.84 1.7
vertex 0.15 1.95 1.7
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 0.15 1.95 1.7
vertex 0.22 1.95 1.55
vertex 0.15 2.1 1.55
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 0.15 1.95 1.7
vertex 0.15 2.1 1.55
vertex 0.11 2.06 1.7
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 0.11 2.06 1.7
vertex 0.15 2.1 1.55
vertex 0 2.17 1.55
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 0.11 2.06 1.7
vertex 0 2.17 1.55
vertex 0 2.1 1.7
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 0 2.1 1.7
vertex 0 2.17 1.55
vertex -0.15 2.1 1.55
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 0 2.1 1.7
vertex -0.15 2.1 1.55
vertex -0.11 2.06 1.7
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -0.11 2.06 1.7
vertex -0.15 2.1 1.55
vertex -0.21 1.95 1.55
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -0.11 2.06 1.7
vertex -0.21 1.95 1.55
vertex -0.15 1.95 1.7
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -0.15 1.95 1.7
vertex -0.21 1.95 1.55
vertex -0.15 1.8 1.55
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -0.15 1.95 1.7
vertex -0.15 1.8 1.55
vertex -0.11 1.84 1.7
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -0.11 1.84 1.7
vertex -0.15 1.8 1.55
vertex 0 1.73 1.55
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -0.11 1.84 1.7
vertex 0 1.73 1.55
vertex 0 1.8 1.7
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 0 1.8 1.7
vertex 0 1.73 1.55
vertex 0.15 1.8 1.55
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 0 1.8 1.7
vertex 0.15 1.8 1.55
vertex 0.11 1.84 1.7
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 0.11 1.84 1.7
vertex 0.15 1.8 1.55
vertex 0.22 1.95 1.55
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 0.11 1.84 1.7
vertex 0.22 1.95 1.55
vertex 0.15 1.95 1.7
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 0.22 1.95 1.55
vertex 0.15 1.95 1.4
vertex 0.11 2.06 1.4
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 0.22 1.95 1.55
vertex 0.11 2.06 1.4
vertex 0.15 2.1 1.55
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 0.15 2.1 1.55
vertex 0.11 2.06 1.4
vertex 0 2.1 1.4
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 0.15 2.1 1.55
vertex 0 2.1 1.4
vertex 0 2.17 1.55
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 0 2.17 1.55
vertex 0 2.1 1.4
vertex -0.11 2.06 1.4
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 0 2.17 1.55
vertex -0.11 2.06 1.4
vertex -0.15 2.1 1.55
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -0.15 2.1 1.55
vertex -0.11 2.06 1.4
vertex -0.15 1.95 1.4
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -0.15 2.1 1.55
vertex -0.15 1.95 1.4
vertex -0.21 1.95 1.55
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -0.21 1.95 1.55
vertex -0.15 1.95 1.4
vertex -0.11 1.84 1.4
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -0.21 1.95 1.55
vertex -0.11 1.84 1.4
vertex -0.15 1.8 1.55
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -0.15 1.8 1.55
vertex -0.11 1.84 1.4
vertex 0 1.8 1.4
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -0.15 1.8 1.55
vertex 0 1.8 1.4
vertex 0 1.73 1.55
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 0 1.73 1.55
vertex 0 1.8 1.4
vertex 0.11 1.84 1.4
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 0 1.73 1.55
vertex 0.11 1.84 1.4
vertex 0.15 1.8 1.55
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 0.15 1.8 1.55
vertex 0.11 1.84 1.4
vertex 0.15 1.95 1.4
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 0.15 1.8 1.55
vertex 0.15 1.95 1.4
vertex 0.22 1.95 1.55
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex 0.15 1.95 1.4
vertex 0 1.95 1.33
vertex 0.11 2.06 1.4
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex 0.11 2.06 1.4
vertex 0 1.95 1.33
vertex 0 2.1 1.4
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex 0 2.1 1.4
vertex 0 1.95 1.33
vertex -0.11 2.06 1.4
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex -0.11 2.06 1.4
vertex 0 1.95 1.33
vertex -0.15 1.95 1.4
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex -0.15 1.95 1.4
vertex 0 1.95 1.33
vertex -0.11 1.84 1.4
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex -0.11 1.84 1.4
vertex 0 1.95 1.33
vertex 0 1.8 1.4
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex 0 1.8 1.4
vertex 0 1.95 1.33
vertex 0.11 1.84 1.4
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex 0.11 1.84 1.4
vertex 0 1.95 1.33
vertex 0.15 1.95 1.4
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 1.69 1.01 0.28
vertex 1.65 0.97 0.28
vertex 1.65 0.97 1.2
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 1.69 1.01 0.28
vertex 1.65 0.97 1.2
vertex 1.69 1.01 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 0.97 0.28
vertex 1.65 0.97 0.28
vertex 1.69 1.01 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 1.01 1.2
vertex 1.65 0.97 1.2
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex 1.65 0.97 0.28
vertex 1.69 0.93 0.28
vertex 1.69 0.93 1.2
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex 1.65 0.97 0.28
vertex 1.69 0.93 1.2
vertex 1.65 0.97 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 0.97 0.28
vertex 1.69 0.93 0.28
vertex 1.65 0.97 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 0.97 1.2
vertex 1.65 0.97 1.2
vertex 1.69 0.93 1.2
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 1.69 0.93 0.28
vertex 1.73 0.97 0.28
vertex 1.73 0.97 1.2
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 1.69 0.93 0.28
vertex 1.73 0.97 1.2
vertex 1.69 0.93 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 0.97 0.28
vertex 1.73 0.97 0.28
vertex 1.69 0.93 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 0.93 1.2
vertex 1.73 0.97 1.2
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 1.73 0.97 0.28
vertex 1.69 1.01 0.28
vertex 1.69 1.01 1.2
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 1.73 0.97 0.28
vertex 1.69 1.01 1.2
vertex 1.73 0.97 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 0.97 0.28
vertex 1.69 1.01 0.28
vertex 1.73 0.97 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 0.97 1.2
vertex 1.73 0.97 1.2
vertex 1.69 1.01 1.2
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.84 0.97 1.35
vertex 1.8 1.08 1.35
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.8 1.08 1.35
vertex 1.69 1.13 1.35
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.69 1.13 1.35
vertex 1.58 1.08 1.35
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.58 1.08 1.35
vertex 1.54 0.97 1.35
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.54 0.97 1.35
vertex 1.58 0.87 1.35
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.58 0.87 1.35
vertex 1.69 0.82 1.35
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.69 0.82 1.35
vertex 1.8 0.87 1.35
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex 1.69 0.97 1.42
vertex 1.8 0.87 1.35
vertex 1.84 0.97 1.35
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 1.84 0.97 1.35
vertex 1.9 0.97 1.2
vertex 1.84 1.13 1.2
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 1.84 0.97 1.35
vertex 1.84 1.13 1.2
vertex 1.8 1.08 1.35
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 1.8 1.08 1.35
vertex 1.84 1.13 1.2
vertex 1.69 1.19 1.2
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 1.8 1.08 1.35
vertex 1.69 1.19 1.2
vertex 1.69 1.13 1.35
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 1.69 1.13 1.35
vertex 1.69 1.19 1.2
vertex 1.54 1.13 1.2
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 1.69 1.13 1.35
vertex 1.54 1.13 1.2
vertex 1.58 1.08 1.35
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex 1.58 1.08 1.35
vertex 1.54 1.13 1.2
vertex 1.47 0.97 1.2
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex 1.58 1.08 1.35
vertex 1.47 0.97 1.2
vertex 1.54 0.97 1.35
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex 1.54 0.97 1.35
vertex 1.47 0.97 1.2
vertex 1.54 0.82 1.2
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex 1.54 0.97 1.35
vertex 1.54 0.82 1.2
vertex 1.58 0.87 1.35
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex 1.58 0.87 1.35
vertex 1.54 0.82 1.2
vertex 1.69 0.76 1.2
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex 1.58 0.87 1.35
vertex 1.69 0.76 1.2
vertex 1.69 0.82 1.35
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 1.69 0.82 1.35
vertex 1.69 0.76 1.2
vertex 1.84 0.82 1.2
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 1.69 0.82 1.35
vertex 1.84 0.82 1.2
vertex 1.8 0.87 1.35
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 1.8 0.87 1.35
vertex 1.84 0.82 1.2
vertex 1.9 0.97 1.2
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 1.8 0.87 1.35
vertex 1.9 0.97 1.2
vertex 1.84 0.97 1.35
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 1.9 0.97 1.2
vertex 1.84 0.97 1.05
vertex 1.8 1.08 1.05
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 1.9 0.97 1.2
vertex 1.8 1.08 1.05
vertex 1.84 1.13 1.2
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 1.84 1.13 1.2
vertex 1.8 1.08 1.05
vertex 1.69 1.13 1.05
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 1.84 1.13 1.2
vertex 1.69 1.13 1.05
vertex 1.69 1.19 1.2
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 1.69 1.19 1.2
vertex 1.69 1.13 1.05
vertex 1.58 1.08 1.05
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 1.69 1.19 1.2
vertex 1.58 1.08 1.05
vertex 1.54 1.13 1.2
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex 1.54 1.13 1.2
vertex 1.58 1.08 1.05
vertex 1.54 0.97 1.05
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex 1.54 1.13 1.2
vertex 1.54 0.97 1.05
vertex 1.47 0.97 1.2
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex 1.47 0.97 1.2
vertex 1.54 0.97 1.05
vertex 1.58 0.87 1.05
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex 1.47 0.97 1.2
vertex 1.58 0.87 1.05
vertex 1.54 0.82 1.2
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex 1.54 0.82 1.2
vertex 1.58 0.87 1.05
vertex 1.69 0.82 1.05
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex 1.54 0.82 1.2
vertex 1.69 0.82 1.05
vertex 1.69 0.76 1.2
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 1.69 0.76 1.2
vertex 1.69 0.82 1.05
vertex 1.8 0.87 1.05
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 1.69 0.76 1.2
vertex 1.8 0.87 1.05
vertex 1.84 0.82 1.2
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 1.84 0.82 1.2
vertex 1.8 0.87 1.05
vertex 1.84 0.97 1.05
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 1.84 0.82 1.2
vertex 1.84 0.97 1.05
vertex 1.9 0.97 1.2
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex 1.84 0.97 1.05
vertex 1.69 0.97 0.98
vertex 1.8 1.08 1.05
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex 1.8 1.08 1.05
vertex 1.69 0.97 0.98
vertex 1.69 1.13 1.05
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex 1.69 1.13 1.05
vertex 1.69 0.97 0.98
vertex 1.58 1.08 1.05
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex 1.58 1.08 1.05
vertex 1.69 0.97 0.98
vertex 1.54 0.97 1.05
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex 1.54 0.97 1.05
vertex 1.69 0.97 0.98
vertex 1.58 0.87 1.05
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex 1.58 0.87 1.05
vertex 1.69 0.97 0.98
vertex 1.69 0.82 1.05
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex 1.69 0.82 1.05
vertex 1.69 0.97 0.98
vertex 1.8 0.87 1.05
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex 1.8 0.87 1.05
vertex 1.69 0.97 0.98
vertex 1.84 0.97 1.05
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 1.69 -0.93 0.28
vertex 1.65 -0.97 0.28
vertex 1.65 -0.97 0.85
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 1.69 -0.93 0.28
vertex 1.65 -0.97 0.85
vertex 1.69 -0.93 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 -0.97 0.28
vertex 1.65 -0.97 0.28
vertex 1.69 -0.93 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 -0.97 0.85
vertex 1.69 -0.93 0.85
vertex 1.65 -0.97 0.85
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex 1.65 -0.97 0.28
vertex 1.69 -1.01 0.28
vertex 1.69 -1.01 0.85
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex 1.65 -0.97 0.28
vertex 1.69 -1.01 0.85
vertex 1.65 -0.97 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 -0.97 0.28
vertex 1.69 -1.01 0.28
vertex 1.65 -0.97 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 -0.97 0.85
vertex 1.65 -0.97 0.85
vertex 1.69 -1.01 0.85
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 1.69 -1.01 0.28
vertex 1.73 -0.97 0.28
vertex 1.73 -0.97 0.85
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 1.69 -1.01 0.28
vertex 1.73 -0.97 0.85
vertex 1.69 -1.01 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 -0.97 0.28
vertex 1.73 -0.97 0.28
vertex 1.69 -1.01 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 -0.97 0.85
vertex 1.69 -1.01 0.85
vertex 1.73 -0.97 0.85
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 1.73 -0.97 0.28
vertex 1.69 -0.93 0.28
vertex 1.69 -0.93 0.85
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 1.73 -0.97 0.28
vertex 1.69 -0.93 0.85
vertex 1.73 -0.97 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 1.69 -0.97 0.28
vertex 1.69 -0.93 0.28
vertex 1.73 -0.97 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 1.69 -0.97 0.85
vertex 1.73 -0.97 0.85
vertex 1.69 -0.93 0.85
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.84 -0.97 1
vertex 1.8 -0.87 1
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.8 -0.87 1
vertex 1.69 -0.82 1
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.69 -0.82 1
vertex 1.58 -0.87 1
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.58 -0.87 1
vertex 1.54 -0.97 1
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.54 -0.97 1
vertex 1.58 -1.08 1
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.58 -1.08 1
vertex 1.69 -1.13 1
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.69 -1.13 1
vertex 1.8 -1.08 1
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex 1.69 -0.97 1.06
vertex 1.8 -1.08 1
vertex 1.84 -0.97 1
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 1.84 -0.97 1
vertex 1.9 -0.97 0.85
vertex 1.84 -0.82 0.85
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 1.84 -0.97 1
vertex 1.84 -0.82 0.85
vertex 1.8 -0.87 1
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 1.8 -0.87 1
vertex 1.84 -0.82 0.85
vertex 1.69 -0.76 0.85
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 1.8 -0.87 1
vertex 1.69 -0.76 0.85
vertex 1.69 -0.82 1
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 1.69 -0.82 1
vertex 1.69 -0.76 0.85
vertex 1.54 -0.82 0.85
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 1.69 -0.82 1
vertex 1.54 -0.82 0.85
vertex 1.58 -0.87 1
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex 1.58 -0.87 1
vertex 1.54 -0.82 0.85
vertex 1.47 -0.97 0.85
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex 1.58 -0.87 1
vertex 1.47 -0.97 0.85
vertex 1.54 -0.97 1
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex 1.54 -0.97 1
vertex 1.47 -0.97 0.85
vertex 1.54 -1.13 0.85
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex 1.54 -0.97 1
vertex 1.54 -1.13 0.85
vertex 1.58 -1.08 1
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex 1.58 -1.08 1
vertex 1.54 -1.13 0.85
vertex 1.69 -1.19 0.85
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex 1.58 -1.08 1
vertex 1.69 -1.19 0.85
vertex 1.69 -1.13 1
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 1.69 -1.13 1
vertex 1.69 -1.19 0.85
vertex 1.84 -1.13 0.85
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 1.69 -1.13 1
vertex 1.84 -1.13 0.85
vertex 1.8 -1.08 1
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 1.8 -1.08 1
vertex 1.84 -1.13 0.85
vertex 1.9 -0.97 0.85
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 1.8 -1.08 1
vertex 1.9 -0.97 0.85
vertex 1.84 -0.97 1
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 1.9 -0.97 0.85
vertex 1.84 -0.97 0.7
vertex 1.8 -0.87 0.7
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 1.9 -0.97 0.85
vertex 1.8 -0.87 0.7
vertex 1.84 -0.82 0.85
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 1.84 -0.82 0.85
vertex 1.8 -0.87 0.7
vertex 1.69 -0.82 0.7
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 1.84 -0.82 0.85
vertex 1.69 -0.82 0.7
vertex 1.69 -0.76 0.85
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 1.69 -0.76 0.85
vertex 1.69 -0.82 0.7
vertex 1.58 -0.87 0.7
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 1.69 -0.76 0.85
vertex 1.58 -0.87 0.7
vertex 1.54 -0.82 0.85
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex 1.54 -0.82 0.85
vertex 1.58 -0.87 0.7
vertex 1.54 -0.97 0.7
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex 1.54 -0.82 0.85
vertex 1.54 -0.97 0.7
vertex 1.47 -0.97 0.85
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex 1.47 -0.97 0.85
vertex 1.54 -0.97 0.7
vertex 1.58 -1.08 0.7
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex 1.47 -0.97 0.85
vertex 1.58 -1.08 0.7
vertex 1.54 -1.13 0.85
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex 1.54 -1.13 0.85
vertex 1.58 -1.08 0.7
vertex 1.69 -1.13 0.7
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex 1.54 -1.13 0.85
vertex 1.69 -1.13 0.7
vertex 1.69 -1.19 0.85
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 1.69 -1.19 0.85
vertex 1.69 -1.13 0.7
vertex 1.8 -1.08 0.7
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 1.69 -1.19 0.85
vertex 1.8 -1.08 0.7
vertex 1.84 -1.13 0.85
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 1.84 -1.13 0.85
vertex 1.8 -1.08 0.7
vertex 1.84 -0.97 0.7
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 1.84 -1.13 0.85
vertex 1.84 -0.97 0.7
vertex 1.9 -0.97 0.85
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex 1.84 -0.97 0.7
vertex 1.69 -0.97 0.64
vertex 1.8 -0.87 0.7
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex 1.8 -0.87 0.7
vertex 1.69 -0.97 0.64
vertex 1.69 -0.82 0.7
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex 1.69 -0.82 0.7
vertex 1.69 -0.97 0.64
vertex 1.58 -0.87 0.7
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex 1.58 -0.87 0.7
vertex 1.69 -0.97 0.64
vertex 1.54 -0.97 0.7
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex 1.54 -0.97 0.7
vertex 1.69 -0.97 0.64
vertex 1.58 -1.08 0.7
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex 1.58 -1.08 0.7
vertex 1.69 -0.97 0.64
vertex 1.69 -1.13 0.7
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex 1.69 -1.13 0.7
vertex 1.69 -0.97 0.64
vertex 1.8 -1.08 0.7
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex 1.8 -1.08 0.7
vertex 1.69 -0.97 0.64
vertex 1.84 -0.97 0.7
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 0 -1.91 0.28
vertex -0.04 -1.95 0.28
vertex -0.04 -1.95 0.62
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex 0 -1.91 0.28
vertex -0.04 -1.95 0.62
vertex 0 -1.91 0.62
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 -1.95 0.28
vertex -0.04 -1.95 0.28
vertex 0 -1.91 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 -1.95 0.62
vertex 0 -1.91 0.62
vertex -0.04 -1.95 0.62
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -0.04 -1.95 0.28
vertex 0 -1.99 0.28
vertex 0 -1.99 0.62
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -0.04 -1.95 0.28
vertex 0 -1.99 0.62
vertex -0.04 -1.95 0.62
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 -1.95 0.28
vertex 0 -1.99 0.28
vertex -0.04 -1.95 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 -1.95 0.62
vertex -0.04 -1.95 0.62
vertex 0 -1.99 0.62
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 0 -1.99 0.28
vertex 0.04 -1.95 0.28
vertex 0.04 -1.95 0.62
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex 0 -1.99 0.28
vertex 0.04 -1.95 0.62
vertex 0 -1.99 0.62
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 -1.95 0.28
vertex 0.04 -1.95 0.28
vertex 0 -1.99 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 -1.95 0.62
vertex 0 -1.99 0.62
vertex 0.04 -1.95 0.62
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 0.04 -1.95 0.28
vertex 0 -1.91 0.28
vertex 0 -1.91 0.62
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex 0.04 -1.95 0.28
vertex 0 -1.91 0.62
vertex 0.04 -1.95 0.62
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex 0 -1.95 0.28
vertex 0 -1.91 0.28
vertex 0.04 -1.95 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex 0 -1.95 0.62
vertex 0.04 -1.95 0.62
vertex 0 -1.91 0.62
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex 0 -1.95 0.83
vertex 0.15 -1.95 0.77
vertex 0.11 -1.84 0.77
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex 0 -1.95 0.83
vertex 0.11 -1.84 0.77
vertex 0 -1.8 0.77
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex 0 -1.95 0.83
vertex 0 -1.8 0.77
vertex -0.11 -1.84 0.77
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex 0 -1.95 0.83
vertex -0.11 -1.84 0.77
vertex -0.15 -1.95 0.77
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex 0 -1.95 0.83
vertex -0.15 -1.95 0.77
vertex -0.11 -2.06 0.77
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex 0 -1.95 0.83
vertex -0.11 -2.06 0.77
vertex 0 -2.1 0.77
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex 0 -1.95 0.83
vertex 0 -2.1 0.77
vertex 0.11 -2.06 0.77
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex 0 -1.95 0.83
vertex 0.11 -2.06 0.77
vertex 0.15 -1.95 0.77
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 0.15 -1.95 0.77
vertex 0.22 -1.95 0.62
vertex 0.15 -1.8 0.62
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex 0.15 -1.95 0.77
vertex 0.15 -1.8 0.62
vertex 0.11 -1.84 0.77
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 0.11 -1.84 0.77
vertex 0.15 -1.8 0.62
vertex 0 -1.73 0.62
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex 0.11 -1.84 0.77
vertex 0 -1.73 0.62
vertex 0 -1.8 0.77
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 0 -1.8 0.77
vertex 0 -1.73 0.62
vertex -0.15 -1.8 0.62
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex 0 -1.8 0.77
vertex -0.15 -1.8 0.62
vertex -0.11 -1.84 0.77
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -0.11 -1.84 0.77
vertex -0.15 -1.8 0.62
vertex -0.21 -1.95 0.62
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -0.11 -1.84 0.77
vertex -0.21 -1.95 0.62
vertex -0.15 -1.95 0.77
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -0.15 -1.95 0.77
vertex -0.21 -1.95 0.62
vertex -0.15 -2.1 0.62
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -0.15 -1.95 0.77
vertex -0.15 -2.1 0.62
vertex -0.11 -2.06 0.77
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -0.11 -2.06 0.77
vertex -0.15 -2.1 0.62
vertex 0 -2.17 0.62
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -0.11 -2.06 0.77
vertex 0 -2.17 0.62
vertex 0 -2.1 0.77
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 0 -2.1 0.77
vertex 0 -2.17 0.62
vertex 0.15 -2.1 0.62
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex 0 -2.1 0.77
vertex 0.15 -2.1 0.62
vertex 0.11 -2.06 0.77
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 0.11 -2.06 0.77
vertex 0.15 -2.1 0.62
vertex 0.22 -1.95 0.62
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex 0.11 -2.06 0.77
vertex 0.22 -1.95 0.62
vertex 0.15 -1.95 0.77
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 0.22 -1.95 0.62
vertex 0.15 -1.95 0.47
vertex 0.11 -1.84 0.47
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex 0.22 -1.95 0.62
vertex 0.11 -1.84 0.47
vertex 0.15 -1.8 0.62
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 0.15 -1.8 0.62
vertex 0.11 -1.84 0.47
vertex 0 -1.8 0.47
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex 0.15 -1.8 0.62
vertex 0 -1.8 0.47
vertex 0 -1.73 0.62
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 0 -1.73 0.62
vertex 0 -1.8 0.47
vertex -0.11 -1.84 0.47
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex 0 -1.73 0.62
vertex -0.11 -1.84 0.47
vertex -0.15 -1.8 0.62
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -0.15 -1.8 0.62
vertex -0.11 -1.84 0.47
vertex -0.15 -1.95 0.47
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -0.15 -1.8 0.62
vertex -0.15 -1.95 0.47
vertex -0.21 -1.95 0.62
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -0.21 -1.95 0.62
vertex -0.15 -1.95 0.47
vertex -0.11 -2.06 0.47
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -0.21 -1.95 0.62
vertex -0.11 -2.06 0.47
vertex -0.15 -2.1 0.62
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -0.15 -2.1 0.62
vertex -0.11 -2.06 0.47
vertex 0 -2.1 0.47
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -0.15 -2.1 0.62
vertex 0 -2.1 0.47
vertex 0 -2.17 0.62
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 0 -2.17 0.62
vertex 0 -2.1 0.47
vertex 0.11 -2.06 0.47
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex 0 -2.17 0.62
vertex 0.11 -2.06 0.47
vertex 0.15 -2.1 0.62
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 0.15 -2.1 0.62
vertex 0.11 -2.06 0.47
vertex 0.15 -1.95 0.47
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex 0.15 -2.1 0.62
vertex 0.15 -1.95 0.47
vertex 0.22 -1.95 0.62
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex 0.15 -1.95 0.47
vertex 0 -1.95 0.41
vertex 0.11 -1.84 0.47
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex 0.11 -1.84 0.47
vertex 0 -1.95 0.41
vertex 0 -1.8 0.47
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex 0 -1.8 0.47
vertex 0 -1.95 0.41
vertex -0.11 -1.84 0.47
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex -0.11 -1.84 0.47
vertex 0 -1.95 0.41
vertex -0.15 -1.95 0.47
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex -0.15 -1.95 0.47
vertex 0 -1.95 0.41
vertex -0.11 -2.06 0.47
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex -0.11 -2.06 0.47
vertex 0 -1.95 0.41
vertex 0 -2.1 0.47
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex 0 -2.1 0.47
vertex 0 -1.95 0.41
vertex 0.11 -2.06 0.47
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex 0.11 -2.06 0.47
vertex 0 -1.95 0.41
vertex 0.15 -1.95 0.47
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex -1.69 -0.94 0.28
vertex -1.73 -0.98 0.28
vertex -1.73 -0.98 0.85
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex -1.69 -0.94 0.28
vertex -1.73 -0.98 0.85
vertex -1.69 -0.94 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 -0.98 0.28
vertex -1.73 -0.98 0.28
vertex -1.69 -0.94 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.94 0.85
vertex -1.73 -0.98 0.85
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -1.73 -0.98 0.28
vertex -1.69 -1.02 0.28
vertex -1.69 -1.02 0.85
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -1.73 -0.98 0.28
vertex -1.69 -1.02 0.85
vertex -1.73 -0.98 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 -0.98 0.28
vertex -1.69 -1.02 0.28
vertex -1.73 -0.98 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 -0.98 0.85
vertex -1.73 -0.98 0.85
vertex -1.69 -1.02 0.85
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex -1.69 -1.02 0.28
vertex -1.65 -0.98 0.28
vertex -1.65 -0.98 0.85
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex -1.69 -1.02 0.28
vertex -1.65 -0.98 0.85
vertex -1.69 -1.02 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 -0.98 0.28
vertex -1.65 -0.98 0.28
vertex -1.69 -1.02 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -1.02 0.85
vertex -1.65 -0.98 0.85
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex -1.65 -0.98 0.28
vertex -1.69 -0.94 0.28
vertex -1.69 -0.94 0.85
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex -1.65 -0.98 0.28
vertex -1.69 -0.94 0.85
vertex -1.65 -0.98 0.85
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 -0.98 0.28
vertex -1.69 -0.94 0.28
vertex -1.65 -0.98 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 -0.98 0.85
vertex -1.65 -0.98 0.85
vertex -1.69 -0.94 0.85
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.54 -0.98 1
vertex -1.58 -0.87 1
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.58 -0.87 1
vertex -1.69 -0.82 1
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.69 -0.82 1
vertex -1.8 -0.87 1
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.8 -0.87 1
vertex -1.84 -0.98 1
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.84 -0.98 1
vertex -1.8 -1.08 1
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.8 -1.08 1
vertex -1.69 -1.13 1
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.69 -1.13 1
vertex -1.58 -1.08 1
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex -1.69 -0.98 1.06
vertex -1.58 -1.08 1
vertex -1.54 -0.98 1
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex -1.54 -0.98 1
vertex -1.47 -0.98 0.85
vertex -1.54 -0.82 0.85
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex -1.54 -0.98 1
vertex -1.54 -0.82 0.85
vertex -1.58 -0.87 1
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex -1.58 -0.87 1
vertex -1.54 -0.82 0.85
vertex -1.69 -0.76 0.85
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex -1.58 -0.87 1
vertex -1.69 -0.76 0.85
vertex -1.69 -0.82 1
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex -1.69 -0.82 1
vertex -1.69 -0.76 0.85
vertex -1.84 -0.82 0.85
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex -1.69 -0.82 1
vertex -1.84 -0.82 0.85
vertex -1.8 -0.87 1
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -1.8 -0.87 1
vertex -1.84 -0.82 0.85
vertex -1.9 -0.98 0.85
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -1.8 -0.87 1
vertex -1.9 -0.98 0.85
vertex -1.84 -0.98 1
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -1.84 -0.98 1
vertex -1.9 -0.98 0.85
vertex -1.84 -1.13 0.85
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -1.84 -0.98 1
vertex -1.84 -1.13 0.85
vertex -1.8 -1.08 1
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -1.8 -1.08 1
vertex -1.84 -1.13 0.85
vertex -1.69 -1.19 0.85
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -1.8 -1.08 1
vertex -1.69 -1.19 0.85
vertex -1.69 -1.13 1
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex -1.69 -1.13 1
vertex -1.69 -1.19 0.85
vertex -1.54 -1.13 0.85
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex -1.69 -1.13 1
vertex -1.54 -1.13 0.85
vertex -1.58 -1.08 1
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex -1.58 -1.08 1
vertex -1.54 -1.13 0.85
vertex -1.47 -0.98 0.85
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex -1.58 -1.08 1
vertex -1.47 -0.98 0.85
vertex -1.54 -0.98 1
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex -1.47 -0.98 0.85
vertex -1.54 -0.98 0.7
vertex -1.58 -0.87 0.7
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex -1.47 -0.98 0.85
vertex -1.58 -0.87 0.7
vertex -1.54 -0.82 0.85
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex -1.54 -0.82 0.85
vertex -1.58 -0.87 0.7
vertex -1.69 -0.82 0.7
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex -1.54 -0.82 0.85
vertex -1.69 -0.82 0.7
vertex -1.69 -0.76 0.85
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex -1.69 -0.76 0.85
vertex -1.69 -0.82 0.7
vertex -1.8 -0.87 0.7
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex -1.69 -0.76 0.85
vertex -1.8 -0.87 0.7
vertex -1.84 -0.82 0.85
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -1.84 -0.82 0.85
vertex -1.8 -0.87 0.7
vertex -1.84 -0.98 0.7
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -1.84 -0.82 0.85
vertex -1.84 -0.98 0.7
vertex -1.9 -0.98 0.85
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -1.9 -0.98 0.85
vertex -1.84 -0.98 0.7
vertex -1.8 -1.08 0.7
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -1.9 -0.98 0.85
vertex -1.8 -1.08 0.7
vertex -1.84 -1.13 0.85
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -1.84 -1.13 0.85
vertex -1.8 -1.08 0.7
vertex -1.69 -1.13 0.7
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -1.84 -1.13 0.85
vertex -1.69 -1.13 0.7
vertex -1.69 -1.19 0.85
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex -1.69 -1.19 0.85
vertex -1.69 -1.13 0.7
vertex -1.58 -1.08 0.7
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex -1.69 -1.19 0.85
vertex -1.58 -1.08 0.7
vertex -1.54 -1.13 0.85
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex -1.54 -1.13 0.85
vertex -1.58 -1.08 0.7
vertex -1.54 -0.98 0.7
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex -1.54 -1.13 0.85
vertex -1.54 -0.98 0.7
vertex -1.47 -0.98 0.85
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex -1.54 -0.98 0.7
vertex -1.69 -0.98 0.64
vertex -1.58 -0.87 0.7
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex -1.58 -0.87 0.7
vertex -1.69 -0.98 0.64
vertex -1.69 -0.82 0.7
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex -1.69 -0.82 0.7
vertex -1.69 -0.98 0.64
vertex -1.8 -0.87 0.7
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex -1.8 -0.87 0.7
vertex -1.69 -0.98 0.64
vertex -1.84 -0.98 0.7
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex -1.84 -0.98 0.7
vertex -1.69 -0.98 0.64
vertex -1.8 -1.08 0.7
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex -1.8 -1.08 0.7
vertex -1.69 -0.98 0.64
vertex -1.69 -1.13 0.7
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex -1.69 -1.13 0.7
vertex -1.69 -0.98 0.64
vertex -1.58 -1.08 0.7
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex -1.58 -1.08 0.7
vertex -1.69 -0.98 0.64
vertex -1.54 -0.98 0.7
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex -1.69 1.02 0.28
vertex -1.73 0.98 0.28
vertex -1.73 0.98 1.2
endloop
endfacet
facet normal -0.71 0.71 0
outer loop
vertex -1.69 1.02 0.28
vertex -1.73 0.98 1.2
vertex -1.69 1.02 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 0.98 0.28
vertex -1.73 0.98 0.28
vertex -1.69 1.02 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 0.98 1.2
vertex -1.69 1.02 1.2
vertex -1.73 0.98 1.2
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -1.73 0.98 0.28
vertex -1.69 0.94 0.28
vertex -1.69 0.94 1.2
endloop
endfacet
facet normal -0.71 -0.71 0
outer loop
vertex -1.73 0.98 0.28
vertex -1.69 0.94 1.2
vertex -1.73 0.98 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 0.98 0.28
vertex -1.69 0.94 0.28
vertex -1.73 0.98 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 0.98 1.2
vertex -1.73 0.98 1.2
vertex -1.69 0.94 1.2
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex -1.69 0.94 0.28
vertex -1.65 0.98 0.28
vertex -1.65 0.98 1.2
endloop
endfacet
facet normal 0.71 -0.71 0
outer loop
vertex -1.69 0.94 0.28
vertex -1.65 0.98 1.2
vertex -1.69 0.94 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 0.98 0.28
vertex -1.65 0.98 0.28
vertex -1.69 0.94 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 0.98 1.2
vertex -1.69 0.94 1.2
vertex -1.65 0.98 1.2
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex -1.65 0.98 0.28
vertex -1.69 1.02 0.28
vertex -1.69 1.02 1.2
endloop
endfacet
facet normal 0.71 0.71 0
outer loop
vertex -1.65 0.98 0.28
vertex -1.69 1.02 1.2
vertex -1.65 0.98 1.2
endloop
endfacet
facet normal 0 0 -1
outer loop
vertex -1.69 0.98 0.28
vertex -1.69 1.02 0.28
vertex -1.65 0.98 0.28
endloop
endfacet
facet normal 0 0 1
outer loop
vertex -1.69 0.98 1.2
vertex -1.65 0.98 1.2
vertex -1.69 1.02 1.2
endloop
endfacet
facet normal 0.38 0.16 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.54 0.98 1.35
vertex -1.58 1.08 1.35
endloop
endfacet
facet normal 0.16 0.38 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.58 1.08 1.35
vertex -1.69 1.13 1.35
endloop
endfacet
facet normal -0.16 0.38 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.69 1.13 1.35
vertex -1.8 1.08 1.35
endloop
endfacet
facet normal -0.38 0.16 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.8 1.08 1.35
vertex -1.84 0.98 1.35
endloop
endfacet
facet normal -0.38 -0.16 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.84 0.98 1.35
vertex -1.8 0.87 1.35
endloop
endfacet
facet normal -0.16 -0.38 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.8 0.87 1.35
vertex -1.69 0.82 1.35
endloop
endfacet
facet normal 0.16 -0.38 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.69 0.82 1.35
vertex -1.58 0.87 1.35
endloop
endfacet
facet normal 0.38 -0.16 0.91
outer loop
vertex -1.69 0.98 1.42
vertex -1.58 0.87 1.35
vertex -1.54 0.98 1.35
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex -1.54 0.98 1.35
vertex -1.47 0.98 1.2
vertex -1.54 1.13 1.2
endloop
endfacet
facet normal 0.86 0.36 0.36
outer loop
vertex -1.54 0.98 1.35
vertex -1.54 1.13 1.2
vertex -1.58 1.08 1.35
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex -1.58 1.08 1.35
vertex -1.54 1.13 1.2
vertex -1.69 1.19 1.2
endloop
endfacet
facet normal 0.36 0.86 0.36
outer loop
vertex -1.58 1.08 1.35
vertex -1.69 1.19 1.2
vertex -1.69 1.13 1.35
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex -1.69 1.13 1.35
vertex -1.69 1.19 1.2
vertex -1.84 1.13 1.2
endloop
endfacet
facet normal -0.36 0.86 0.36
outer loop
vertex -1.69 1.13 1.35
vertex -1.84 1.13 1.2
vertex -1.8 1.08 1.35
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -1.8 1.08 1.35
vertex -1.84 1.13 1.2
vertex -1.9 0.98 1.2
endloop
endfacet
facet normal -0.86 0.36 0.36
outer loop
vertex -1.8 1.08 1.35
vertex -1.9 0.98 1.2
vertex -1.84 0.98 1.35
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -1.84 0.98 1.35
vertex -1.9 0.98 1.2
vertex -1.84 0.82 1.2
endloop
endfacet
facet normal -0.86 -0.36 0.36
outer loop
vertex -1.84 0.98 1.35
vertex -1.84 0.82 1.2
vertex -1.8 0.87 1.35
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -1.8 0.87 1.35
vertex -1.84 0.82 1.2
vertex -1.69 0.76 1.2
endloop
endfacet
facet normal -0.36 -0.86 0.36
outer loop
vertex -1.8 0.87 1.35
vertex -1.69 0.76 1.2
vertex -1.69 0.82 1.35
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex -1.69 0.82 1.35
vertex -1.69 0.76 1.2
vertex -1.54 0.82 1.2
endloop
endfacet
facet normal 0.36 -0.86 0.36
outer loop
vertex -1.69 0.82 1.35
vertex -1.54 0.82 1.2
vertex -1.58 0.87 1.35
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex -1.58 0.87 1.35
vertex -1.54 0.82 1.2
vertex -1.47 0.98 1.2
endloop
endfacet
facet normal 0.86 -0.36 0.36
outer loop
vertex -1.58 0.87 1.35
vertex -1.47 0.98 1.2
vertex -1.54 0.98 1.35
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex -1.47 0.98 1.2
vertex -1.54 0.98 1.05
vertex -1.58 1.08 1.05
endloop
endfacet
facet normal 0.86 0.36 -0.36
outer loop
vertex -1.47 0.98 1.2
vertex -1.58 1.08 1.05
vertex -1.54 1.13 1.2
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex -1.54 1.13 1.2
vertex -1.58 1.08 1.05
vertex -1.69 1.13 1.05
endloop
endfacet
facet normal 0.36 0.86 -0.36
outer loop
vertex -1.54 1.13 1.2
vertex -1.69 1.13 1.05
vertex -1.69 1.19 1.2
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex -1.69 1.19 1.2
vertex -1.69 1.13 1.05
vertex -1.8 1.08 1.05
endloop
endfacet
facet normal -0.36 0.86 -0.36
outer loop
vertex -1.69 1.19 1.2
vertex -1.8 1.08 1.05
vertex -1.84 1.13 1.2
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -1.84 1.13 1.2
vertex -1.8 1.08 1.05
vertex -1.84 0.98 1.05
endloop
endfacet
facet normal -0.86 0.36 -0.36
outer loop
vertex -1.84 1.13 1.2
vertex -1.84 0.98 1.05
vertex -1.9 0.98 1.2
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -1.9 0.98 1.2
vertex -1.84 0.98 1.05
vertex -1.8 0.87 1.05
endloop
endfacet
facet normal -0.86 -0.36 -0.36
outer loop
vertex -1.9 0.98 1.2
vertex -1.8 0.87 1.05
vertex -1.84 0.82 1.2
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -1.84 0.82 1.2
vertex -1.8 0.87 1.05
vertex -1.69 0.82 1.05
endloop
endfacet
facet normal -0.36 -0.86 -0.36
outer loop
vertex -1.84 0.82 1.2
vertex -1.69 0.82 1.05
vertex -1.69 0.76 1.2
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex -1.69 0.76 1.2
vertex -1.69 0.82 1.05
vertex -1.58 0.87 1.05
endloop
endfacet
facet normal 0.36 -0.86 -0.36
outer loop
vertex -1.69 0.76 1.2
vertex -1.58 0.87 1.05
vertex -1.54 0.82 1.2
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex -1.54 0.82 1.2
vertex -1.58 0.87 1.05
vertex -1.54 0.98 1.05
endloop
endfacet
facet normal 0.86 -0.36 -0.36
outer loop
vertex -1.54 0.82 1.2
vertex -1.54 0.98 1.05
vertex -1.47 0.98 1.2
endloop
endfacet
facet normal 0.38 0.16 -0.91
outer loop
vertex -1.54 0.98 1.05
vertex -1.69 0.98 0.98
vertex -1.58 1.08 1.05
endloop
endfacet
facet normal 0.16 0.38 -0.91
outer loop
vertex -1.58 1.08 1.05
vertex -1.69 0.98 0.98
vertex -1.69 1.13 1.05
endloop
endfacet
facet normal -0.16 0.38 -0.91
outer loop
vertex -1.69 1.13 1.05
vertex -1.69 0.98 0.98
vertex -1.8 1.08 1.05
endloop
endfacet
facet normal -0.38 0.16 -0.91
outer loop
vertex -1.8 1.08 1.05
vertex -1.69 0.98 0.98
vertex -1.84 0.98 1.05
endloop
endfacet
facet normal -0.38 -0.16 -0.91
outer loop
vertex -1.84 0.98 1.05
vertex -1.69 0.98 0.98
vertex -1.8 0.87 1.05
endloop
endfacet
facet normal -0.16 -0.38 -0.91
outer loop
vertex -1.8 0.87 1.05
vertex -1.69 0.98 0.98
vertex -1.69 0.82 1.05
endloop
endfacet
facet normal 0.16 -0.38 -0.91
outer loop
vertex -1.69 0.82 1.05
vertex -1.69 0.98 0.98
vertex -1.58 0.87 1.05
endloop
endfacet
facet normal 0.38 -0.16 -0.91
outer loop
vertex -1.58 0.87 1.05
vertex -1.69 0.98 0.98
vertex -1.54 0.98 1.05
endloop
endfacet
facet normal -0.46 -0.55 -0.7
outer loop
vertex -0.02 1.92 1.55
vertex -0.01 1.95 1.52
vertex 1.68 0.98 1.17
endloop
endfacet
facet normal -0.46 -0.55 -0.7
outer loop
vertex -0.02 1.92 1.55
vertex 1.68 0.98 1.17
vertex 1.67 0.94 1.2
endloop
endfacet
facet normal -0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex -0.01 1.95 1.52
vertex -0.02 1.92 1.55
endloop
endfacet
facet normal 0.85 -0.49 -0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.67 0.94 1.2
vertex 1.68 0.98 1.17
endloop
endfacet
facet normal 0.25 0.67 -0.7
outer loop
vertex -0.01 1.95 1.52
vertex 0.02 1.98 1.55
vertex 1.71 1.01 1.2
endloop
endfacet
facet normal 0.25 0.67 -0.7
outer loop
vertex -0.01 1.95 1.52
vertex 1.71 1.01 1.2
vertex 1.68 0.98 1.17
endloop
endfacet
facet normal -0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex 0.02 1.98 1.55
vertex -0.01 1.95 1.52
endloop
endfacet
facet normal 0.85 -0.49 -0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.68 0.98 1.17
vertex 1.71 1.01 1.2
endloop
endfacet
facet normal 0.46 0.55 0.7
outer loop
vertex 0.02 1.98 1.55
vertex 0.01 1.95 1.58
vertex 1.69 0.97 1.23
endloop
endfacet
facet normal 0.46 0.55 0.7
outer loop
vertex 0.02 1.98 1.55
vertex 1.69 0.97 1.23
vertex 1.71 1.01 1.2
endloop
endfacet
facet normal -0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex 0.01 1.95 1.58
vertex 0.02 1.98 1.55
endloop
endfacet
facet normal 0.85 -0.49 -0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.71 1.01 1.2
vertex 1.69 0.97 1.23
endloop
endfacet
facet normal -0.25 -0.67 0.7
outer loop
vertex 0.01 1.95 1.58
vertex -0.02 1.92 1.55
vertex 1.67 0.94 1.2
endloop
endfacet
facet normal -0.25 -0.67 0.7
outer loop
vertex 0.01 1.95 1.58
vertex 1.67 0.94 1.2
vertex 1.69 0.97 1.23
endloop
endfacet
facet normal -0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex -0.02 1.92 1.55
vertex 0.01 1.95 1.58
endloop
endfacet
facet normal 0.85 -0.49 -0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 0.97 1.23
vertex 1.67 0.94 1.2
endloop
endfacet
facet normal -0.25 0.67 -0.7
outer loop
vertex -0.02 1.98 1.55
vertex 0.01 1.95 1.52
vertex -1.68 0.98 1.17
endloop
endfacet
facet normal -0.25 0.67 -0.7
outer loop
vertex -0.02 1.98 1.55
vertex -1.68 0.98 1.17
vertex -1.71 1.01 1.2
endloop
endfacet
facet normal 0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex 0.01 1.95 1.52
vertex -0.02 1.98 1.55
endloop
endfacet
facet normal -0.85 -0.49 -0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.71 1.01 1.2
vertex -1.68 0.98 1.17
endloop
endfacet
facet normal 0.46 -0.55 -0.7
outer loop
vertex 0.01 1.95 1.52
vertex 0.02 1.92 1.55
vertex -1.67 0.94 1.2
endloop
endfacet
facet normal 0.46 -0.55 -0.7
outer loop
vertex 0.01 1.95 1.52
vertex -1.67 0.94 1.2
vertex -1.68 0.98 1.17
endloop
endfacet
facet normal 0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex 0.02 1.92 1.55
vertex 0.01 1.95 1.52
endloop
endfacet
facet normal -0.85 -0.49 -0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.68 0.98 1.17
vertex -1.67 0.94 1.2
endloop
endfacet
facet normal 0.25 -0.67 0.7
outer loop
vertex 0.02 1.92 1.55
vertex -0.01 1.95 1.58
vertex -1.69 0.97 1.23
endloop
endfacet
facet normal 0.25 -0.67 0.7
outer loop
vertex 0.02 1.92 1.55
vertex -1.69 0.97 1.23
vertex -1.67 0.94 1.2
endloop
endfacet
facet normal 0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex -0.01 1.95 1.58
vertex 0.02 1.92 1.55
endloop
endfacet
facet normal -0.85 -0.49 -0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.67 0.94 1.2
vertex -1.69 0.97 1.23
endloop
endfacet
facet normal -0.46 0.55 0.7
outer loop
vertex -0.01 1.95 1.58
vertex -0.02 1.98 1.55
vertex -1.71 1.01 1.2
endloop
endfacet
facet normal -0.46 0.55 0.7
outer loop
vertex -0.01 1.95 1.58
vertex -1.71 1.01 1.2
vertex -1.69 0.97 1.23
endloop
endfacet
facet normal 0.85 0.49 0.18
outer loop
vertex 0 1.95 1.55
vertex -0.02 1.98 1.55
vertex -0.01 1.95 1.58
endloop
endfacet
facet normal -0.85 -0.49 -0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.69 0.97 1.23
vertex -1.71 1.01 1.2
endloop
endfacet
facet normal -0.71 0.12 -0.7
outer loop
vertex 1.65 0.97 1.2
vertex 1.69 0.98 1.17
vertex 1.69 -0.97 0.82
endloop
endfacet
facet normal -0.71 0.12 -0.7
outer loop
vertex 1.65 0.97 1.2
vertex 1.69 -0.97 0.82
vertex 1.65 -0.97 0.85
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 0.98 1.17
vertex 1.65 0.97 1.2
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex 1.69 -0.97 0.85
vertex 1.65 -0.97 0.85
vertex 1.69 -0.97 0.82
endloop
endfacet
facet normal 0.71 0.12 -0.7
outer loop
vertex 1.69 0.98 1.17
vertex 1.72 0.97 1.2
vertex 1.72 -0.97 0.85
endloop
endfacet
facet normal 0.71 0.12 -0.7
outer loop
vertex 1.69 0.98 1.17
vertex 1.72 -0.97 0.85
vertex 1.69 -0.97 0.82
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.72 0.97 1.2
vertex 1.69 0.98 1.17
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex 1.69 -0.97 0.85
vertex 1.69 -0.97 0.82
vertex 1.72 -0.97 0.85
endloop
endfacet
facet normal 0.71 -0.12 0.7
outer loop
vertex 1.72 0.97 1.2
vertex 1.69 0.97 1.23
vertex 1.69 -0.98 0.88
endloop
endfacet
facet normal 0.71 -0.12 0.7
outer loop
vertex 1.72 0.97 1.2
vertex 1.69 -0.98 0.88
vertex 1.72 -0.97 0.85
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 0.97 1.23
vertex 1.72 0.97 1.2
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex 1.69 -0.97 0.85
vertex 1.72 -0.97 0.85
vertex 1.69 -0.98 0.88
endloop
endfacet
facet normal -0.71 -0.12 0.7
outer loop
vertex 1.69 0.97 1.23
vertex 1.65 0.97 1.2
vertex 1.65 -0.97 0.85
endloop
endfacet
facet normal -0.71 -0.12 0.7
outer loop
vertex 1.69 0.97 1.23
vertex 1.65 -0.97 0.85
vertex 1.69 -0.98 0.88
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex 1.69 0.97 1.2
vertex 1.65 0.97 1.2
vertex 1.69 0.97 1.23
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex 1.69 -0.97 0.85
vertex 1.69 -0.98 0.88
vertex 1.65 -0.97 0.85
endloop
endfacet
facet normal -0.71 0.12 -0.7
outer loop
vertex -1.72 0.98 1.2
vertex -1.69 0.98 1.17
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal -0.71 0.12 -0.7
outer loop
vertex -1.72 0.98 1.2
vertex -1.69 -0.97 0.82
vertex -1.72 -0.98 0.85
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.69 0.98 1.17
vertex -1.72 0.98 1.2
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex -1.69 -0.98 0.85
vertex -1.72 -0.98 0.85
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal 0.71 0.12 -0.7
outer loop
vertex -1.69 0.98 1.17
vertex -1.65 0.98 1.2
vertex -1.65 -0.98 0.85
endloop
endfacet
facet normal 0.71 0.12 -0.7
outer loop
vertex -1.69 0.98 1.17
vertex -1.65 -0.98 0.85
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.65 0.98 1.2
vertex -1.69 0.98 1.17
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.97 0.82
vertex -1.65 -0.98 0.85
endloop
endfacet
facet normal 0.71 -0.12 0.7
outer loop
vertex -1.65 0.98 1.2
vertex -1.69 0.97 1.23
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal 0.71 -0.12 0.7
outer loop
vertex -1.65 0.98 1.2
vertex -1.69 -0.98 0.88
vertex -1.65 -0.98 0.85
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.69 0.97 1.23
vertex -1.65 0.98 1.2
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex -1.69 -0.98 0.85
vertex -1.65 -0.98 0.85
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal -0.71 -0.12 0.7
outer loop
vertex -1.69 0.97 1.23
vertex -1.72 0.98 1.2
vertex -1.72 -0.98 0.85
endloop
endfacet
facet normal -0.71 -0.12 0.7
outer loop
vertex -1.69 0.97 1.23
vertex -1.72 -0.98 0.85
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal 0 0.98 0.18
outer loop
vertex -1.69 0.98 1.2
vertex -1.72 0.98 1.2
vertex -1.69 0.97 1.23
endloop
endfacet
facet normal 0 -0.98 -0.18
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.98 0.88
vertex -1.72 -0.98 0.85
endloop
endfacet
facet normal -0.28 0.65 -0.7
outer loop
vertex 1.67 -0.94 0.85
vertex 1.69 -0.97 0.82
vertex 0 -1.95 0.59
endloop
endfacet
facet normal -0.28 0.65 -0.7
outer loop
vertex 1.67 -0.94 0.85
vertex 0 -1.95 0.59
vertex -0.02 -1.92 0.62
endloop
endfacet
facet normal 0.86 0.5 0.12
outer loop
vertex 1.69 -0.97 0.85
vertex 1.69 -0.97 0.82
vertex 1.67 -0.94 0.85
endloop
endfacet
facet normal -0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex -0.02 -1.92 0.62
vertex 0 -1.95 0.59
endloop
endfacet
facet normal 0.43 -0.57 -0.7
outer loop
vertex 1.69 -0.97 0.82
vertex 1.71 -1.01 0.85
vertex 0.02 -1.98 0.62
endloop
endfacet
facet normal 0.43 -0.57 -0.7
outer loop
vertex 1.69 -0.97 0.82
vertex 0.02 -1.98 0.62
vertex 0 -1.95 0.59
endloop
endfacet
facet normal 0.86 0.5 0.12
outer loop
vertex 1.69 -0.97 0.85
vertex 1.71 -1.01 0.85
vertex 1.69 -0.97 0.82
endloop
endfacet
facet normal -0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex 0 -1.95 0.59
vertex 0.02 -1.98 0.62
endloop
endfacet
facet normal 0.28 -0.65 0.7
outer loop
vertex 1.71 -1.01 0.85
vertex 1.69 -0.98 0.88
vertex 0 -1.95 0.65
endloop
endfacet
facet normal 0.28 -0.65 0.7
outer loop
vertex 1.71 -1.01 0.85
vertex 0 -1.95 0.65
vertex 0.02 -1.98 0.62
endloop
endfacet
facet normal 0.86 0.5 0.12
outer loop
vertex 1.69 -0.97 0.85
vertex 1.69 -0.98 0.88
vertex 1.71 -1.01 0.85
endloop
endfacet
facet normal -0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex 0.02 -1.98 0.62
vertex 0 -1.95 0.65
endloop
endfacet
facet normal -0.43 0.57 0.7
outer loop
vertex 1.69 -0.98 0.88
vertex 1.67 -0.94 0.85
vertex -0.02 -1.92 0.62
endloop
endfacet
facet normal -0.43 0.57 0.7
outer loop
vertex 1.69 -0.98 0.88
vertex -0.02 -1.92 0.62
vertex 0 -1.95 0.65
endloop
endfacet
facet normal 0.86 0.5 0.12
outer loop
vertex 1.69 -0.97 0.85
vertex 1.67 -0.94 0.85
vertex 1.69 -0.98 0.88
endloop
endfacet
facet normal -0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex 0 -1.95 0.65
vertex -0.02 -1.92 0.62
endloop
endfacet
facet normal -0.43 -0.57 -0.7
outer loop
vertex -1.71 -1.01 0.85
vertex -1.69 -0.97 0.82
vertex 0 -1.95 0.59
endloop
endfacet
facet normal -0.43 -0.57 -0.7
outer loop
vertex -1.71 -1.01 0.85
vertex 0 -1.95 0.59
vertex -0.02 -1.98 0.62
endloop
endfacet
facet normal -0.86 0.5 0.12
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.97 0.82
vertex -1.71 -1.01 0.85
endloop
endfacet
facet normal 0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex -0.02 -1.98 0.62
vertex 0 -1.95 0.59
endloop
endfacet
facet normal 0.28 0.65 -0.7
outer loop
vertex -1.69 -0.97 0.82
vertex -1.67 -0.94 0.85
vertex 0.02 -1.92 0.62
endloop
endfacet
facet normal 0.28 0.65 -0.7
outer loop
vertex -1.69 -0.97 0.82
vertex 0.02 -1.92 0.62
vertex 0 -1.95 0.59
endloop
endfacet
facet normal -0.86 0.5 0.12
outer loop
vertex -1.69 -0.98 0.85
vertex -1.67 -0.94 0.85
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal 0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex 0 -1.95 0.59
vertex 0.02 -1.92 0.62
endloop
endfacet
facet normal 0.43 0.57 0.7
outer loop
vertex -1.67 -0.94 0.85
vertex -1.69 -0.98 0.88
vertex 0 -1.95 0.65
endloop
endfacet
facet normal 0.43 0.57 0.7
outer loop
vertex -1.67 -0.94 0.85
vertex 0 -1.95 0.65
vertex 0.02 -1.92 0.62
endloop
endfacet
facet normal -0.86 0.5 0.12
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.98 0.88
vertex -1.67 -0.94 0.85
endloop
endfacet
facet normal 0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex 0.02 -1.92 0.62
vertex 0 -1.95 0.65
endloop
endfacet
facet normal -0.28 -0.65 0.7
outer loop
vertex -1.69 -0.98 0.88
vertex -1.71 -1.01 0.85
vertex -0.02 -1.98 0.62
endloop
endfacet
facet normal -0.28 -0.65 0.7
outer loop
vertex -1.69 -0.98 0.88
vertex -0.02 -1.98 0.62
vertex 0 -1.95 0.65
endloop
endfacet
facet normal -0.86 0.5 0.12
outer loop
vertex -1.69 -0.98 0.85
vertex -1.71 -1.01 0.85
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal 0.86 -0.5 -0.12
outer loop
vertex 0 -1.95 0.62
vertex 0 -1.95 0.65
vertex -0.02 -1.98 0.62
endloop
endfacet
facet normal -0.3 0.64 -0.7
outer loop
vertex 1.67 1.01 1.2
vertex 1.69 0.98 1.17
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal -0.3 0.64 -0.7
outer loop
vertex 1.67 1.01 1.2
vertex -1.69 -0.97 0.82
vertex -1.71 -0.94 0.85
endloop
endfacet
facet normal 0.86 0.5 0.09
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 0.98 1.17
vertex 1.67 1.01 1.2
endloop
endfacet
facet normal -0.86 -0.5 -0.09
outer loop
vertex -1.69 -0.98 0.85
vertex -1.71 -0.94 0.85
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal 0.41 -0.58 -0.7
outer loop
vertex 1.69 0.98 1.17
vertex 1.71 0.94 1.2
vertex -1.67 -1.01 0.85
endloop
endfacet
facet normal 0.41 -0.58 -0.7
outer loop
vertex 1.69 0.98 1.17
vertex -1.67 -1.01 0.85
vertex -1.69 -0.97 0.82
endloop
endfacet
facet normal 0.86 0.5 0.09
outer loop
vertex 1.69 0.97 1.2
vertex 1.71 0.94 1.2
vertex 1.69 0.98 1.17
endloop
endfacet
facet normal -0.86 -0.5 -0.09
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.97 0.82
vertex -1.67 -1.01 0.85
endloop
endfacet
facet normal 0.3 -0.64 0.7
outer loop
vertex 1.71 0.94 1.2
vertex 1.69 0.97 1.23
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal 0.3 -0.64 0.7
outer loop
vertex 1.71 0.94 1.2
vertex -1.69 -0.98 0.88
vertex -1.67 -1.01 0.85
endloop
endfacet
facet normal 0.86 0.5 0.09
outer loop
vertex 1.69 0.97 1.2
vertex 1.69 0.97 1.23
vertex 1.71 0.94 1.2
endloop
endfacet
facet normal -0.86 -0.5 -0.09
outer loop
vertex -1.69 -0.98 0.85
vertex -1.67 -1.01 0.85
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal -0.41 0.58 0.7
outer loop
vertex 1.69 0.97 1.23
vertex 1.67 1.01 1.2
vertex -1.71 -0.94 0.85
endloop
endfacet
facet normal -0.41 0.58 0.7
outer loop
vertex 1.69 0.97 1.23
vertex -1.71 -0.94 0.85
vertex -1.69 -0.98 0.88
endloop
endfacet
facet normal 0.86 0.5 0.09
outer loop
vertex 1.69 0.97 1.2
vertex 1.67 1.01 1.2
vertex 1.69 0.97 1.23
endloop
endfacet
facet normal -0.86 -0.5 -0.09
outer loop
vertex -1.69 -0.98 0.85
vertex -1.69 -0.98 0.88
vertex -1.71 -0.94 0.85
endloop
endfacet
endsolid dial
```

### Links

[adaptorch.com](https://adaptorch.com) · [ORCID](https://orcid.org/0009-0006-2879-9514) · [Google Scholar](https://scholar.google.com/citations?user=3QymgisAAAAJ) · [npm](https://www.npmjs.com/package/open-multi-agent-kit)
