# Principles: many features, still simple

Mezzotint, the app this template came from, grew to thirty-odd milestones of features (search, organising, a
viewer, downloads, plugins, automation rules, encryption) and stayed a window a newcomer could find their way around
in the first five minutes. That didn't come from taste alone: each principle below is held by a pattern in the
code and a test that fails when someone forgets it. The first part is the philosophy; the second, the patterns,
what each one costs, and whether this template already has it.

## The philosophy

1. **One way to do each thing.** One table of actions, one path for changes, one evaluator for search, one layout
   for a grid, one highlight for "show me". A second way always drifts from the first, and then a user meets two
   behaviours under one name.
2. **Everything in reach, little on screen.** A feature that ships is reachable within a few clicks or a key, from
   the command palette and the menu, but it doesn't earn a toolbar button. Toolbars stay small and fixed; new and
   rare actions go in a More menu.
3. **Every setting is a design decision someone didn't make.** A new setting names who needs it and why a good
   default can't serve them; settings nobody touches are pruned.
4. **No hidden modes.** A key does the same thing whatever state the window is in, unless that state is on screen;
   where a mode can't be avoided it shows, and Esc leaves it.
5. **Every change can be taken back, through one door.** Undo works because nothing writes around it. Destructive
   things set aside first; real deletion is rare, named and confirmed.
6. **Nothing happens by itself.** No request, download or deletion without a click. A link that arrives from
   outside, a second launch, an automation: each waits for, or was set up by, the owner's own click. Features that
   fetch or cost something ship switched off.
7. **Say what the app will never do**, in public: no telemetry, no account, nothing installed or updated by itself,
   nothing sent without a click. A short list people can hold the app to, and a test of every change.
8. **Answer within 100 ms or show progress.** Every click shows something at once; work that takes longer says what
   it is doing; the UI thread never waits on disk or network.
9. **Plain words, one word per thing.** The person's words, not the code's. Sentence case, verbs on buttons, an
   error that says what happened and what to do.
10. **Help can't drift from the window**: the guide is Markdown on the website, but every label it bolds is checked
   against the code, keys come from the same table the window reads, and What's new is the changelog.
11. **Calm and private by default.** No pop-ups, no notifications, nothing personal in the title or the logs,
   motion that obeys "reduce motion", colour used sparingly.
12. **Fail clearly, lose nothing.** A file that doesn't read is an error, never replaced with a default; writes are
   atomic; bad input never panics.
13. **Measured, not felt.** Frame times, start-up, memory, binary size and clicks per task each have a budget a test
   holds. Screens are approved against copies.
14. **Every finding becomes a test**, a roadmap line or an upstream issue: never only a note.

## The patterns

Each pattern: what it is and why, the kind of test that guards it, and **Template**: whether gpui-stack has it
(*has it*) or a new app should add it (*add when...*).

### One way to do each thing

- **Action registry.** Every user action is one row: id, label, sentence, keys, icon, where it applies. Key
  bindings, the menu bar, toolbar tooltips, the palette, right-click menus and Settings' Keys all read it, and
  user key overrides are saved against its ids. A new action is a row first. Guard: every action listed or keyed,
  text in the app names keys only through the registry. Template: *has it* (ADR 0004).
- **One menu table for every system.** macOS draws a menu bar; Linux has none. Build both the Mac menu bar and an
  in-window menu (a button and F10) from one table, so a command added once reaches both. Guard: the in-window menu's
  rows compare equal to the table's. Template: the menu bar *has it*; the Linux menu, *add when* you ship on Linux
  to people who expect one.
- **One evaluator for search and filters.** The query's text is the source of truth: a filter bar edits the text
  and writes it back, saved searches store the text, and every list filters through one function (compiled to
  bound SQL parameters if there is a database; no user text in SQL). A second, simpler matcher lives only in
  tests, as the oracle. Guard: a property test of evaluator against oracle; a fuzz target on the parser. Template:
  the notes search is one pure function; *add* the rest when search grows fields.
- **One geometry per grid.** Layout is a pure function from sizes to rows; pointer hits, a drag box, the drop slot
  and scrolling read that one result, never a second calculation. Guard: unit tests on the pure layout; hit tests
  against it. Template: *add when* you have a grid.
- **One listing chokepoint for anything hidden.** If items can be hidden, archived or private, every listing the
  window shows goes through one filter, and each listing function is classified as filtered or not. Guard: a test
  that fails when a new listing hasn't picked a side; a marks file that won't read hides everything. Template: *add
  when* you add hiding.
- **Reuse the highlight.** A guided tour walks over the same named anchors and ring as a "show me" link, rather
  than a second overlay. Template: *add when* you add either.

### Reach without sprawl

- **Fixed toolbars and a More menu.** Each screen's toolbar holds its few essentials; new or rarely used actions go
  in its More menu (registry ids per row), never as another fixed button. If the owner may add buttons, the most a
  toolbar allows is measured, not guessed. Guard: every toolbar fits at the smallest supported width (1024 px) with
  the largest text size and the widest sidebar; titles truncate last. Template: *add* the fit test with your first
  real toolbar.
