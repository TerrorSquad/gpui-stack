---
name: app-kickoff
description: >-
  Use when starting a new app or product from an idea: brainstorming what to build, naming it, writing features,
  prioritising them into milestones or a roadmap, or planning "from idea to first release" before a repository
  exists ("I want to build an app for X", "plan the roadmap for my new app", "what should v1 of X be", "let's
  brainstorm app ideas"). Not for planning one feature or one milestone of an existing app (superpowers:writing-plans).
---

# App kickoff: from an idea to a roadmap

Turns an idea into four files a solo developer can build from, held to `docs/principles.md` (fast, simple,
intuitive, private). Each stage ends in a file and, when the owner is there, a stop for their answers.

**The one rule: the name is checked before it is used anywhere.** A name goes into crate names, the app id, the URL
scheme, on-disk labels and the site; a clash found after the first release means renaming all of it, and the
on-disk labels can never change. A name the owner already gave is a candidate, not a decision.

## Where the files go

`<notes>/<app>/`, where `<notes>` is the owner's private notes repository (TerrorSquad's is
`~/Projects/drafting-table`; ask if unknown). Never inside the app's public repository.

## The stages

Work them in order. With the owner present, ask one question at a time and stop at the end of each stage for their
answer. When told not to ask ("decide yourself", "I'm in a hurry"), still do every stage: decide, and write each
decision into the **Owner decides** list of the file, with your pick and the alternative.

### 1. `vision.md`

In this order:
1. **For whom**: one person, concretely (what they use today, what annoys them).
2. **The tasks**: the three or four things the app must make effortless, each a sentence starting with a verb.
3. **Why better**: for that person, against the two or three apps they would otherwise use (name them; look them up).
   If this line is weak, say so and stop: a cheap stop is a good outcome.
4. **Promises**: what the app will never do (no account, no telemetry, nothing sent without a click, ...), each one
   something a test could hold.
5. **The name check** (below), with its results.
6. **Owner decides**.

### The name check

Search, and write what each found:
- `<name>.com`, `.app`, `.dev` (who holds them), GitHub repositories and organisations, crates.io;
- the app stores and a web search for `<name> app` and `<name> software`;
- the trademark registers (EUIPO eSearch, USPTO) in software classes 9 and 42.

A product of the same name in the same space, or a registered mark in class 9 or 42, rules it out: propose three
alternatives that pass the same checks. Without web access, write the checks as **not done** in **Owner decides**,
and tell the owner the name must not be used until they are.

### 2. `backlog.md`

Brainstorm wide (the competitors' feature pages and docs, the person's day, the tasks' edges), then write every idea
as a line the owner ticks:

```
- [ ] **Resume where you left off** (S, ★★) — reopening an episode plays from the second it stopped; check: quit mid-episode, relaunch, press Play; from: Overcast.
```

- Size S (a day), M (days), L (a week or two), XL (a milestone). Moat ★ (others have it), ★★ (few do it well), ★★★
  (hard to copy, or only possible here). Source: a competitor, or `new`.
- **check:** what a person does and sees when it works. Every ticked line has one, features the template
  already gives included: in this app it still has to work, and the check is how its milestone knows. A line
  ticked later gets its check then.
- Pre-tick (`[x]`) only what the tasks in `vision.md` need. Group by area.
- Hold each against the principles, and say beside it when one bites: a second way to do something, a new setting, a
  background action, a request without a click.

### 3. `roadmap.md`

From the ticked lines only. A table of milestones first, then each milestone:

```
## M1: <name>

**Goal:** one sentence a person would notice.
- **Items:** backlog lines, by name.
- **Depends on:** earlier milestones.
- **Settle in the plan:** the decisions its plan must make first (an ADR when they shape the code or the data on disk).
- **Screens:** new or changed.
- **Done when:** the items' checks pass, `mise run check` is green, the screens are approved, and the QA review
  (app-qa) has triaged every severity 3-4 finding.
```

- 5 to 8 items each, 1 to 2 days of agent work.
- **M1 is the smallest app the person would actually use for one of the tasks**, end to end. A skeleton, a window or
  a spike is part of M1, never a milestone of its own.
- Then the foundations later milestones build on (the action registry, undo, the data format and its migrations),
  then the moat, then the rest; going public and size/speed budgets last.
- End with **Not now**: every unticked line and every deferred idea, one line each.
- Mark the riskiest unknown and the milestone that settles it first.

### 4. Hand-off

Tell the owner: the name's status, the **Owner decides** items, and the next step: once the name is cleared, create
the repository from gpui-stack (`SETUP.md`, `tools/rename.sh`), then write M1's plan with superpowers:writing-plans.

## Red flags

| Thought | Instead |
|---|---|
| "The owner already named it" | A given name is a candidate. Run the check. |
| "They said don't ask, so I'll skip the decisions list" | Decide, and list every decision under **Owner decides**. |
| "M0: skeleton tonight" | Fold it into M1; M1 is used, not shown. |
| "Every feature goes in v1" | The owner ticks the backlog; the roadmap holds only ticked lines. |
| "Tests come later" | Every backlog line has a check; every milestone a Done when. |
