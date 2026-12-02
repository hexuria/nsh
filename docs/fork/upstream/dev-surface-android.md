# PR: up/dev-surface-android (stacks on up/dev-surface-testing)

**Title:** android: The in-process development surface, behind feature dev

**Body:**

The Android wiring of the development surface (`up/dev-surface-testing`),
behind feature `dev`, no behaviour change when unused: `AndroidSurface` — the
native driver, the display density, the surface's `NshView` and the Java VM —
is offered to the surface hook as the surface opens, with attachments kept on
the UI thread.

**How tested:** compiles for `aarch64-linux-android` with and without the
feature (locally against NDK r27, and the line's Android CI leg checks both on
every push); runtime verification on an Android machine or emulator is
pending.

## Public API

nsh-platform-android, feature `dev`: `AndroidSurface`.
