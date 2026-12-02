# STEP 3 — the new line against the old (line/0.8.0 vs 6436aae3)

> **Update (owner decision, same day): the menu observer patch is DROPPED.**
> The module machine built `nsh-global-menu` on upstream v0.8.0's public API alone:
> `nsh_core::element::desktop::application_menu()` (reactive),
> `choose_application_menu_item(&MenuAction)` and
> `nsh_platform_linux::presenting_window()` — all three verified public at v0.8.0.
> K2b is reverted on the line (`cb49a40ab`), `up/menu-observer` is deleted, and the
> line carries exactly ONE series: the development surface.


Every file an A or D commit of the old line touched (154 commits, 173 files), diffed
mechanically between `6436aae3` and this line. Verdicts per file group; the per-commit
destinations are in PLAN-0.8.0.md.

## The mechanical picture

- **118 files byte-identical to upstream v0.8.0**: the line carries nothing there. Whatever
  the old line's commits did in them is either upstream's own now (the B and C classes, and
  the D rows marked DROP in the plan: frame batching in core, draw-ahead, sheet above
  keyboard, allowBackup, adaptive icons, coalesced pen samples, the RN handler aliases,
  MD5 publishing) or deliberately not carried (below).
- **38 files differ from both** — exactly the carried surface: the one carried patch series
  (the development surface in nsh-testing and the five platform crates), the version stamp (Cargo.toml) and the runner adaptation
  (the two workflow files). Nothing else differs. This is the proof the line is minimal.
- **1 file byte-identical to the old line** (nsh-platform-android/src/surface.rs): the fork's
  dev-surface file, new on upstream's tree — carried intentionally.
- **16 files exist only in the old line** — verdicts:

| File(s) | Verdict | Reason |
|---|---|---|
| SOCKET.md | REPLACED | the door inventory lives in docs/fork/PLAN-0.8.0.md's design |
| nsh-cli lib.rs, web_session.rs, android_launch.rs, development_launch.rs | REPLACED | the web route moves to CDP (upstream's own test_web drives web apps through CDP with trusted input and full page evaluation: no kit change needed, nsh-cli stays bin-only); the attach client is built elsewhere |
| nsh-core/element/device_auth.rs, DeviceAuth.java, examples/device-auth | MODULE | biometric/device auth becomes a native module downstream (owner decision); the kit carries nothing of it |
| Composition.java, CompositionTest.java | UPSTREAM PR | composition replay goes to upstream (d969849df, one-thing PR with its test); not carried meanwhile |
| nsh-platform-linux/global_menu.rs | REPLACED | the KDE global menu is the nshm module; the kit carries only the menu observer + activation entries (the menu observer patch) |
| nsh-platform-macos/pace.rs | DROP | upstream paces frames in core now (the #1600 batching); the platform file has no reason to exist |
| nsh-testing/snapshot.rs | DROP | owned snapshots are out of the carried doors' scope (the owner's engine-reads list); the old screen reads cover the plug |

## The #71 review checklist, on this line

- **Pen/touch coalesced samples**: PROVEN redundant — upstream's merge_move keeps the pending
  move's own samples verbatim (ops.rs), the ported pin test passes on v0.8.0. Nothing carried.
- **dev.html observer start**: upstream's web/dev.html is byte-identical in the line; upstream
  keeps sending `observer` and the page answers it — nothing lost, nothing carried.
- **adaptiveIcon**: upstream has icon.android natively; the old key's alias question belongs
  to the APP's manifest migration, not the kit (the line is upstream's here).
- **standalone_windows**: upstream's gpui test file is byte-identical in the line; the test
  stays as upstream has it (ignored upstream-side). Not carried: the gpui plug is outside
  the kit by owner decision.
- **android.allowBackup**: upstream honours it (proven in the evidence round). Nothing carried.
- **Window identity / off-desktop semantics**: upstream's, untouched — no compat expectations
  of ours exist on this line.
- **Opcode numbering**: no fork opcodes exist on this line at all (device auth is a module,
  ClearSelection upstream's own). The rule stands for future additions: fork additions take
  numbers upstream does not use, from the top down, named as fork additions.
- **The 61 test functions of the old line**: accounted per area in the plan tables — the
  doors' tests are re-homed in the carried series (the screen reads' tests, the surface-hook
  test, the menu lookup test); the feature tests guard behaviours upstream now owns and tests
  itself (allowBackup, patched sources, foreign archives, the Taffy pin, merged moves —
  verified passing on v0.8.0 in the evidence round); the device-auth and composition tests
  move to the module and the upstream PR respectively.
- **Version string**: `0.8.0+hexuria.1` — build metadata, accepted by cargo, visible in
  `nsh --version`.
