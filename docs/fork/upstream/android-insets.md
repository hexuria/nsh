# PR: up/android-insets (from upstream main)

**Title:** android: Leave the navigation bar and the cutout's side to the app

**Body:**

`DevActivity` (and the generated host activity) forces edge-to-edge behaviour
on every app: it clears the system-bar scrims, disables the navigation bar's
contrast enforcement and lays out with short-edges cutout mode, unconditionally.
An app that wants the system's default bars — or its own trade-off — cannot
have it: the activity decides for it.

The window setup moves into one overridable place (`WindowSetup`): the activity
applies it as before, and an app (or a host embedding the surface) can choose
differently. The logic is extracted unchanged and unit-testable off-device:
the contrast-enforcement, contrast-availability and cutout-mode decisions are
plain functions of the SDK level.

**How tested:** `WindowSetupTest` — plain-JDK tests of the three decisions at
the boundary SDK levels (28/29/30), run by the android workflow's java job;
compiles against android-35. Behaviour on device is unchanged.

## Public API

No public API change: `WindowSetup` is package-internal; the change is that the
behaviour lives in one place an app can override.
