# PLAN: the 0.8.0 line

How hexuria/nsh rebuilds its line from clean upstream **v0.8.0** (`9a8afffa7`). The old line
(`6436aae3`, base v0.6.0) is reference only. Direction: upstream NSH used directly; the only thing
we maintain is the nsh-gpui-agent plug; whatever the kit lacks becomes a pull request to
longbridge/nsh or lives outside the kit (an nshm or the app's crate).

Method: `B=$(git merge-base 6436aae3 v0.7.2)` = `554163758`; `git log --no-merges B..6436aae3` = 200
commits, classified mechanically (patch-id match against v0.8.0, subject match, then areas/subjects)
and reviewed by cluster:

- **A — doors: 89** commits (user's count 88; the delta is `afae67f7a`, a merge-resolution commit
  counted here as a door-series member and destined DROP).
- **B — backports already upstream: 30** (26 exact patch-id matches + 4 subject-only matches).
  Not carried.
- **C — ours upstream merged: folded into B here** — a patch upstream took in any form is upstream's
  now either way; none of the 30 carries a remaining fork delta we still need (spot-checked the
  largest). If STEP 3's tree diff proves one wrong, it moves here and is re-applied.
- **D — app features/fixes: 65** rows below. The user's count was 47; the 18-row delta is fork
  test/harness plumbing I classified E where it matters (Taffy pin, pen backports, compat fixes —
  marked E in the table) plus small cleanup rows. Every D row has a destination regardless.
- **E — fork plumbing: 16.** Not carried. Noted exceptions the review flagged: the Windows CI
  short-cargo-home junction and rustc-retry (upstream problem upstream hasn't fixed — candidates for
  one upstream CI PR, but CI is ours to run, so they may simply not be needed if we no longer carry
  a long-lived fork).

## The doors: the smallest surface, and the one upstream PR

Upstream v0.8.0 facts (verified in-tree):

- `nsh-testing` exports **pub traits `Scene` and `Native`**, `Agent::new(scene, native)`, `Model` —
  the semantic driving interface. `nsh test --attach` (`crates/nsh-cli/src/test_attach.rs`) speaks a
  websocket protocol (`nsh-dev/src/protocol.rs`, PROTOCOL_VERSION 2) to a dev host **the CLI itself
  started**. `Native` covers bounds/scroll-room/insets per node; `Scene` covers the semantic tree
  queries, batch counting, errors, menus, dialogs.
- There is **no surface hook, no `mounted`/`children` accessor, and no public platform surface type
  on any platform** (owner-verified, re-verified here). The per-platform implementations of the
  test scene exist but are private to the host/test harness.

**Answer to the owner's question, per door** (the table's last column has the per-row version):
upstream's attach protocol is **out-of-process**: it drives a host the CLI spawned. The plug embeds
NSH inside the gpui app in-process — there is no dev server, no CLI, no websocket. So for every
in-process door the answer is **no**: the protocol cannot substitute. What *can* ride the protocol
is only the vocabulary of semantic steps/queries (marked PARTIAL where a door's data overlaps what
`Scene`/`Native` already model). The real question is therefore not the protocol but the
implementation behind it: upstream already has, per platform, code that answers `Scene`/`Native`
for a live surface — it is just not reachable.

**The smallest surface** — one upstream PR, working title
*"testing: a stable development surface for embedded agents, behind feature `dev`, no behaviour change when unused"*:

1. Per platform, one public type or trait object behind `feature = "dev"` that a host view/surface
   hands out (iOS `NshAppView`, Android `NshView`, macOS/Windows/Linux embedded views): call it the
   dev surface. It implements — or hands out an implementor of — `nsh-testing`'s `Scene` and
   `Native` for that surface, reusing the implementations upstream's own test harness already has.
2. A **surface-open hook**: one registration point per platform (a closure the host calls when a
   surface opens) so the embedding agent learns of surfaces without polling. Behind the same feature.
3. `nsh-testing`'s `Screen::mounted`/`children` and the keymap/menu reads — these are engine-side
   reads, platform-independent, already written once; they join the same feature.
4. Nothing else: no opcode additions, no event-table changes, no behaviour when the feature is off.

Everything else the fork's doors did — native-driver access, hit-test, input synthesis, file drop,
edit-menu state, key-command dispatch, app-window enumeration, error handlers — is platform
particulars the plug consumes through the same dev surface object rather than through 88 separate
accessors. The PR is one thing because the surface is one thing; the fork's per-platform accessor
series becomes the PR's per-platform implementation commits. If upstream wants it smaller, the
fallback order is: (1) engine-side reads + surface hook first, (2) platform implementations one PR
per platform after.

## The Linux global menu as a module (owner decision)

Owner decision: the KDE Global Menu / tray-availability / registrar work (~24 commits) is published
as an **nshm**, not carried, not upstreamed. What it needs, honestly:

- **Works from a module as-is**: the DBus registrar client, the bus-name watching, the X11
  tie/untie bookkeeping, the EventGroup click bookkeeping — all pure host-side code any Rust crate
  can do. The availability queries (`Tray.available()`, menu-in-global-bar) are read-only system
  facts.