- **Reachability.** Every action is within 3 clicks (or 2 and a key) of where it applies; an exception names its
  reason. Guard: a test that walks from each place to each action. Template: *has it* (`nothing_buried`,
  `BURIED_OK`).
- **A palette that lists what works here.** The command palette lists the actions something on the focus path
  handles now, ranked by the typed words; actions that need an argument stay out with a reason. Template: *has it*.
- **Click budgets per user task.** Each task ("make a note and find it again") is a scripted walk with a budget
  of clicks and keys; raising one is a reviewed diff with a reason. Template: *has it* (`tools/qa/budgets.toml`).
- **Settings that fit.** Settings is a screen, not a dialog; changes apply at once (no OK button); each page fits
  one screen, and long lists stay folded until asked for. Guard: the approved screenshots. Template: *has it* for
  the pages it ships; keep it as pages grow.

### A settings budget

- **Every setting earns its place.** Each setting multiplies the states to test and asks the person to decide what
  the app should have decided (Things and Linear ship few settings on purpose). A new setting's review names who
  needs it and why no default serves them; the default is chosen, never "off because unsure". Guard: a review step
  in the plan of any change that adds one, and Settings' pages fitting one screen (the approved screenshots) as a
  hard ceiling.
- **Prune by evidence.** Mezzotint's usage diary, a dev-build-only, opt-in log of action ids and screen kinds (no
  data, every field a static string, a test that release builds refuse the feature), shows which settings and
  actions nobody touches; those go, or move behind the palette. Template: *add* the review step now; the diary
  *when* the app has daily users to learn from.

### No hidden modes

- **State that changes keys is visible.** A select mode, a field with the keyboard, a playing slideshow: each shows
  on screen (a bar, a ring, a badge), and its keys are the ones the visible surface suggests. A key never means two
  things depending on something the person can't see (Jef Raskin, *The Humane Interface*). Guard: the crawler presses
  Esc after every route and checks the window is back at the place it started; the overlay test presses every
  app-wide key with each dialog open and checks the screen behind didn't change. Template: the crawler's Esc check
  *has it*; *add* the overlay key test with your first dialog.
- **Esc leaves, and only the topmost.** Esc closes the topmost surface (menu, popover, dialog, field) and only
  that, never losing typed text silently. Template: *has it* in the `app-qa` heuristics.

### Every change can be taken back

- **One edit path with undo.** Every change is an `Edit` whose apply returns its inverse, through one
  `apply_edit` that runs it off the UI thread, records the inverse and says what it did in a toast. Undo is an
  ordinary edit, never a file copy. A bulk action is one edit and one undo step; so is whatever an extension or
  automation writes, collected and applied after it ends cleanly. Guard: the crawler runs every action that changes
  data and undoes it; the model test tracks undo depth. Template: *has it*.
- **Set aside before deleting.** Removing something moves it to a Trash with a timed purge, which is the app's one
  deletion by itself. A deletion with no undo ("Delete now", "Start over") is named as such, confirmed, and for the
  worst ones needs a typed phrase; test walkers never confirm them, and a lock or cover closes their dialog with
  nothing removed. Template: *add when* you delete the owner's data.

### Nothing happens by itself

- **Arrivals wait.** A URL scheme can be opened by any web page, and a second launch can carry anything: what
  arrives waits in the window until a click acts on it. Template: *has it* (ADR 0005).
- **Network on a click, to pinned hosts, off by default.** A model download, a plugin directory, an update check:
  each happens only on its own button or switch, to a pinned host, checked by size and digest where it is a file,
  with a const `ENABLED` that keeps it out until it is ready. Guard: a test that the knob pointing at a test server
  exists only in test builds. Template: *has it* for the update check; copy the pattern for any new fetch.
- **Background work is the owner's.** Slow work runs on `cx.background_spawn`, never on the UI thread; it pauses
  while a slideshow plays or the window is covered and stops at lock and quit. Automation reacts to arrivals only,
  never to its own edits, with a depth guard, so rules can't cascade. Guard: a hung-frame limit in the crawler.
  Template: *add* the hung-frame check with your first slow feature.

### Say what the app will never do

- **A public "never" list.** Five or six lines in the app's README (and its About page): no telemetry, no account,
  no cloud, nothing installed or updated by itself, nothing sent without a click (Obsidian and Signal publish
  theirs). It turns the defaults above into a promise people can check, and it is a review question for every
  change: does this break a line? Guard: each line maps to a test where one can exist (the update check off by
  default, no request without a click, no listening network socket). Template: *add*: write your own list when you
  rename the template (SETUP.md, "Make it yours", step 7).

### Answer within 100 ms or show progress

