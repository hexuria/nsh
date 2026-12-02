# PR: up/dev-surface-linux (stacks on up/dev-surface-testing)

**Title:** linux: The in-process development surface, behind feature dev

**Body:**

The linux wiring of the development surface (`up/dev-surface-testing`); behind
feature `dev`, as the platform's test wiring already is, with no behaviour
change when unused:

- A surface opening offers itself to the surface hook.
- `DevSurface`: the surface by key, thread-safe; `native()` hands out the
  surface's `LinuxNative` driver of `nsh-testing`'s public `Native`; `on_main`
  reads the mounted GTK widgets on the main thread (`DevSurfaceView`: the root
  widget, the containing window, the widget of a node).
- A surface with an attachment applies its batches into the attachment's model
  and resets the model when its engine is replaced; a surface nobody attached
  to costs nothing.

An embedder can then drive and read the app it hosts — automated walks of the
app's own UI in the app's own process — without a wire protocol or a second
process.

**How tested:** `xvfb-run cargo test -p nsh-platform-linux --features dev` —
`an_opening_surface_reaches_the_surface_hook` registers the hook, opens a
surface and finds the attachment on it.

## Public API

nsh-platform-linux, feature `dev`: `DevSurface`, `DevSurfaceView`.