- **Needs kit internals today**: (a) the **content of the application menu** — it lives in the
  engine (`desktop::MenuItem` trees set via JS) and a module cannot observe it; the fork plumbed it
  through nsh-js/nsh-engine internals. (b) **EventGroup click dispatch** — a clicked global-menu
  item must fire the same JS callbacks a local menu would; the dispatch entry is engine-internal.
  (c) Per-surface menu tracking — which surface's menu is exported.
- **The smallest upstream change that would allow it** (one-thing PR):
  *"desktop: notify a registered observer of application-menu changes and route external menu activations"*
  — a `#[cfg(feature)]`-free, tiny observer: `set_menu_observer(fn)` or a trait object on the
  engine/surface, called when the menu tree changes, plus one public entry to dispatch a menu
  activation by item id as if chosen locally. No global menu, no DBus, no platform code in upstream.
  With that, the entire module is downstream code. Until upstream takes it, the module needs the
  fork patch — i.e. this is the one D feature whose MODULE destination has a CARRY dependency;
  recommend: carry exactly that observer patch (small, semantics-preserving) and module everything
  else.

> **Update: the menu observer is NOT needed — upstream v0.8.0's public API suffices**
> (`application_menu()` reactive, `choose_application_menu_item`, linux `presenting_window()`).
> The KDE global menu is a pure module; the line carries only the development surface.

## Destination tables

