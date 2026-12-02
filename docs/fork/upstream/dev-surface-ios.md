# PR: up/dev-surface-ios (stacks on up/dev-surface-testing)

**Title:** ios: The in-process development surface, behind feature dev

**Body:**

The iOS wiring of the development surface (`up/dev-surface-testing`), behind
feature `dev`, no behaviour change when unused: surfaces opening notify the
hook; the surface exposes its native views and whether they are mounted, and
development connection and engine-start notifications reach the observer.

**How tested:** compiles for the iOS target with and without the feature;
native verification on a Mac runner.

## Public API

nsh-platform-ios, feature `dev`: the development surface and its reads.