- **Feedback at once, progress past a threshold.** A click changes something on screen in the same frame (a
  pressed state, a row selected, a spinner); work that may take longer than about a second says what it is doing
  ("Searching…") and can be left. Disk, network and heavy work run on `cx.background_spawn`; a result for an older
  request never lands over a newer one. Guard: Mezzotint timed common actions on its 50,000-picture library until
  the result was drawn, asserting the UI thread was never held 50 ms, and the crawler fails a frame that hangs.
  Template: *has* the background rule; *add* the timed actions with the performance budgets below.

### Plain words

- **Copy lint.** Labels are checked for sentence case, `…` exactly on actions that open a
  dialog, and banned words with what to say instead. Mezzotint also checked verb-first buttons (with a list of
  nouns allowed) and **synonyms**: one word per thing, so "recovery key" can't also appear as "library key".
  Strings built at runtime (errors, toasts) are kept to the same words by hand. Template: *has* case, `…` and
  banned words; *add* verbs and synonyms when the vocabulary grows.
- **Errors in plain words.** An I/O error becomes "The disk is full", not an errno; a parser's position becomes the
  word it stopped at. Guard: fault tests read the message shown. Template: *add* with fault tests (below).

### Help that can't drift

- **The guide on the website, in Markdown.** Help used to be Rust: topics in a table, a Help screen with its own
  search, a What's new list. Mezzotint moved it to Markdown pages built into its website, as editors such as Zed
  do: edited and reviewed as prose, no rebuild of the app, and the window opens a page on a click through one
  opener. Template: *has it* (ADR 0007, `tools/site.py`, `site.rs`).
- **Labels the guide names exist.** A screen label the guide names is bold, and a test checks each bold label is a
  label the code draws, so a renamed button breaks the build, not the reader. Template: *has it*
  (`guide_labels_exist`).
- **Keys never written out in the app.** Text in the window names an action, `{key:<action id>}`, filled with what
  is bound now, overrides included; the guide writes the default keys. Template: *has* `fill_keys`.
- **Reference tables from tables.** A search syntax table comes from the parser's field list; a CLI page is checked
  against the CLI's commands. Template: *add when* you have either.
- **What's new is the changelog.** The website builds it from the conventional commits, each release led by a few
  lines for people written on the release pull request; after an update the app shows "Updated to <version>" once,
  with a link to them. Template: *has it*.

### Calm and private

- **No interruptions.** No notifications or pop-ups the owner didn't ask for; the window title stays the app's
  name; a tray or dock badge carries counts, never names (its state type has no string field to put one in).
  Template: *add when* you add a tray or dock.
- **Opt-in for anything that costs.** Features that fetch, index or run in the background start off.
- **Motion and colour.** Every animation obeys "reduce motion" and runs on the executor's clock; hover is
  style-only; colours come from the theme with every text pair held at WCAG AA, one accent used sparingly. Guard:
  contrast pairs over the theme file; a grep for `Instant::now` in view code. Template: *has* the clock rule,
  contrast pairs and hover rule; *add* reduce-motion with your first animation.

### Fail clearly, lose nothing

- **One writer, faultable.** Every file write goes through one module that tests can fault (full disk, I/O error,
  slow disk); writes are atomic. Guard: a test that no other module writes; fault tests that check nothing is lost
  and no half file remains. Template: *has it* (`fsio`, `store::write_atomic`).
- **Refuse, don't replace.** A file that doesn't parse is an error, never a default; unknown keys are kept on
  write; an imported file (a theme, say) is checked whole before any of it is used, and only what is allowed comes
  in. Template: *has it* for `prefs.json`; apply it to every new file.
- **Bad input never panics.** Parsers of anything from outside have fuzz targets with a seed corpus replayed in the
  normal suite. Template: *has it*.

### Measured, not felt

- **Screens against approved copies.** Every screen drawn offscreen in light and dark and compared with an approved
  PNG; a change is reviewed as a picture. Template: *has it* (ADR 0003).
- **Performance budgets on a big library.** A synthetic data set at the size you promise (Mezzotint: 50,000
  pictures), and benches that assert: frame median and worst, warm and cold start, memory after scrolling, and
  common actions timed until the result is drawn with the UI thread never held over 50 ms. Plus a binary size
  ceiling. Template: *add* once there is something big to draw.
- **Machine-independent tests.** Screens that don't depend on core count, the clock moved by the test, slow tests
  split one case per test. Template: *has it*; see [`lessons.md`](lessons.md).

### Every finding becomes a test

- **Tools that walk the window.** A control registry noted at paint lets a crawler click everything, a seeded
  monkey walk with shrinking, a model test compare the window with a small model, and accessibility checks see
  every control's name and Tab stop. Template: *has it* (ADR 0006, the `app-qa` skill).
- **Judgement on a schedule.** Before a milestone merges, a heuristic review of the approved screens (Nielsen's
  ten plus desktop checks), every severity 3-4 finding triaged before the merge. Once in a while, a "first five
  minutes" walk from a fresh start, and a hallway test: five people, five short tasks, watch for pauses, wrong turns
  and their own words for things, then the System Usability Scale. Template: the review and triage are in the
  `app-qa` skill; *add* the hallway test before a first release.
