# up/otp-input

**Title:** otp-input: Keep the user's caret, selection and edits exactly where they put them

**Branch:** `up/otp-input` on hexuria/nsh, one commit on upstream main (`5e94d310f`).

## Body

An OtpInput's hidden field pinned the caret to the end of the code: a
tap or click into the middle of it could not place the caret there, a
selection was yanked back, and because the platform's selection writes
raced the user's own edits, a fast typist or a paste on a phone could
see digits dropped or reordered.

The caret and selection are now the user's own, wherever they put
them: a tap on a cell places the caret at it, a click, double click
and drag do on a desktop, arrows move it and shifted arrows select,
and the edit menu's Cut, Copy, Paste and Select All apply to exactly
the selection. The reconstruction reads any single contiguous edit
exactly — what the field lost, wherever it lost it, comes out of the
code and the rest close up — so nothing is pinned to the end; the
rewrite after a correction places the caret at the end itself,
count-guarded. A paste of a whole code still replaces the code.

Selection writes the core makes are now counted against the edits the
view has seen (`SetSelectionAt`, a hidden command variant the core
pairs with every public `SetSelection`, which platforms still never
carry out), as the platforms apply them: a write based on fewer edits
than the user made is dropped, so a correction cannot pull the caret
out from under a key already typed. The headless harness edits as the
platform views do: keys insert at the caret and over the selection,
the delete keys remove the selection or the character on their side,
arrows move as the platforms move, and a value write keeps the caret
where it was in the text.

## Public API

None changed: `OtpInput` keeps its signature, and `Command::SetSelection`
keeps its shape and meaning (platforms do not carry it out, as before).
`Command::SetSelectionAt` is `#[doc(hidden)]` and made only by the core.

## How tested

- The OtpInput suite, 56 tests, all new or rewritten failing first
  against upstream main: tap/click/double-click/drag caret placement,
  selection cut/copy/paste/type-over/forward-delete, arrow and
  shift-arrow movement, burst typing order, composition mid-entry,
  paste replacing the code, controlled and late-controlled roundtrips,
  the edit menu's contents on each desktop.
- Full `nsh-base` (1333 + 1252) and `nsh-core` (2091) suites pass;
  `nsh-testing` 148.
- Windows, macOS, iOS and Android mount/encode changes are
  compile-unverified on the authoring machine (Linux); each is the
  same one-shape change (drop the counted write when stale, carry it
  out otherwise).

## Windows behaviour measured against v0.8.0

Measured on Windows with the native `nsh test` driver. The branch is
`up/otp-input` plus the Windows compile fixes on `fix/up/otp-input`; the
baseline is clean upstream `v0.8.0`.

| step | `fix/up/otp-input` | upstream `v0.8.0` | status |
|---|---|---|---|
| fast six digits | `123456` | `123456` | unchanged |
| tap in the middle, type | `123945` after `12345`, tap at the 3/4 boundary, type `9` | not directly measurable: the OTP is not pressable by a semantic test agent; without the tap the digit lands at the end as `123459` | fixed on the branch |
| select all, type | `8` | unchanged `123459` | fixed on the branch |
| paste six digits | `654321` | `654321` | unchanged |
| paste four digits | `4321` | `4321` | unchanged |
| middle Backspace | `1245` after `12345`, tap at the 3/4 boundary, Backspace | not directly measurable: the OTP is not pressable by a semantic test agent; at the end it becomes `1234` | fixed on the branch |

Clean upstream `v0.8.0`'s OTP input is not pressable by a semantic test
agent (`no pressable view matches label:Verification code, 6 digits`), so
the middle-tap baseline rows above use the same script without the tap and
state that limitation. The upstream pull request text must claim only what
this table shows.
