# PR: up/dev-surface-windows (stacks on up/dev-surface-testing)

**Title:** windows: The in-process development surface, behind feature dev

**Body:**

The Windows wiring of the development surface (`up/dev-surface-testing`),
behind feature `dev`, no behaviour change when unused: surfaces opening offer
themselves to the hook; an attached surface hands out its native driver and a
way onto its thread, its window, hit testing, focus and menu, whether the
engine has laid it out at its window's size, and forwards frames and engine
resets into the attachment's model.

**How tested:** on Windows the branch compiles with and without `dev`;
478 tests pass with `dev`.

## Public API

nsh-platform-windows, feature `dev`: the development surface and its reads.
