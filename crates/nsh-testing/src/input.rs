//! The input batch a test sends in one step ([`crate::driver::Driver::input`]).

/// One event of an input batch: text typed at the caret, a keystroke as a
/// hardware keyboard gives it, or a paste, in the order the test arrayed
/// them.
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// Typed key by key, as `type` types it.
    Type(String),
    /// One keystroke (`"Backspace"`, `"mod+a"`).
    Key(String),
    /// A paste.
    Paste(Box<nsh_core::PasteEvent>),
}
