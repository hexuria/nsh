# PR: up/windows-dialogs-recent-items (stacks on up/windows-file-dialog-owner)

**Title:** windows: Keep the file and image dialogs out of Recent Items

**Body:**

Every file an app's user picks through the open/save dialogs lands in Windows'
Recent Items and jump lists — the app's private documents advertised by the
shell. `FOS_DONTADDTORECENT` exists for exactly this; the dialogs now pass it,
open, save and image-picker alike.

**How tested:** COM read-back test `no_dialog_adds_its_file_to_recent_items`
and `the_image_picker_adds_no_file_to_recent_items` assert the option flag is
on the dialogs' options (Windows-only, run in the Windows CI leg).

## Public API

No public API change.
