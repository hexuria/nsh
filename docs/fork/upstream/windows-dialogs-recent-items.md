# PR: up/windows-dialogs-recent-items (from upstream main)

**Title:** windows: The file dialogs keep their files out of recent items

**Body:**

A picked or saved file's name went to the shell's recent items (Quick
Access, the app's Jump List): a name can say whose file it is, and the
system shows it where the app never asked it to. The dialogs now set
`FOS_DONTADDTORECENT`; the shell keeps the file out of its recent lists.
Independent of the dialog-owner change: this branch is upstream main plus
this change only.

**How tested:** on Windows the branch compiles and 471 tests pass,
including a unit test that creates each real shell dialog (open files,
open folder, save), sets its options and reads them back with
`GetOptions`: the flag survives `SetOptions` for every dialog kind.
Runtime on Windows: a picked image did NOT appear in Windows Recent
afterwards — before the change it did. Not verified on any other
platform.

## Public API

No public API change.