Destinations: **DROP** (upstream v0.8.0 already does it or it is obsolete) · **UP** (prepare as
branch `up/<topic>` on hexuria/nsh from upstream main, with tests; the owner opens the PR) ·
**UP-CHECK** (probably UP, but must first be verified still missing/broken in v0.8.0) ·
**DROP-CHECK** (probably DROP, verify before discarding) · **MOD** (nshm or the app's crate) ·
**PLUG** (into nsh-gpui-agent over public API) · **CARRY** (private patch on the kit — with the
reason no public API suffices).

### A — the doors (89)

| hash | subject | lines | dest | why / attach-protocol answer |
|---|---|---|---|---|
| `9e88a8f6f` | testing: Expose the views a screen mounted | +178/-1 | UP | dev-surface PR — testing-side accessors (Screen::mounted/children, keymap/menu reads, model reset, frame notifications); rides ON the one dev-surface PR. Attach-protocol: NO — the protocol drives a host the CLI started out-of-process; these expose in-process engine state the plug reads directly. |
| `842aff592` | testing: Expose a screen's keymap and application menu | +2/-2 | UP | dev-surface PR — testing-side accessors (Screen::mounted/children, keymap/menu reads, model reset, frame notifications); rides ON the one dev-surface PR. Attach-protocol: NO — the protocol drives a host the CLI started out-of-process; these expose in-process engine state the plug reads directly. |
| `d0868b298` | testing: Read the screen a host's model holds | +7/-0 | UP | dev-surface PR — testing-side accessors (Screen::mounted/children, keymap/menu reads, model reset, frame notifications); rides ON the one dev-surface PR. Attach-protocol: NO — the protocol drives a host the CLI started out-of-process; these expose in-process engine state the plug reads directly. |
| `6dc32f5e1` | testing: Let a development tool attach to the surfaces a host opens | +74/-0 | UP | dev-surface PR — host surface enumeration/attachment. Attach: NO — this IS the in-process attach point the protocol lacks. |
| `b609258a5` | docs: Describe the doors this branch adds to v0.6.1 | +63/-0 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `87f685d40` | ios: Expose development surface native views | +45/-0 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `b8ac95005` | testing: Expose model reset for engine replacement | +10/-0 | UP | dev-surface PR — testing-side accessors (Screen::mounted/children, keymap/menu reads, model reset, frame notifications); rides ON the one dev-surface PR. Attach-protocol: NO — the protocol drives a host the CLI started out-of-process; these expose in-process engine state the plug reads directly. |
| `0816728ee` | ios: Notify tools when development surfaces open | +54/-0 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `827a0b1f2` | ios: Format surface doors and record their inventory | +16/-10 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `089981575` | cli: Let a tool built on the CLI attach to web development sessions | +1474/-1342 | UP | dev-surface PR — see note. |
| `bf16df8d1` | dev: Load registered scripts before development pages boot | +77/-1 | CARRY | dev.html boot scripts: small web-dev-server patch; upstream scope unlikely to take per-app script injection. Attach: NO. |
| `ce3cd7afb` | dev: Dispatch named steps to registered page handlers | +84/-6 | CARRY | named-step dispatch to page handlers: same web-dev surface. Attach: PARTIAL — upstream's protocol has steps but not this registry. |
| `81653c2f9` | dev: Let selected hosts observe their apps without test setup | +195/-10 | UP | observer sessions without test setup — candidate part of dev-surface PR; Attach: PARTIAL — upstream dev.html observer exists in 0.8.0 (check coverage). |
| `8b7020e1d` | testing: Expose owned snapshots of mounted screens and commands | +751/-3 | UP | dev-surface PR — testing-side accessors (Screen::mounted/children, keymap/menu reads, model reset, frame notifications); rides ON the one dev-surface PR. Attach-protocol: NO — the protocol drives a host the CLI started out-of-process; these expose in-process engine state the plug reads directly. |
| `c2ea9e1f4` | ios: Expose whether native views are mounted | +13/-6 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `a4997d1aa` | ios: Expose development connection notifications | +40/-2 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `72d9ef675` | ios: Expose mounted native views without retaining a borrow | +32/-18 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `ca714e1fb` | ios: Document native view and connection doors | +5/-2 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `71ae482fb` | testing: Expose frame notifications for mounted models | +9/-0 | UP | dev-surface PR — testing-side accessors (Screen::mounted/children, keymap/menu reads, model reset, frame notifications); rides ON the one dev-surface PR. Attach-protocol: NO — the protocol drives a host the CLI started out-of-process; these expose in-process engine state the plug reads directly. |
| `5d9c429c1` | linux: Expose development surfaces and mounted models | +114/-1 | UP | dev-surface PR — Linux surface/model/picking/shortcut/menu doors. Attach: NO. |
| `6abf33523` | linux: Expose mounted picking and shortcut lookups | +33/-0 | UP | dev-surface PR — Linux surface/model/picking/shortcut/menu doors. Attach: NO. |
| `7bbd166e4` | linux: Expose application menu contents and selection | +15/-0 | UP | dev-surface PR — Linux surface/model/picking/shortcut/menu doors. Attach: NO. |
| `7d140d394` | docs: Record Linux development surface doors | +7/-3 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `2cce2a8d0` | docs: Record the web doors in the socket inventory | +13/-7 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `68a4a99ec` | ios: Notify development observers when the engine starts | +11/-2 | UP | dev-surface PR — iOS surface doors (native view access, mount state, open notifications, engine-start notify). Attach: NO — protocol is semantic/out-of-process; the plug reads native view objects in-process. |
| `0ca457ef7` | android: Expose development surfaces | +96/-0 | UP | dev-surface PR — Android DevSurface. Attach: NO — same in-process reasoning. |
| `b824b2de9` | cli: Expose Android development host launches | +131/-5 | UP | dev-surface PR — Android dev host launch exposure; Attach: PARTIAL. |
| `2f09c6d1c` | android: Keep surface attachments on the UI thread | +15/-4 | UP | dev-surface PR. |
| `c78f44989` | cli: Expose the adb binary of an Android launch | +8/-2 | PLUG | adb-binary-of-launch: tiny; can live in the plug if upstream exposes launch metadata, else rides dev-surface PR. |
| `2f99b1d8f` | docs: Correct Android door measurements | +2/-2 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `6c24cda40` | cli: Generalize development host launches | +197/-128 | UP | dev-surface PR — generalized dev host launches. |
| `7248e26bf` | windows: Offer the surfaces a development host opens to a surface hook | +38/-0 | UP | dev-surface PR — Windows surface hook, native driver, window/hit-test/focus/menu, layout-state, frame forwarding. Attach: NO. |
| `0365612d3` | windows: Give a development surface its native driver and a way onto its thread | +24/-1 | UP | dev-surface PR — Windows surface hook, native driver, window/hit-test/focus/menu, layout-state, frame forwarding. Attach: NO. |
| `bdf6589c8` | windows: Expose a development surface's window, hit test, focus and menu | +61/-4 | UP | dev-surface PR — Windows surface hook, native driver, window/hit-test/focus/menu, layout-state, frame forwarding. Attach: NO. |
| `83d55e697` | windows: Tell whether the engine has yet to lay a surface out at its window's size | +62/-5 | UP | dev-surface PR — Windows surface hook, native driver, window/hit-test/focus/menu, layout-state, frame forwarding. Attach: NO. |
| `f306f3d0c` | docs: Record the Windows surface doors | +13/-1 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `d5764dc26` | windows: Forward development surface frames and engine resets | +25/-5 | UP | dev-surface PR — Windows surface hook, native driver, window/hit-test/focus/menu, layout-state, frame forwarding. Attach: NO. |
| `70a1e8004` | docs: Keep the shared query door descriptions | +0/-6 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `7b916cdb3` | docs: Count the cumulative Windows source changes | +1/-2 | DROP | SOCKET.md inventory documentation — the new line re-documents what survives in its own docs/fork/. |
| `8c973640c` | macos: Notify tools when surfaces open | +60/-2 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `3f86df846` | macos: Expose the native test driver | +4/-3 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `07ef475fc` | macos: Expose surface lookup | +8/-3 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `232263c2a` | macos: Expose input text and pads | +23/-2 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `e9e6616f0` | macos: Expose mounted view state | +56/-12 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `20509e9d3` | macos: Expose accessibility specifications | +58/-16 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `f67577206` | macos: Read surface key bindings | +11/-1 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `73801b1ca` | macos: Expose input routing | +12/-6 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `1417f9766` | macos: Expose window roots | +2/-2 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `d8db40225` | macos: Expose scrolling geometry | +3/-3 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `9917c443f` | macos: Expose text input focus | +3/-3 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `fe352c342` | macos: Expose synthesized input | +12/-9 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `b7f0536cc` | macos: Read the surface an app view runs | +6/-0 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `d09605e94` | macos: Read pending surface work | +7/-1 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `ab89cc835` | macos: Expose file dropping | +3/-3 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `e12512846` | macos: Read the surface owning a view | +11/-1 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `51f379dfe` | macos: Expose window lookup | +4/-4 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `56add34a0` | docs: Record macOS socket doors | +25/-2 | DROP | SOCKET.md inventory doc — superseded by docs/fork/ of the new line. |
| `c0075e67d` | macos: Pause an embedded app's frames and timers while it is unseen | +65/-3 | UP | PR "macos: Pause an embedded app's frames and timers while it is unseen" — embedding correctness/perf; upstream f15cc4a48 did it for Windows hidden windows, so the direction is upstream-accepted. Attach: NO. |
| `c89fc7f66` | macos: Let an embedding app hear its apps' errors | +9/-0 | UP | PR "Let an embedding app hear its apps' errors" (per platform). Attach: NO. |
| `7d683c601` | macos: Keep the surface's error handler outside development builds | +4/-3 | UP | same error-handler PR — ungated availability. Attach: NO. |
| `3635832a3` | windows: Take the keyboard back from web views when a step presses outside them | +10/-0 | UP | windows web-view keyboard step fix — benefits any embedded test. Attach: NO. |
| `bcd74f03c` | macos: Let run_app open its window without taking focus | +85/-14 | UP | PR part — run_app without taking focus (embedding). Attach: NO. |
| `3e87ab533` | macos: Let a hosted app view take the keys it binds ahead of its host, or after it | +141/-3 | UP | PR "hosted app view key precedence" — keys before/after host. Attach: NO. |
| `60e5894f0` | macos: Give a first hosted app every key while its text input is focused, but its host keys | +156/-19 | UP | same key-dispatch PR. Attach: NO. |
| `0d3fa9c72` | ios: Read the dev session from the held view state on reload | +12/-0 | UP | dev-surface PR — iOS dev session reload state. Attach: NO. |
| `9cecdfcf3` | linux: Expose AppView::set_error_handler | +19/-2 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `e18dcdafe` | windows: Expose AppView::set_error_handler | +19/-2 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `afae67f7a` | Resolve the door-context merges of the non-agent commits | +12/-275 | DROP | merge-resolution bookkeeping of the old line; the new line never merges, it re-applies. |
| `89bcea37e` | windows: Expose the focused input and key-command dispatch | +15/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `d99a053ca` | ios: Expose the focused input and key-command dispatch | +38/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `2fa323b94` | linux: Expose key-command dispatch and node focusing on DevSurfaceView | +20/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `11e084ecc` | macos: Expose key-command dispatch on Surface | +11/-3 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `a90040639` | linux: Expose the app's windows on DevSurfaceView | +54/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `0101c262a` | windows: Expose the app's windows on DevSurfaceRef | +41/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `cc99795dc` | macos: Expose the app's windows on Surface | +55/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `365864ba8` | macos: Compile the app-window accessors only with the dev feature (#32) | +4/-0 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `b0f924d56` | windows: Expose the focused input and key-command dispatch | +15/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `0208ad309` | ios: Expose the focused input and key-command dispatch | +38/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `f24bb123c` | linux: Expose key-command dispatch and node focusing on DevSurfaceView | +20/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `2613b650c` | macos: Expose key-command dispatch on Surface | +11/-3 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `dddabb0ff` | linux: Expose the app's windows on DevSurfaceView | +54/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `76fa167e3` | windows: Expose the app's windows on DevSurfaceRef | +41/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `1b97ef55f` | macos: Expose the app's windows on Surface | +55/-0 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `1bde58a81` | macos: Compile the app-window accessors only with the dev feature | +4/-0 | UP | dev-surface PR — macOS surface notify/lookup/driver/mounted-state/a11y/keybinds/input/geometry/app-window doors. Attach: NO. |
| `9cc550366` | core: Keep Command::SetSelection's public shape; the edit count rides a hidden SetSelectionAt (#55) | +116/-32 | UP | SetSelectionAt hidden-command door — test drivers need selection placement; candidate for dev-surface PR. Attach: PARTIAL (a step could carry it). |
| `71a2de7b6` | linux: Open text field menus for simulated secondary clicks (#68) | +248/-4 | UP | linux text-field menus for simulated clicks — testing door. Attach: NO. |
| `0f30629ee` | windows: Expose edit-menu state to development surfaces (#69) | +305/-18 | UP | dev-surface PR — platform door (focused input / key-command dispatch / app windows / error handler / input synthesis / file drop / window lookup / edit-menu state). Attach: NO — in-process native particulars the ws protocol cannot carry. NOTE the b0f92/0208a/f24bb/2613b/dddab/76fa1/1b97e series are rebased duplicates of the 89bce series — ONE implementation lands, not two. |
| `e717ffba6` | windows: Keep embedding error handlers in the joined surface | +2/-2 | UP | windows embedding error handlers — same error-handler PR. Attach: NO. |
| `6436aae3e` | gpui: Wait for a command’s keys in its window test | +6/-3 | DROP | gpui keymap test fix — upstream v0.8.0 rewrote these tests; verify equivalent coverage exists. |

### D — app features and fixes (65)

| hash | subject | lines | dest | why |
|---|---|---|---|---|
| `13cbba6fd` | engine: Log the frames that miss their budget and what they did | +188/-5 | DROP | upstream v0.8.0 has its own performance monitor behind `--fps` (crates/nsh-cli/src/run.rs) and the end-to-end jank benchmark 2be85c67e (#3373); the fork's monitor is redundant. Verify the upstream monitor covers the jank-line detail before deleting the fork notes. |
| `aa9346bd7` | macos: Toggle, clear and drag the performance monitor | +111/-33 | DROP | upstream v0.8.0 has its own performance monitor behind `--fps` (crates/nsh-cli/src/run.rs) and the end-to-end jank benchmark 2be85c67e (#3373); the fork's monitor is redundant. Verify the upstream monitor covers the jank-line detail before deleting the fork notes. |
| `378ff54bb` | engine: Sort a jank line's mount kinds with sort_by_key | +1/-1 | DROP | upstream v0.8.0 has its own performance monitor behind `--fps` (crates/nsh-cli/src/run.rs) and the end-to-end jank benchmark 2be85c67e (#3373); the fork's monitor is redundant. Verify the upstream monitor covers the jank-line detail before deleting the fork notes. |
| `83fdf6dfa` | core: Tell where a list's row starts with ElementRef::item_offset | +45/-0 | UP | one-thing PR "core: ElementRef::item_offset" — a list-row lookup any virtualized app can use; small public addition. |
| `18f5f42f7` | core: Type ElementRef::item_offset in Points | +4/-4 | UP | one-thing PR "core: ElementRef::item_offset" — a list-row lookup any virtualized app can use; small public addition. |
| `97f32b72c` | Keymaps: bind a menu's reserved keystroke; read a key event as the monitor does | +27/-4 | UP | PR "keymaps: bind a menu's reserved keystroke" — refinement of menu input. |
| `29727f28c` | core: accept onChangeText, onSubmitEditing, onPressIn and onPressOut as handler names | +6/-0 | DROP-CHECK | onChangeText etc. as aliases: check whether upstream v0.8.0 accepts these handler names; if not, decide: upstream's compat rule may reject React-Native aliases; may live in app-side wrapper instead (MODULE). |
| `55af6cd7f` | core: Hand onChangeText's handler the text, as React Native does | +79/-0 | DROP-CHECK | same cluster. |
| `de94c8484` | windows: Count the menu bar when resizing to a client size | +14/-2 | UP | windows client-area sizing corrections — bug fixes any app benefits from; one PR. Check whether v0.8.0's Windows rewrite already fixed (upstream did big Windows work in 0.8.0). |
| `da36b207b` | windows: Correct a resize by the client area the window gets | +43/-4 | UP | windows client-area sizing corrections — bug fixes any app benefits from; one PR. Check whether v0.8.0's Windows rewrite already fixed (upstream did big Windows work in 0.8.0). |
| `a347afb6e` | windows: Group the menu test imports; call the minimum window size approximate | +180/-4 | UP | windows client-area sizing corrections — bug fixes any app benefits from; one PR. Check whether v0.8.0's Windows rewrite already fixed (upstream did big Windows work in 0.8.0). |
| `e9252ebe7` | macos: Keep the lines canvases set their texts in | +128/-46 | DROP-CHECK | lines canvas retention — upstream rewrote macOS text; verify the failure mode still exists. |
| `8f8bbb11a` | macos: Draw content about to scroll into view ahead of time | +305/-1 | DROP | draw-ahead is upstream: 8b93abd53 "core: Make the content of a fast scroll ahead of it (#3782)" and 52755d0a6 editor rows-ahead (#3783). |
| `20cb30edd` | macos: Name the drawing of view contents on the jank line | +117/-4 | DROP | upstream v0.8.0 has its own performance monitor behind `--fps` (crates/nsh-cli/src/run.rs) and the end-to-end jank benchmark 2be85c67e (#3373); the fork's monitor is redundant. Verify the upstream monitor covers the jank-line detail before deleting the fork notes. |
| `4ed4099db` | macos: Name the Core Animation commit's time on the jank line | +79/-8 | DROP | upstream v0.8.0 has its own performance monitor behind `--fps` (crates/nsh-cli/src/run.rs) and the end-to-end jank benchmark 2be85c67e (#3373); the fork's monitor is redundant. Verify the upstream monitor covers the jank-line detail before deleting the fork notes. |
| `da5392b2a` | macos: Spread a batch that makes hundreds of views out of sight over frames | +763/-0 | UP-CHECK | batch spreading (hundreds of views over frames): not found in upstream; if still missing, one-thing PR "Spread large mount batches over frames". Verify against 0.8.0 first. |
| `19da95c00` | macos: Keep a batch's text pictures when waiting views go in ahead of it | +7/-0 | UP-CHECK | text-picture retention during batch spreading — rides the same PR if needed. |
| `e7462a476` | macos: Keep the performance monitor where a drag past an edge left it | +12/-5 | DROP | upstream v0.8.0 has its own performance monitor behind `--fps` (crates/nsh-cli/src/run.rs) and the end-to-end jank benchmark 2be85c67e (#3373); the fork's monitor is redundant. Verify the upstream monitor covers the jank-line detail before deleting the fork notes. |
| `b3a755dc3` | windows: Let a web view open the file page its app loaded there | +194/-0 | UP | one-thing PR "windows: Let a web view open the file page its app loaded there". |
| `adf51c704` | linux: Export the application menu to KDE Plasma's Global Menu | +670/-55 | MOD | nshm module (see the module analysis section). |
| `44f6bbecf` | desktop: Say whether the menu is in a global menu bar and whether a tray shows | +305/-39 | MOD | nshm module (see the module analysis section). |
| `eec80bdac` | linux: Carry out every item an EventGroup clicked in the Global Menu | +21/-4 | MOD | nshm module (see the module analysis section). |
| `b271e8e3e` | linux: Keep the Global Menu export with the surface that has a menu; watch bus names in one place | +102/-41 | MOD | nshm module (see the module analysis section). |
| `fc20a406c` | macos: Document the source-built debug host requirement | +124/-0 | DROP | doc-only; the v0.8.0 host build changed. |
| `78d662a86` | core: Collapse a nested if in on_key reservation | +4/-4 | DROP | style cleanup of code that may not exist upstream. |
| `059d88490` | macos: Clear the remaining clippy warnings in the platform crate | +66/-4 | DROP | clippy cleanup of fork-only code. |
| `5155ec0ab` | linux: Keep the Global Menu on the last-set menu, not the last surface | +199/-44 | MOD | nshm module (see the module analysis section). |
| `0958cbb5b` | linux: Resolve every EventGroup click against the menu the click saw | +78/-18 | MOD | nshm module (see the module analysis section). |
| `4c25364c3` | linux: Untie the previous window when the Global Menu export moves | +151/-2 | MOD | nshm module (see the module analysis section). |
| `b622cc098` | desktop: Say Tray.available() is false where an app embeds NSH | +8/-7 | MOD | nshm module (see the module analysis section). |
| `d77b553f9` | desktop: Say Tray.available() reads false at launch on Linux | +5/-3 | MOD | nshm module (see the module analysis section). |
| `234260749` | core: Count folded runs toward the node quota | +40/-1 | UP | core bug fix: folded runs vs node quota — one-thing PR. |
| `b78329acd` | core: Keep folded text when materialization hits the node quota | +48/-9 | UP | same folded-text PR. |
| `a6de0799e` | web: Give the browser's Menu and Tray stubs the availability methods | +10/-3 | MOD | nshm module (see the module analysis section). |
| `f21bc7561` | linux: Host tray availability on the watcher's registered host | +189/-9 | MOD | nshm module (see the module analysis section). |
| `44ac4d922` | windows: Report no tray in embedded views | +15/-2 | MOD | nshm module (see the module analysis section). |
| `0467d92db` | linux: End the global-menu export when the last menu is cleared | +45/-7 | MOD | nshm module (see the module analysis section). |
| `e481f9ed4` | js: Retire replaced app-menu callbacks one menu long | +89/-3 | MOD | nshm module (see the module analysis section). |
| `e4f8c8cf5` | linux: Untie the X11 window when the registrar refuses | +133/-41 | MOD | nshm module (see the module analysis section). |
| `d67f2ab38` | linux: Gate global-menu tests' exported asserts on the feature | +6/-0 | MOD | nshm module (see the module analysis section). |
| `38990d085` | js: Comment the safety of the menu-click test's QuickJS calls | +4/-0 | MOD | nshm module (see the module analysis section). |
| `ff2712680` | linux: Match a refused X11 registration to the tie it answered | +88/-13 | MOD | nshm module (see the module analysis section). |
| `f92830de6` | linux: keep the registrar's name unclaimed on non-X11 tests | +13/-11 | MOD | nshm module (see the module analysis section). |
| `561452a95` | linux: await the refused registration's reply in the late-refusal test | +23/-11 | MOD | nshm module (see the module analysis section). |
| `792996a21` | linux: skip the registrar tests by display backend, not a missing window | +32/-13 | MOD | nshm module (see the module analysis section). |
| `4a514ef74` | linux: release the registrar's name on every test exit | +37/-9 | MOD | nshm module (see the module analysis section). |
| `18b2a4e49` | linux: hold the registrar's name under the guard while it registers | +52/-55 | MOD | nshm module (see the module analysis section). |
| `049557732` | linux: Keep the global-menu feature without the removed agent deps | +4/-7 | MOD | nshm module (see the module analysis section). |
| `411a99e42` | cli: Carry the app's patches of nsh's Git sources into the generated workspace (#34) | +256/-12 | UP-CHECK | app patches of nsh git sources carried into generated workspace — dev-tooling fix; check if upstream 0.8.0 already handles patched sources. |
| `22a1b34b7` | cli: Let an Android app keep its data out of backup (#36) | +191/-6 | DROP | allowBackup is upstream: crates/nsh-cli/src/package.rs:416/459 documents `allowBackup` with app opt-out. |
| `8c78cfd6d` | cli: Commit an App Store Connect upload with the file's MD5 (#37) | +22/-5 | UP-CHECK | App Store Connect MD5 upload commit — check upstream. |
| `9fb1f7f80` | windows: A file dialog belongs to the app's window in front (#40) | +21/-4 | UP | one-thing PRs — windows file-dialog ownership/recent-items fixes; any app benefits. |
| `bf52b6fe7` | otp input: Keep fast typing in order (#39) | +603/-56 | UP | PR(s) "otp input" fixes: upstream HAS otp_input (805 lines vs fork 1078) — the fork's typing-order, cell selection/caret and paste fixes are real improvements any app benefits from. One PR per fix, each with its test. |
| `07313d52f` | otp input: Draw the selection on the cells and place the caret where taps land (#42) | +302/-12 | UP | PR(s) "otp input" fixes: upstream HAS otp_input (805 lines vs fork 1078) — the fork's typing-order, cell selection/caret and paste fixes are real improvements any app benefits from. One PR per fix, each with its test. |
| `57b0661a6` | android: Leave the navigation bar and the cutout's side to the app (#38) | +23/-0 | UP | PR "android: edge-to-edge control / navigation bar + cutout insets" — nothing in upstream android does this (grep empty); any app needs it for modern Android. |
| `150aa1722` | cli: An Android app's launcher icon in layers (nsh.json android.adaptiveIcon) (#41) | +390/-23 | DROP | adaptive launcher icons are upstream: android.rs tests an_adaptive_icon.../only_an_adaptive_icon... present at v0.8.0; migrate the app's nsh.json key to upstream's (alias decision belongs to the app). |
| `26d364611` | windows: Make the kit's Windows check pass on buwiz-next: the minimum-size constants and the workspace path test (#47) | +10/-3 | UP | windows client-area sizing corrections — bug fixes any app benefits from; one PR. Check whether v0.8.0's Windows rewrite already fixed (upstream did big Windows work in 0.8.0). |
| `6f2afaa8e` | otp input: Paste kept on the phones, a long press selects the code on Android, desktop clicks place the caret (replaces #45, #44, #43) (#46) | +1445/-14 | UP | PR(s) "otp input" fixes: upstream HAS otp_input (805 lines vs fork 1078) — the fork's typing-order, cell selection/caret and paste fixes are real improvements any app benefits from. One PR per fix, each with its test. |
| `17e51a8e9` | windows: a press's down and up are one main-thread turn (#60) | +40/-1 | UP | windows input correctness fix. |
| `d969849df` | android: Keep replayed compositions from retyping (#58) | +89/-4 | UP | PR "android: Keep replayed compositions from retyping" — IME correctness bug fix. |
| `c186d324c` | android: lift sheet panels once above the keyboard (#57) | +60/-1 | DROP | upstream e65e58d38 "sheet: Stand on the keyboard the same way on every platform (#3330)". |
| `c39ebd851` | windows: the file dialogs keep their files out of recent items (#63) | +77/-18 | UP | one-thing PRs — windows file-dialog ownership/recent-items fixes; any app benefits. |
| `cd5066418` | android: Ask the user to unlock with the device's biometric (#59) | +843/-44 | MOD | nshm with an Android platform part (BiometricPrompt): the fork implemented it as a device OPCODE, but a native module can show the prompt and return the result without any core change — no core/layout/render/backend need. Only the TSX-facing module API + per-platform native code. If a module cannot bridge the activity result, smallest upstream change: a public host-activity result hook. |
| `ea6157ce6` | windows: the image picker keeps its files out of recent items (#64) | +57/-9 | UP | one-thing PRs — windows file-dialog ownership/recent-items fixes; any app benefits. |
| `c47f05efb` | headless: Replace the selection on paste (#65) | +49/-12 | UP | headless/engine paste-selection correctness fix. |

## STEP-2 checklist mapping (from the nsh#71 review)

- pen/touch coalesced samples: upstream v0.8.0 exports `CoalescedSample` (crates/nsh-core/src/lib.rs);
  check `merge_move` keeps samples upstream before declaring ours redundant.
- the 61 test functions list: re-derived per re-applied commit — each UP/CARRY commit carries its own
  tests, nothing may silently vanish.
- dev.html observer start: upstream rewrote the dev server; check its observer path against
  `81653c2f9` before deciding.
- adaptiveIcon key: upstream has adaptive icons; the app migrates its key, no alias in the kit.
- standalone_windows test: check what upstream v0.8.0's gpui tests cover; the plug's needs move to
  the plug repo if not.
- android.allowBackup: upstream already honours it — nothing to do.
- Window identity: upstream semantics as decided in #71.
- version string: `0.8.0+hexuria.N` on the line branch only, if tooling accepts build metadata.

## Evidence round 1 (2026-12-02): checks settled, branches prepared

Settled by tests run on clean v0.8.0 (scratch tests `zz_*`, uncommitted; harness gap noted where
it is itself evidence):

| row | verdict | evidence |
|---|---|---|
| pen/touch coalesced samples (#71 checklist) | **DROP** | upstream v0.8.0 `merge_move` (crates/nsh-core/src/ops.rs:1478) keeps the pending move's own position and samples in `coalesced` verbatim — the fork's fix is upstream's shape already |
| RN handler names `29727f28c` `55af6cd7f` | **DROP** | upstream ops.rs:197-202: `ChangeText = "onChangeText" as "onChange"`, `SubmitEditing`, `PressDown`/`PressUp` same — both names accepted natively, payload `EventPayload::Text` documented |
| Taffy scroll-margin pin | **DROP** | ported pin test `zz_a_last_direct_child_s_bottom_margin_adds_scroll_room` **passes** on clean v0.8.0 (nsh-core unit tests) — upstream's Taffy keeps the bottom margin |
| OTP `bf52b6fe7` (typing order) | **DROP** | fork's burst tests ported to v0.8.0 **pass**: `a_burst_of_keys_keeps_its_order`, `a_key_during_the_rewrite_is_not_dropped`, `a_composition_mid_entry_drops_no_key` — upstream handles burst ordering (its own later otp work, 4ec4ee2b6 era) |
| OTP `07313d52f`/`6f2afaa8e` (selection, caret, paste) | **UP** | `zz_a_users_selection_is_not_pinned_away` **FAILS** on v0.8.0: upstream answers a user selection with `SetSelection{2,2}` pinning it away. Tap-on-cell caret placement fails structurally: no pressable over the cells, no `SetSelection` machinery in upstream's otp_input.rs. One upstream PR "otp input: keep the user's selection and place the caret from the cells", with the ported tests. Harness note: the tests needed `type_in_burst`/`input_selection` helpers the upstream harness lacks — the PR includes the small harness additions |
| 4 subject-only B rows (`af0d38666` `2428db615` `484e43863` `ed2f4c409`) | **B confirmed** | upstream has the same change by content, not just subject (verified `484e43863` vs upstream `bab871b45` line by line; all four carry upstream PR numbers) |
| batch spreading `da5392b2a`, text pictures `19da95c00` | **DROP** | upstream v0.8.0 core has `pace.rs`: "Views out of sight spread over turns" — the fork's macOS-side spreading is superseded by upstream's core-side design |
| `411a99e42` patched sources | **DROP** | upstream rust_app.rs handles the app's `[patch]` of nsh git sources structurally (rust_app.rs:45, 2134, 2221); final confirmation in STEP 3's tree diff |
| `8c78cfd6d` App Store MD5 | **DROP** | upstream publish_ios.rs:970-971 commits the MD5 checksum |
| `e9252ebe7` lines canvas | **DROP-CHECK (open)** | unresolved — needs a rendering comparison no Linux machine can run; deferred to the Mac machine |
| `57b0661a6` android nav bar/cutout | **UP — branch pushed** | `up/android-insets` from upstream main: WindowSetup extraction (upstream's JDK-test idiom) + WindowSetupTest; full java runtime compiles against android-35, test passes on JDK |
| `9fb1f7f80` windows dialog owner | **UP — branch pushed** | `up/windows-file-dialog-owner`: owner_of truth-table test; compile-unverified here (Windows-only crate) |
| `c39ebd851`+`ea6157ce6` recent items | **UP — branch pushed** | `up/windows-dialogs-recent-items`: real COM dialog read-back tests (the fork's own tests, ported); compile-unverified here |

Not yet settled (queued): `da5392b2a` fine detail (text pictures within pace.rs), the ElementRef
`item_offset` absence confirmation, `e9252ebe7` (needs the Mac machine).

## STEP-3 note

Before pushing the re-applied line, diff its tree against `6436aae3` for every file an A or D commit
touched; list anything existing only in the old line (hand-resolved merges `afae67f7a`,
`SetSelectionAt` `9cc550366`, compat expectations `2be365709`): kept/replaced/dropped with reason.

## Upstream commits after v0.8.0 the line carries

The line is the v0.8.0 tag plus these upstream commits, cherry-picked unchanged
(they are upstream's own code, not fork patches):

- `58f3605fc` textInput: Inserting autofill replacing text into a selection selects it (#3991) — the OTP selection work needs upstream's caret behavior.
- `ec910abcb` bundler: Let nsh run take modules that await at their top level (#3932) — the rust-exports example's app awaits its Rust module at the top level; the web test's bundler dropped the module.
- `37b09d308` bundler: Link nsh:rt on demand again in the app module (#4092) — the namespace receiver took `nsh:rt` whole, which the web CSP refuses; upstream's own fix for the rust-exports web module rendering nothing.

The CI pin beside them: `.github/workflows/compat.yml` checks out
`longbridge/nsh-compat` at `d85057ee8dbe007a3f27095b78e47e1581e3b308` (#75),
the commit the release froze against — nsh-compat is a moving target that
tracks upstream main and a v0.8.0 line cannot offer what main adds after the tag.
