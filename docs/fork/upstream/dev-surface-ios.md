# PR: up/dev-surface-ios (stacks on up/dev-surface-testing)

**Title:** ios: The in-process development surface, behind feature dev

**Body:**

The iOS wiring of the development surface (`up/dev-surface-testing`), behind
feature `dev`, no behaviour change when unused: surfaces opening notify the
hook; the surface exposes its native views and whether they are mounted,
`MountedViews::key_command` fires a key binding by its id as a `KeyCommand`
on the root (an exact binding fires even when its chord equals another's),
and development connection and engine-start notifications reach the observer.

**How tested:** an earlier revision built for aarch64-apple-ios-sim with and
without `dev` on a Mac. Not verified on this machine.

## Public API

nsh-platform-ios, feature `dev`: the development surface and its reads.
