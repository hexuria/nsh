# macOS observations of upstream NSH 0.8.0

Observed on this Mac at `line/0.8.0` `778487985` with the carried development-surface fixes, running the upstream gallery in the macOS development host.

- `<Window>` content: the gallery's `<Window id="main">` opened as a real AppKit window with the gallery sidebar and Stocks content visible inside it, not as an empty host window.
- Standard application menus (upstream `f49b2724f`): the active menu bar showed `Gallery`, `File`, `Edit`, `View`, `Go` and `Help`; accessibility exposed the standard `Quit Gallery`, `Undo` and `Select All` items beside the gallery's `Search Demos…`.
- Field editing ending on an outside press (`178db2473`): `examples/gallery/tests/smoke.test.tsx --target macos` passed; after typing `a` in the field, pressing the row outside it moved later keys away from the field while the field kept `a`.
- `windowSize` following the primary window: `crates/nsh-platform-macos/tests/host/MultiWindow.test.tsx --target macos` passed; both windows first reported 480×600 (the first window), never the hidden host's 1200×800, and after the first window closed the second reported 360×300.
