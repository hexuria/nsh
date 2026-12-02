# PR: up/dev-surface-android (stacks on up/dev-surface-testing)

**Title:** android: The in-process development surface, behind feature dev

**Body:**

The Android wiring of the development surface (`up/dev-surface-testing`),
behind feature `dev`, no behaviour change when unused: `AndroidSurface` — the
native driver, the display density, the surface's `NshView` and the Java VM —
is offered to the surface hook as the surface opens, with attachments kept on
the UI thread.

**How tested:** compiles for the Android target with and without the feature;
verification on an Android machine/emulator.

## Public API

nsh-platform-android, feature `dev`: `AndroidSurface`.
