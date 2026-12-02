# PR: up/dev-surface-testing (from upstream main)

**Title:** testing: Read a mounted screen, snapshot it remotely; a surface hook

**Body:**

An app that embeds a Native Shell surface in process — a host window with its own
chrome around it, a development shell, an agent driving the app it embeds —
cannot reach what the surface's engine built: the mount batches flow into the
platform's private mounter, and nothing tells the host a surface opened. The
`Scene`/`Native` traits and `Model` exist for exactly this shape of driver, but
nothing public hands a live surface to them.

This is the engine side, in `nsh-testing` only, read-only and inert until used:

- `Screen::mounted` / `children` / `stack_screens` with the read-only
  `MountedView` / `MountedSpan`: a view as it was mounted (kind, parent, events,
  testID, label, text, frame, input text, accessibility props), `None` once
  detached; the children in mounting order. `mounted` follows the mount model:
  a `Remove` detaches (the node is kept for re-insertion), only a `Delete`
  drops it.
- `Screen::keymap` / application menu as installed by the batches.
  `Screen::mounted(ROOT)` reads the root as the mount items aimed at it
  built it, not a static default.
- `snapshot.rs`: the owned wire form of a mounted screen (views, keymap,
  application menu), without runtime objects or menu images — a remote exact
  scene needs the whole screen over the wire, where the partial accessibility
  tree cannot serve.
- `Model::screen` reads the screen the applied batches built, `Model::frame`
  reports a requested animation frame, and the model resets for an engine
  replacement and answers the snapshot.
- `SceneQuery::ScreenSnapshot` carries the snapshot over the dev protocol.
- `set_surface_hook` registers once; a surface opening offers itself through
  `OpenedSurface` and keeps what the hook answers (`SurfaceAttachment`: the
  `Model` the tool mirrors the screen into, plus the tool's guard).

No behaviour change when unused: every addition is a read or a hook nobody
calls. Per-platform PRs wire each platform's surfaces to it.

**How tested:** `cargo test -p nsh-testing` — new tests pin the reads
(`the_mounted_screen_reads_what_the_batches_built`,
`a_closed_view_is_no_longer_mounted`) and the hook
(`a_surface_hook_attaches_to_the_surfaces_hosts_open`: registration once,
attachment, refusal of a foreign surface).

## Public API

nsh-testing: `Screen::mounted`, `children`, `stack_screens`, `keymap`,
`app_menu`; `MountedView`, `MountedSpan`; `Model::screen`, `frame`, `reset`;
feature `agent`: `set_surface_hook`, `surface_opened`, `OpenedSurface`,
`SurfaceAttachment`, `ScreenSnapshot` and its view/keymap/menu snapshots.
nsh-dev: `SceneQuery::ScreenSnapshot`.
