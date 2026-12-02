# PR: up/windows-file-dialog-owner (from upstream main)

**Title:** windows: A file dialog belongs to the app's window in front

**Body:**

A second window's code can run in the first window's core (a print
preview's Save as PDF), so its file requests come through the first
window's surface. Owned by that window, the dialog brought it forward
over the window the person was in — and could open hidden behind it.
Owned by the window in front (the app's own window with the keyboard),
it opens over that window and keeps it in front; anything else — no
foreground window, another app's window — leaves the dialog owned by
the surface's own window, as before.

The choice is free-standing (`owner_of`) so its truth table is pinned by
the crate's tests; `surface_of` gains its first non-test caller.

**How tested:** the truth-table unit test of the choice, in the crate's
own test module. NOT verified on Windows on this branch: the crate builds
only on Windows and no Windows machine has compiled or run this branch
yet — a Windows machine has been asked to build and test it and will
report; until then compile and runtime verification are pending.

## Public API

No public API change.
