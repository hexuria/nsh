# PR: up/windows-file-dialog-owner (from upstream main)

**Title:** windows: Own the file dialogs by the window that opened them

**Body:**

A file dialog opened while a foreign window is frontmost — the app embedding
the surface keeps its own windows — opens ownerless or behind, and the user
loses it. The dialog should belong to the window the user is looking at:
the front window when it is the app's own, the surface's window otherwise.

`owner_of(front, front_is_ours, surface)` decides, and the open/save dialogs
pass their owner through.

**How tested:** the truth table of `owner_of` is unit-tested (front-ours →
front, front-foreign → surface). Dialog behaviour itself is COM-visible only
on Windows; verified on a Windows runner.

## Public API

No public API change.
