# PR: up/windows-dialogs-recent-items (from upstream main)

**Title:** windows: The file dialogs keep their files out of recent items

**Body:**

A picked or saved file's name went to the shell's recent items (Quick
Access, the app's Jump List): a name can say whose file it is, and the
system shows it where the app never asked it to. The dialogs now set
`FOS_DONTADDTORECENT`; the shell keeps the file out of its recent lists.
Independent of the dialog-owner change: this branch is upstream main plus
this change only.

**How tested:** a unit test creates each real shell dialog (open files,
open folder, save), sets its options and reads them back with `GetOptions`:
the flag survives `SetOptions` for every dialog kind. NOT verified on
Windows on this branch: the crate compiles Windows-only and no Windows
machine has built or run it yet — compile and runtime verification are
pending (a Windows machine has been asked and will report). The recent-items
list itself is shell state and likewise unverified here.

## Public API

No public API change.
