# PR: up/dev-surface-macos (stacks on up/dev-surface-testing)

**Title:** macos: The in-process development surface, behind feature dev

**Body:**

The macOS wiring of the development surface (`up/dev-surface-testing`), behind
feature `dev`, no behaviour change when unused: surfaces opening notify the
hook, and the surface exposes what an embedding development tool reads and
drives — the native test driver, surface lookup, input text and pads, mounted
view state, accessibility specifications, key bindings, exact key bindings fired by id
(`Surface::key_command`), the logical view hierarchy
(`NshView::parent_view` / `child_views`), input routing, window roots,
scrolling geometry, text input focus, synthesized input, the surface an
app view runs, pending surface work and file dropping. Where the platform
already has the read internally, the change is its visibility; the behaviours
are the platform's own.

**How tested:** compiles for aarch64-apple-darwin with and without the feature;
the reads are the platform's existing code paths, exercised by the platform's
own tests. (Native verification on a Mac runner.)

## Public API

nsh-platform-macos, feature `dev`: the development surface and its reads.
