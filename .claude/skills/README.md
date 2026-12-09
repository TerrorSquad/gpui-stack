# Agent skills

Project skills every Claude Code session in this repository can load. Load the matching one before such work, and
name it in an agent's brief; `CLAUDE.md` wins where they differ.

| Skill | Source | Licence | Load it for |
|---|---|---|---|
| `gpui-kit` | [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit) `skills/gpui-kit`, commit `ae40691abc`, copied unchanged | Apache-2.0 (`LICENSE-APACHE` at the repository root) | GPUI and gpui-kit code: components, state, actions, focus, overlays, async, tests |
| `gpui-kit-design-guides` | same repository, `skills/gpui-kit-design-guides`, copied unchanged | Apache-2.0 | Any screen, layout, copy or UI review |
| `app-qa` | this template | MIT OR Apache-2.0 | Checking or reviewing screens, reading a failing QA test, triaging findings, exploratory sessions |
| `app-kickoff` | this template | MIT OR Apache-2.0 | A new app from an idea: vision, the name check, the backlog, milestones and the roadmap, before the repository exists |

Update the upstream ones by copying them again, never by editing them here.

## Not included: install them yourself

Zed's GPUI skills are worth having but are not redistributed here (their licence terms are Zed's, not this
template's). Copy them from Zed's repository into `.claude/skills/`:

```sh
git clone --depth 1 https://github.com/zed-industries/zed /tmp/zed
cp -R /tmp/zed/.agents/skills/gpui-test /tmp/zed/.agents/skills/gpui-bench .claude/skills/
```

- `gpui-test`: writing or debugging `#[gpui_kit::test]` tests (seeds, iterations, parked tasks).
- `gpui-bench`: benchmarks and frame-time work (`gpui::bench`, `BenchAppContext`).

Version caveats: the gpui-kit skills follow gpui-kit's main branch while the workspace pins gpui-kit 0.11.0; when a
guide names an API that doesn't compile here, the pinned crate wins. Zed's skills are written for Zed's own
workspace; tests here use `#[gpui_kit::test]`, the same macro re-exported.

## Using the template's skills before a repository exists

`app-kickoff` runs before there is a repository to hold it. Link the template's own skills into your personal
skills folder once per machine (`ln -s ~/Projects/gpui-stack/.claude/skills/{app-kickoff,app-qa} ~/.claude/skills/`).
