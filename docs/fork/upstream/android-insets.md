# PR: up/android-insets (from upstream main)

**Title:** android: Leave the navigation bar and the cutout's side to the app

**Body:**

A packaged or dev app draws edge to edge, yet with three-button navigation
Android lays its translucent contrast scrim over the transparent navigation
bar (API 29+): a band under the app's own bottom bar in a colour that is not
the app's. And in landscape the window stops short of a camera cutout's
side — a black bar the app cannot paint. Dialogs already turn the scrim off
(185883e55); the activity's window now does the same and reaches around a
short-edge cutout (API 30+, where `safeArea()` already counts the cutout, so
nothing is drawn under it unasked). Android 15 does both by itself for an app
that targets it.

The window setup's decisions move to a package-private `WindowSetup` as data,
as the runtime's other testable logic does (`TabOrder`): the
contrast-enforcement, contrast-availability and cutout-mode decisions are
plain functions of the SDK level, pinned by `WindowSetupTest` on the plain
JDK.

**How tested:** `WindowSetupTest` runs the three decisions at the boundary
SDK levels (28/29/30) on the JDK, in the android workflow's java job; the
full Java runtime compiles against android-35. Not verified on this branch:
on-device rendering — the scrim's absence is visual. The same change was
verified on a device running API 34 with three-button navigation at the time
it was first written (on a downstream line, not upstream); it has not been
re-run on a device here.

## Public API

No public API change: `WindowSetup` is package-private; window behaviour only.
