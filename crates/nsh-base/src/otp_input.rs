//! `OtpInput`: a fixed-length one-time code (an SMS code, an
//! authenticator's, digits by default, or letters and digits with
//! `validationType="alphanumeric"`), entered into cells, with no look of
//! its own.
//!
//! `gpui-base`'s `OtpState` keeps the code and edits it from key presses
//! (`otp_input.rs`); its styled counterpart draws the cells. Here one native
//! text field, transparent and over the cells, owns the keyboard: the
//! platform's typing, input methods, paste, the numeric keypad, the
//! one-time-code autofill of iOS and Android and the text field screen
//! readers know. The cells are parts that show the code.
//!
//! - **Edits** are read from what the field reports: the characters it lost
//!   at its end are removed from the code (Backspace removes the last
//!   digit), the digits it gained are added at the end while the code is
//!   shorter than `length` (full-width digits as ASCII ones, anything else
//!   dropped; with `Alphanumeric`, ASCII letters too, full-width ones
//!   mapped, upper-cased), and text bringing `length` digits or more at
//!   once (a paste, an autofilled code) replaces the code with its first
//!   `length`. The caret stays at the end, as in `gpui-base`, so nothing
//!   is edited in the middle.
//! - **Edits build on the code as the user typed it**: a controlled
//!   `value` comes back a JS turn after `onChange`, maybe after the next
//!   key; the changes the input reported coming back are not set again, a
//!   `value` the app sets otherwise is.
//! - **The field holds the code**: what the edit dropped is taken out of it
//!   again, in a task of its own, since the field's text has already moved
//!   on to what the user typed and the binding's last value is the code.
//! - **The cells**: the one that takes the next digit (`min(len, length -
//!   1)`) is `focus:` while the field has the focus, with a blinking caret
//!   while it is empty (`gpui-base`'s `BlinkCursor`: 500 ms, held for 300 ms
//!   after an edit; steady with reduced motion). A cell that holds a digit
//!   has the attribute `data-filled` (`data-filled:` classes, and
//!   `group-data-filled:` inside a `group` cell), masked or not. In a
//!   terminal an empty cell shows its slot, `·` muted
//!   ([`crate::terminal::OTP_EMPTY`]), a masked digit `●`
//!   ([`crate::terminal::OTP_MASK`]), and the terminal's own cursor is the
//!   caret, in the middle Cell of the cell that takes the next digit.

use std::time::Duration;

use nsh_core::{
    AutoFill, TouchEvent, TouchPhase,
    element::{Style, TextPartStyle},
    platform::Os,
    prelude::*,
};

use crate::input;

/// How long the caret shows and hides while it blinks (`gpui-base`'s
/// `BlinkCursor` `INTERVAL`).
const BLINK: Duration = Duration::from_millis(500);
/// How long the caret holds after an edit before it blinks again
/// (`BlinkCursor`'s `PAUSE_DELAY`).
const BLINK_PAUSE: Duration = Duration::from_millis(300);
/// What a filled cell shows while `masked`: the bullet the platforms' secure
/// fields show.
const MASK: &str = "\u{2022}";

/// Which characters an [`OtpInput`] takes (`validationType`, as Radix's
/// `OneTimePasswordField`), and the software keyboard it shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OtpInputValidationType {
    /// Digits only, on the number pad (`inputmode="numeric"`).
    #[default]
    Numeric,
    /// ASCII letters and digits, on the full keyboard
    /// (`inputmode="text"`). Letters are upper-cased: the cells show, and
    /// `onChange` reports, `AB12CD34` for `ab12cd34`, so the app compares
    /// codes without case.
    Alphanumeric,
}

/// The props of [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OtpInputProps {
    /// How many digits the code has: one cell each.
    pub length: Prop<u32>,
    /// Which characters the code takes: digits (the default) or ASCII
    /// letters and digits, letters upper-cased; full-width ones (an East
    /// Asian input method's) are taken as ASCII, anything else is dropped.
    #[prop(default)]
    pub validation_type: Prop<OtpInputValidationType>,
    /// The code (controlled): the app owns it and sets it in `onChange`.
    /// Shown as it is, unfiltered (as `gpui-base`'s `set_value`). Without
    /// it the input keeps its own code.
    pub value: Prop<Option<SharedString>>,
    /// The code at first, while `value` is not set.
    pub default_value: Prop<Option<SharedString>>,
    /// Filled cells show a bullet instead of their digit, and the field is
    /// a secure one: screen readers do not read the code, and the system
    /// keeps it out of its suggestions.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// No focus and no editing; `disabled:` styles apply to the input and
    /// its parts, and screen readers say it is dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// How many groups the cells are split into, as evenly as they go
    /// (`gpui-component`'s `OtpInput::groups`): 3 + 3 for six digits in two.
    /// At least one, at most one per cell.
    #[prop(default = 1)]
    pub groups: Prop<u32>,
    /// What screen readers say for the field: what the code is for, and how
    /// many digits it has (the cells are hidden from them).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The element whose text describes the field for screen readers (its
    /// error or help line), read after its name each time it is focused, as
    /// a view's `accessibilityDescribedBy`.
    pub accessibility_described_by: Prop<Option<nsh_core::element::ElementTarget>>,
    /// The Tailwind classes of each cell: its size, border and text.
    /// `focus:` styles the cell that takes the next digit while the input
    /// has the focus, `data-filled:` the cells that hold a digit (masked or
    /// not), `disabled:` follows the input.
    pub cell_class: Prop<Option<SharedString>>,
    /// The style of each cell, over `cellClass`: its text styles too
    /// (`color`, `fontSize`), which its digit inherits.
    #[prop(default)]
    pub cell_style: Prop<TextPartStyle>,
    /// The Tailwind classes of each group of cells (`flex-row gap-2`).
    /// `disabled:` follows the input.
    pub group_class: Prop<Option<SharedString>>,
    /// The style of each group, over `groupClass`.
    #[prop(default)]
    pub group_style: Prop<Style>,
    /// The Tailwind classes of the caret, in the empty cell that takes the
    /// next digit while the input has the focus: its width, height and
    /// color (`h-5 w-0.5 bg-foreground`). It blinks unless the user asked
    /// for less motion.
    pub caret_class: Prop<Option<SharedString>>,
    /// The style of the caret, over `caretClass`.
    #[prop(default)]
    pub caret_style: Prop<Style>,
}

/// What [`OtpInputEvent::Complete`] reports.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct OtpInputCompleteEvent {
    /// The code, `length` digits.
    pub value: SharedString,
}

/// The events of an [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtpInputEvent {
    /// The user changed the code (typed, deleted, pasted, autofilled): the
    /// new code. A `value` the app passes is never reported.
    #[args(value)]
    Change(SharedString),
    /// The user's change filled the last cell, after its `onChange`: the
    /// code, to verify.
    #[args(event)]
    Complete(OtpInputCompleteEvent),
    /// The input took the keyboard focus.
    Focus,
    /// The input lost the keyboard focus.
    Blur,
}

/// The methods of an [`OtpInput`]'s ref.
pub struct OtpInputApi {
    field: ElementRef,
}

#[methods]
impl OtpInputApi {
    /// Takes the keyboard focus (showing the software keyboard), as a
    /// press on the input does (`gpui-base`'s `OtpState::focus`).
    pub fn focus(&self) {
        self.field.focus();
    }
}

/// The code, the app's or the input's own.
#[derive(Clone, Copy)]
struct Code {
    controlled: Prop<Option<SharedString>>,
    own: Signal<SharedString>,
}

impl Code {
    fn get(self) -> SharedString {
        self.controlled.get().unwrap_or_else(|| self.own.get())
    }

    fn get_untracked(self) -> SharedString {
        self.controlled
            .get_untracked()
            .unwrap_or_else(|| self.own.get_untracked())
    }
}

/// How many reported codes the input waits to see come back as `value`:
/// a few keys a JS turn behind, not an app that keeps its code.
const ECHOES: usize = 16;

/// Takes `value` out of `echoes`, the codes the input reported and has not
/// seen come back, with those reported before it: whether it is one of
/// them (the app took the user's change, maybe a key or more behind).
pub(crate) fn echoed(echoes: &mut Vec<String>, value: &str) -> bool {
    match echoes.iter().position(|e| e == value) {
        Some(at) => {
            echoes.drain(..=at);
            true
        }
        None => false,
    }
}

/// The caret's blinking (`gpui-base`'s `BlinkCursor`): its opacity, moved
/// natively by a looping animation, so a blink costs the engine nothing
/// (no task wakes, no view comes or goes).
#[derive(Clone, Copy)]
struct Blink {
    opacity: AnimatedValue,
    run: Stored<Option<Animation>>,
}

impl Blink {
    fn new() -> Self {
        Self {
            opacity: animated_value(1.0),
            run: stored(None),
        }
    }

    /// Stops blinking, where it is.
    fn stop(self) {
        if let Some(run) = self.run.replace(None) {
            run.stop();
        }
    }

    /// Shows the caret, then blinks it after `hold` (none with reduced
    /// motion, nor in a terminal, whose own cursor stands for the caret):
    /// hidden for `BLINK`, shown for `BLINK`, and so on.
    fn start(self, hold: Duration) {
        self.stop();
        self.opacity.set(1.0);
        if untracked(reduce_motion) || crate::terminal::is_terminal() {
            return;
        }
        let ms = |d: Duration| d.as_secs_f32() * 1000.0;
        let jump = Easing::Steps(1, StepPosition::JumpEnd);
        let frames = [
            Keyframe::at(0.0, 0.0).ease(jump),
            Keyframe::at(0.5, 1.0).ease(jump),
            Keyframe::at(1.0, 0.0),
        ];
        let blink = Animation::keyframes(
            &self.opacity,
            frames,
            KeyframeTiming::new(2.0 * ms(BLINK))
                .easing(Easing::Linear)
                .infinite(),
        );
        // A delay before the loop, not the keyframes' own: theirs would
        // hold the first keyframe, hidden.
        let run = Animation::sequence([Animation::delay(ms(hold)), blink]);
        run.start();
        self.run.replace(Some(run));
    }
}

/// A one-time-code input: a fixed number of digits entered into cells (a
/// verification code from a text message, an authenticator's code). It owns
/// its behavior (typing, Backspace, paste and the system's code autofill,
/// digits only, the length, the focus, the caret, the masked state, one
/// text field for screen readers) and leaves its look to the app: no
/// colors, sizes, borders or label of its own. The code is the app's
/// (`value` and `onChange`) or its own (`defaultValue`); `onComplete` tells
/// when the user filled it. Its parts are the cells (`cellClass` /
/// `cellStyle`, `focus:` on the one that takes the next digit while
/// focused, `data-filled:` on those that hold a digit), the groups they
/// are split into (`groups`, `groupClass` / `groupStyle`) and the caret
/// (`caretClass` / `caretStyle`); the app's
/// `class` and `style` lay out and style the input (`flex-row gap-4` for
/// its groups in a row). A press anywhere on it focuses it.
#[component(methods = OtpInputApi)]
pub fn OtpInput(props: OtpInputProps, cx: Scope<OtpInputEvent>) -> impl IntoElement {
    let code = Code {
        controlled: props.value,
        own: signal(props.default_value.get_untracked().unwrap_or_default()),
    };
    // What the field holds, as far as the input knows: the code, or what
    // the user just typed until it is taken back to the code.
    let field = signal(code.get_untracked().to_string());
    // The code as the user edited it: what the next edit applies to. A
    // controlled `value` comes back a JS turn later, so keys typed before
    // it does build on this, not on the `value` shown.
    let typed = stored(code.get_untracked().to_string());
    // The codes reported and not yet seen come back as `value`.
    let echoes = stored(Vec::<String>::new());
    let correction = stored(None::<Spawned<()>>);
    let focused = signal(false);
    let blink = Blink::new();
    let field_ref = element_ref();
    // The field's selection as the platform reports it: the cells draw it,
    // since the field's own highlight is transparent (its glyphs do not
    // sit on the cells, so a native highlight would lie).
    let selection = signal(Selection::default());
    let selection_seen = signal(false);
    cx.methods(OtpInputApi { field: field_ref });

    // A code the app sets (or the own one) is the code edits apply to and
    // the field's text, unless it is a change the user made coming back:
    // newer keys may have built on it already.
    effect(move || {
        let value = code.get().to_string();
        untracked(move || {
            if echoes.with(|echoes| echoed(echoes, &value)) {
                return;
            }
            echoes.with(Vec::clear);
            typed.replace(value.clone());
            if field.get() != value {
                field.set(value);
            }
        });
    });

    // On the desktop (a hosted native editor owns the mouse there; see
    // below) the input answers clicks itself, but on Linux: there the
    // field keeps the mouse, so a secondary click keeps its own edit menu.
    let desktop = !crate::terminal::is_terminal() && os().is_desktop() && os() != Os::Linux;
    let parts = Cells {
        length: props.length,
        masked: props.masked,
        disabled: props.disabled,
        class: props.cell_class,
        style: props.cell_style,
        caret_class: props.caret_class,
        caret_style: props.caret_style,
        code,
        focused,
        blink,
        selection,
        selection_seen,
        terminal: crate::terminal::is_terminal(),
        frames: signal(Vec::new()),
    };

    let changed = move |text: &str| {
        if let Some(task) = correction.replace(None) {
            task.cancel();
        }
        let before = field.get_untracked();
        let (deleted, inserted) = diff(&before, text);
        let shown = typed.get();
        let next = edit(
            &shown,
            deleted,
            inserted,
            props.length.get_untracked() as usize,
            props.validation_type.get_untracked(),
        );
        if next != shown {
            typed.replace(next.clone());
            echoes.with(|echoes| {
                if echoes.len() == ECHOES {
                    echoes.remove(0);
                }
                echoes.push(next.clone());
            });
            if code.controlled.get_untracked().is_none() {
                code.own.set(next.clone().into());
            }
            if focused.get_untracked() {
                blink.start(BLINK_PAUSE);
            }
            cx.emit(OtpInputEvent::Change(next.clone().into()));
            if next.chars().count() == props.length.get_untracked() as usize {
                cx.emit(OtpInputEvent::Complete(OtpInputCompleteEvent {
                    value: next.clone().into(),
                }));
            }
        }
        if next == text {
            field.set(next);
        } else if next != before {
            // The binding's last value differs: setting it sends it.
            field.set(next.clone());
            selection_seen.set(true);
            selection.set(Selection {
                start: utf16_len(&next),
                end: utf16_len(&next),
            });
            field_ref.set_selection(utf16_len(&next), utf16_len(&next));
        } else {
            // The binding's last value is the code already (the edit
            // changed nothing): the field's text goes there first, then
            // back, in a run of its own, so the field gets the code.
            field.set(text.to_owned());
            let end = utf16_len(&next);
            let task = spawn(async move {
                field.set(next.clone());
                selection_seen.set(true);
                selection.set(Selection { start: end, end });
                field_ref.set_selection(end, end);
            });
            correction.replace(Some(task));
        }
    };

    let (groups, group_class, group_style) = (props.groups, props.group_class, props.group_style);
    let per_group = computed(move || {
        let length = parts.length.get() as usize;
        length
            .div_ceil(group_count(length, groups.get() as usize))
            .max(1)
    });
    // A terminal shows its own cursor at the input (`caret(false)`, no
    // width): on the cell that takes the next digit, where it goes.
    let group_frames = signal(Vec::new());
    let sink = computed(move || {
        let ix = parts.caret_cell();
        let cell = parts
            .frames
            .with(|f: &Vec<Bounds<Points>>| f.get(ix).copied())?;
        let group =
            group_frames.with(|f: &Vec<Bounds<Points>>| f.get(ix / per_group.get()).copied())?;
        let metrics = text_metrics("", "0");
        let (width, height) = (metrics.width, metrics.height);
        let middle = |size: Points, step: Points| {
            step * (crate::terminal::columns_in(size, step).saturating_sub(1) / 2) as f32
        };
        Some(Point::new(
            group.origin.x + cell.origin.x + middle(cell.size.width, width),
            group.origin.y + cell.origin.y + middle(cell.size.height, height),
        ))
    });
    let cells = dynamic(move || {
        let length = parts.length.get() as usize;
        let per_group = per_group.get();
        let mut rows: Vec<Vec<AnyElement>> = Vec::new();
        for ix in 0..length {
            if ix % per_group == 0 {
                rows.push(Vec::new());
            }
            rows.last_mut().expect("a group").push(parts.cell(ix));
        }
        rows.into_iter()
            .enumerate()
            .map(|(g, cells)| {
                // The field tells screen readers the code.
                view()
                    .on_layout(move |b: &Bounds<Points>| put(group_frames, g, *b))
                    .when(desktop, |v| v.pointer_events(PointerEvents::None))
                    .accessibility_elements_hidden(true)
                    .project_disabled(parts.disabled)
                    .app_class(group_class)
                    .inline_style(group_style)
                    .children(cells)
            })
            .collect::<Vec<_>>()
    });

    // A tap on the cells places the caret where it lands. The field's own
    // placement cannot: its glyphs are one continuous run at its own font
    // metrics, with no relation to the cells' positions, so on the phones
    // every tap right of the short glyph run clamps to the end of the text.
    // The cells' frames are known here, and the field covers the input
    // exactly (inset 0, no padding), so the touch's location in it is in
    // the input's own coordinates. The correction goes out when the touch
    // ends in a bare caret: a long press's word selection, a double tap's,
    // and a handle drag are selections by then and keep what the platform
    // gave them. The write is count-guarded, so a key typed before it
    // lands wins over it.
    //
    // No write when it would change nothing, and none for a long press. A
    // selection write dismisses the edit menu on iOS: the menu a long press
    // or a tap on the caret brings up is how Paste is reached, and an empty
    // field (the usual place to paste a code) always ends a touch with its
    // caret at 0 already. Writing it anyway took Paste away on iPhone and
    // iPad (the menu closed at once, or a hardware Cmd+V after the click
    // landed nowhere). A long press is the platform's: its menu, its
    // loupe, its handle; on Android the run's selection below. A long
    // press's own selection is still on its way to the report when the
    // touch ends, so the touch that raised one is remembered here too, not
    // left to the lagging signal.
    let pressed_at = stored(None::<f64>);
    let long_press = long_press_ms(os());
    let long_pressed = stored(false);
    let place_caret = move |e: &TouchEvent| {
        if e.phase == TouchPhase::Start {
            pressed_at.replace(Some(e.timestamp));
            long_pressed.replace(false);
            return;
        }
        if e.phase != TouchPhase::End || parts.disabled.get_untracked() {
            return;
        }
        // No Start seen (the touch began elsewhere, or the platform sent
        // only its end): fail closed, as a long press, so no write can close
        // an edit menu the platform opened.
        let held = pressed_at
            .replace(None)
            .map_or(f64::INFINITY, |start| (e.timestamp - start).max(0.0));
        if long_pressed.get() {
            return;
        }
        let reported = selection.get_untracked();
        if reported.start != reported.end {
            return;
        }
        if !corrects_caret(field.with_untracked(String::is_empty), held, long_press) {
            return;
        }
        let Some(point) = e.points.iter().find(|p| p.changed).or(e.points.first()) else {
            return;
        };
        let x = point.location.x.0;
        let length = parts.length.get_untracked() as usize;
        if length == 0 {
            return;
        }
        let per_group = per_group.get_untracked();
        let Some(position) = parts.frames.with_untracked(|cells| {
            group_frames.with_untracked(|groups| caret_at(x, length, per_group, cells, groups))
        }) else {
            return;
        };
        if position == reported.start {
            return;
        }
        selection_seen.set(true);
        selection.set(Selection {
            start: position,
            end: position,
        });
        field_ref.set_selection(position, position);
    };

    // A long press anywhere on the input selects the code whole, as the
    // platform's own word selection does with a run of digits. It cannot
    // come from the field's own hit-test: the hidden glyphs sit in one
    // small strip at the field's start, so on the phones a long press
    // over a cell right of the strip finds no word and selects nothing
    // (spreading the glyphs across the cells' width was the other shape
    // — but the cells are grouped, so no uniform pitch lines them up,
    // and the run's positions would still be the font's, not the cells').
    // The write is the field's real selection: the edit menu and the
    // handles are the platform's own, and it is count-guarded, so a key
    // typed before it lands wins over it. Android only: on iOS a selection
    // write closes the edit menu the long press opens (Paste with it), and
    // iOS's own long press keeps its loupe and menu; an empty field has
    // nothing to select, so Paste stays the platform's there too.
    let android = os() == Os::Android;
    let select_run = move || {
        if parts.disabled.get_untracked() {
            return;
        }
        let len = utf16_len(&field.get_untracked());
        if len > 0 {
            long_pressed.replace(true);
            selection_seen.set(true);
            selection.set(Selection { start: 0, end: len });
            field_ref.set_selection(0, len);
        }
    };

    // On the desktop the field is a hosted native editor (an AppKit text
    // field, a windowless RichEdit, a gtk::Text) that hit-testing hands the
    // click to whole: the core never hears it, so neither does `place_caret`
    // above, and the editor's own placement maps the click through the same
    // unrelated glyph run — a click on digit 5 puts the caret at the end.
    // There the field is hit-transparent (`pointerEvents: "none"`: it keeps
    // the keyboard once focused, hit testing being the mouse's only road to
    // it) and the input answers the mouse itself, with the same computed
    // caret: a bare click places the caret on the nearest digit edge, a
    // drag selects from where it began, a double click selects the code
    // (one word, as the platforms select it). The cells take no pointer
    // there either, so the finger always goes down on the input's own view
    // and the touch's location is in the cells' own coordinates, whatever
    // cell it was over.
    //
    // A secondary click never reaches the touches (the platforms send it
    // as a context menu), and is the field's own all the same: the field
    // opts in (`secondary_press_through`, below), and macOS and Windows
    // take such a field that takes no pointer, under the view the click
    // lands on, as the hit when nothing on the way listens to
    // `onContextMenu` (`hidden_field_at` in nsh-platform-macos'
    // `input.rs`, `hidden_field` in nsh-platform-windows'), so it is
    // focused and shows the platform's own edit menu: its Undo and Delete,
    // each item enabled as the field can (no Paste on an empty clipboard,
    // no Cut or Copy without a selection or while masked), the menu the
    // keyboard (Shift+F10, the Menu key) opens in it too. The input adds no
    // menu of its own.
    //
    // Not on Linux: a GTK text widget's edit menu opens only from a press
    // it receives itself (programmatically it opens at the caret, which
    // here is in the field's hidden glyph run, away from the click), so
    // there the field keeps the mouse, its edit menu with it, as before
    // the input answered clicks; and with it the old fault of the clicked
    // caret (a click on a digit puts the caret where the glyph run maps it).
    let anchor: Signal<Option<u32>> = signal(None);
    // The last click: when, and where (x in the input).
    let last_click: Signal<(f64, f32)> = signal((f64::NEG_INFINITY, 0.0));
    let caret_for = move |x: f32| {
        let length = parts.length.get_untracked() as usize;
        if length == 0 {
            return None;
        }
        let per_group = per_group.get_untracked();
        parts.frames.with_untracked(|cells| {
            group_frames.with_untracked(|groups| caret_at(x, length, per_group, cells, groups))
        })
    };
    view()
        .disabled(props.disabled)
        .when(android, |v| v.on_long_press(select_run))
        // In a terminal the field is no wider than a Cell, under none of
        // the cells: a press on them gives it the keys, as the field
        // over them does elsewhere.
        .when(parts.terminal, |v| {
            v.on_touch(move |e: &TouchEvent| {
                if e.phase == TouchPhase::Start && !parts.disabled.get_untracked() {
                    field_ref.focus();
                }
            })
        })
        .when(!parts.terminal && !desktop, |v| v.on_touch(place_caret))
        .when(desktop, |v| {
            v.claim_touches(TouchClaim::on_start().ask(move |request: &ClaimRequest| {
                if !parts.disabled.get_untracked() {
                    request.claim();
                }
            }))
            .keep_touches(true)
            .on_responder_grant(move |e: &ResponderEvent| {
                if parts.disabled.get_untracked() {
                    return;
                }
                field_ref.focus();
                let x = e.location.x.0;
                let now = e.timestamp;
                // Two clicks within the platforms' double-click interval, at
                // the same place, select the code: the digits are one word,
                // and the run is what a double click in it selects
                // everywhere. Clicks on different cells are two carets.
                if is_double_click(last_click.get_untracked(), (now, x)) {
                    last_click.set((f64::NEG_INFINITY, 0.0));
                    anchor.set(None);
                    let end = utf16_len(&field.get_untracked());
                    selection_seen.set(true);
                    selection.set(Selection { start: 0, end });
                    field_ref.set_selection(0, end);
                    return;
                }
                last_click.set((now, x));
                if let Some(position) = caret_for(x) {
                    anchor.set(Some(position));
                    selection_seen.set(true);
                    selection.set(Selection { start: position, end: position });
                    field_ref.set_selection(position, position);
                }
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let Some(from) = anchor.get_untracked() else {
                    return;
                };
                let x = e.location.x.0;
                // Back at the anchor the selection collapses to a caret
                // there, as a drag does everywhere.
                if let Some(to) = caret_for(x) {
                    let (start, end) = drag_selection(from, to);
                    selection_seen.set(true);
                    selection.set(Selection { start, end });
                    field_ref.set_selection(start, end);
                }
            })
            .on_responder_release(move |_: &ResponderEvent| anchor.set(None))
            .on_responder_terminate(move |_: &ResponderEvent| anchor.set(None))
        })
        .child(cells)
        .child(
            input()
                .element_ref(&field_ref)
                .absolute()
                .when(!parts.terminal, |v| v.inset_0())
                .when(parts.terminal, |v| {
                    let at = move || sink.get().unwrap_or_default();
                    v.left(move || Length::from(at().x))
                        .top(move || Length::from(at().y))
                        .w(px(0.0))
                        .h(crate::terminal::cell_height())
                })
                .p_0()
                .border(px(0.0))
                .bg(AdaptiveColor::TRANSPARENT)
                .text_color(AdaptiveColor::TRANSPARENT)
                .selection_color(transparent_black())
                // The platform's own caret stays, only unseen: disabling it
                // (`caret(false)`) is for an editor that draws and manages
                // everything itself, and on the phones it cost the field its
                // edit menu — a long press showed no Paste, though paste is
                // this input's own design. Transparent is invisible without
                // disabling anything.
                .caret_color(transparent_black())
                // A terminal draws no caret in the field: its own cursor
                // stands at the cell that takes the next digit. (Linux
                // keeps its caret, and with it the mouse: see the desktop
                // clicks above.)
                .when(parts.terminal, |v| v.caret(false))
                .keyboard_type(move || match props.validation_type.get() {
                    OtpInputValidationType::Numeric => KeyboardType::Number,
                    OtpInputValidationType::Alphanumeric => KeyboardType::Default,
                })
                .auto_fill(AutoFill::OneTimeCode)
                .auto_correct(false)
                // The keyboard's capitals match the cells' upper case.
                .auto_capitalize(move || match props.validation_type.get() {
                    OtpInputValidationType::Numeric => AutoCapitalize::None,
                    OtpInputValidationType::Alphanumeric => AutoCapitalize::Characters,
                })
                .masked(props.masked)
                .disabled(props.disabled)
                .optional_label(props.accessibility_label)
                .accessibility_described_by_target(props.accessibility_described_by)
                .value(move || field.get())
                .on_change(move |text: &str| changed(text))
                .on_selection_change(move |reported: &Selection| {
                    selection_seen.set(true);
                    selection.set(*reported);
                    // The caret is the user's own, wherever they put it:
                    // a selection is theirs for the edit menu, and a caret
                    // inside the text is where an arrow or a click left
                    // it. The reconstruction reads any single contiguous
                    // edit exactly — what the field lost, wherever it lost
                    // it, comes out of the code and the rest close up — so
                    // nothing is pinned to the end. Pinning was the burst
                    // fault itself: measured against the binding, which
                    // lags a JS turn behind what the user typed, it yanked
                    // the caret into the text mid-burst and the next key
                    // landed inside it; and it undid the caret moves a
                    // selection starts with, so a cut of the first digits
                    // cut the last. The rewrite after a correction places
                    // the caret at the end itself, count-guarded.
                })
                .on_focus(move || {
                    focused.set(true);
                    blink.start(BLINK);
                    cx.emit(OtpInputEvent::Focus);
                })
                .on_blur(move || {
                    focused.set(false);
                    blink.stop();
                    cx.emit(OtpInputEvent::Blur);
                })
                // On the desktop the mouse never reaches the field: the
                // input answers it (see above). Hit testing is the
                // mouse's only road to a field; the keyboard, the clipboard
                // and the focus it is given are unaffected. A secondary
                // click is the exception, and the field opts in to it
                // (`secondary_press_through`: the hosts hand it only to
                // inputs that ask, so the hidden text sinks of an editor
                // or a terminal never take it). It is set with the
                // transparency and only there, as it means nothing for a
                // field the pointer reaches, and Linux, where the field
                // keeps the mouse, ignores it anyway.
                .when(desktop, |v| {
                    v.secondary_press_through(true)
                        .pointer_events(PointerEvents::None)
                }),
        )
}

/// What the cells show and read.
#[derive(Clone, Copy)]
struct Cells {
    length: Prop<u32>,
    masked: Prop<bool>,
    disabled: Prop<bool>,
    class: Prop<Option<SharedString>>,
    style: Prop<TextPartStyle>,
    caret_class: Prop<Option<SharedString>>,
    caret_style: Prop<Style>,
    code: Code,
    focused: Signal<bool>,
    blink: Blink,
    selection: Signal<Selection>,
    selection_seen: Signal<bool>,
    /// In a terminal: the cells' frames (in their group), for its cursor.
    terminal: bool,
    frames: Signal<Vec<Bounds<Points>>>,
}

/// Keeps `bounds` as the frame of item `ix`.
fn put(frames: Signal<Vec<Bounds<Points>>>, ix: usize, bounds: Bounds<Points>) {
    if frames.with_untracked(|f| f.get(ix) == Some(&bounds)) {
        return;
    }
    frames.update(|f| {
        if f.len() <= ix {
            f.resize(ix + 1, Bounds::default());
        }
        f[ix] = bounds;
    });
}

impl Cells {
    /// The cell the next digit lands in. A bare caret is an insertion
    /// point: position 3 puts the next digit in cell 3, even when typing
    /// in the middle shifts the digits behind it right. A selection is
    /// replaced from its first cell. Before the platform reports the
    /// selection the end-focused fallback keeps the old empty-cell
    /// behaviour.
    fn caret_cell(self) -> usize {
        let length = self.length.get() as usize;
        if !self.selection_seen.get() {
            return self
                .code
                .get()
                .chars()
                .count()
                .min(length.saturating_sub(1));
        }
        (self.selection.get().start as usize).min(length.saturating_sub(1))
    }

    /// Whether the drawn caret shows in a cell: a selection is already
    /// drawn, and a caret inside it would say the wrong thing.
    fn caret_visible(self) -> bool {
        !self.terminal
            && self.focused.get()
            && (!self.selection_seen.get()
                || self.selection.get().start == self.selection.get().end)
    }

    /// Whether the field's selection covers cell `ix`: one unit of it per
    /// digit (ASCII), so the cell is inside when `[ix, ix + 1)` meets
    /// `[start, end)`.
    fn selected(self, ix: usize) -> bool {
        let selection = self.selection.get();
        selection.start != selection.end
            && selection.start < ix as u32 + 1
            && selection.end > ix as u32
    }

    /// Cell `ix`: its digit (a bullet while masked) and `data-filled`, or
    /// the caret while it is the empty cell that takes the next digit and
    /// the input has the focus, over the selection highlight when the
    /// field's selection covers it.
    fn cell(self, ix: usize) -> AnyElement {
        let digit = move || self.code.get().chars().nth(ix);
        let frames = self.frames;
        view()
            .on_layout(move |b: &Bounds<Points>| put(frames, ix, *b))
            .project_focused(move || {
                self.focused.get() && !self.disabled.get() && self.caret_cell() == ix
            })
            .project_disabled(self.disabled)
            .project_data("filled", move || digit().is_some())
            .project_data("selected", move || self.selected(ix))
            .app_class(self.class)
            .inline_style(move || self.style.get())
            .child(
                // The platform's selection, which the field's own
                // transparent highlight cannot show: it is drawn on the
                // cells it really covers, behind the digit.
                when(
                    move || !self.terminal && self.selected(ix),
                    move || {
                        view()
                            .absolute()
                            .inset_0()
                            .bg(crate::theme::theme().selection())
                    },
                ),
            )
            .child(
                when(
                    move || digit().is_some(),
                    move || {
                        text(move || match digit() {
                            Some(_) if self.masked.get() => match self.terminal {
                                true => crate::terminal::OTP_MASK.to_owned(),
                                false => MASK.to_owned(),
                            },
                            Some(c) => c.to_string(),
                            None => String::new(),
                        })
                    },
                )
                .otherwise(move || {
                    // A terminal's empty cell shows its slot, muted; its
                    // caret is the terminal's own cursor, at the field (the
                    // sink above), over the slot's Cell.
                    if self.terminal {
                        return Some(
                            text(crate::terminal::OTP_EMPTY)
                                .text_color(crate::terminal::tone_color(
                                    crate::terminal::Tone::Muted,
                                ))
                                .into_element(),
                        );
                    }
                    // The platform draws the caret over the cell below,
                    // whether the cell is empty or typing here will shift
                    // its digit right.
                    None
                }),
            )
            .child(
                // Mounted over the cell the next digit lands in; it
                // blinks natively. This is its own absolutely-positioned
                // layer so a digit already in the cell does not push it
                // aside before the insertion shifts that digit right.
                when(
                    move || self.caret_visible() && self.caret_cell() == ix,
                    move || {
                        view()
                            .absolute()
                            .inset_0()
                            .flex_row()
                            .items_center()
                            .style_with(move |s| {
                                if digit().is_some() {
                                    s.justify_start().pl(px(4.0))
                                } else {
                                    s.justify_center()
                                }
                            })
                            .child(
                                view()
                                    .app_class(self.caret_class)
                                    .inline_style(self.caret_style)
                                    .bind_opacity(&self.blink.opacity),
                            )
                    },
                ),
            )
            .into_element()
    }
}

/// How many groups `requested` splits `length` cells into (`gpui-component`'s
/// `OtpInput::resolved_groups`): at least one, at most one per cell.
fn group_count(length: usize, requested: usize) -> usize {
    requested.max(1).min(length.max(1))
}

/// How far apart (in points) two clicks may land and still be one double
/// click: the platforms allow a few points of movement.
const DOUBLE_CLICK_SLOP: f32 = 4.0;
/// The platforms' double-click interval, in milliseconds.
const DOUBLE_CLICK_MS: f64 = 500.0;

/// Whether a click at `(time, x)` after one at `last` is a double click:
/// soon enough, and at the same place.
fn is_double_click(last: (f64, f32), click: (f64, f32)) -> bool {
    click.0 - last.0 < DOUBLE_CLICK_MS && (click.1 - last.1).abs() <= DOUBLE_CLICK_SLOP
}

/// The selection a drag from the caret position `from` to `to` makes: the
/// digits between them, or a bare caret when the drag is back where it
/// began.
fn drag_selection(from: u32, to: u32) -> (u32, u32) {
    (from.min(to), from.max(to))
}

/// How long a touch is held before it is a long press, which belongs to the
/// platform (its edit menu, loupe and handle): each platform's own delay
/// (iOS 0.5 s, Android 0.4 s), so a press is a tap here exactly when it is
/// a tap there.
fn long_press_ms(os: Os) -> f64 {
    if os == Os::Ios { 500.0 } else { 400.0 }
}

/// Whether a tap that ended in a bare caret gets the cells' caret: not in
/// an empty field, whose only caret is 0 already (writing it closes the
/// edit menu on iOS, where Paste is), and not after a long press.
fn corrects_caret(field_empty: bool, held_ms: f64, long_press_ms: f64) -> bool {
    !field_empty && held_ms < long_press_ms
}

/// The caret position nearest to `x` (in the input's coordinates): position
/// `p` sits at the left edge of cell `p` (the right edge of the last cell
/// for `length`), the cells' frames in their groups and the groups' in the
/// input. `None` before the frames are known.
fn caret_at(
    x: f32,
    length: usize,
    per_group: usize,
    cells: &[Bounds<Points>],
    groups: &[Bounds<Points>],
) -> Option<u32> {
    let per_group = per_group.max(1);
    let edge = |p: usize| -> Option<f32> {
        if p < length {
            let cell = cells.get(p)?;
            let group = groups.get(p / per_group)?;
            Some(group.origin.x.0 + cell.origin.x.0)
        } else {
            let last = length.checked_sub(1)?;
            let cell = cells.get(last)?;
            let group = groups.get(last / per_group)?;
            Some(group.origin.x.0 + cell.origin.x.0 + cell.size.width.0)
        }
    };
    let mut best: Option<(u32, f32)> = None;
    for p in 0..=length {
        let Some(ex) = edge(p) else { continue };
        let distance = (ex - x).abs();
        if best.is_none_or(|(_, d)| distance < d) {
            best = Some((p as u32, distance));
        }
    }
    // Every edge must be known: a half-laid-out input has no honest answer.
    (0..=length).try_fold((), |_, p| edge(p).map(|_| ()))?;
    Some(best?.0)
}

/// `c` as an ASCII digit: itself, or a full-width digit's (`０`–`９`, an
/// East Asian input method's) as `gpui-base`'s `to_digit_char` maps them.
pub(crate) fn digit(c: char) -> Option<char> {
    if c.is_ascii_digit() {
        return Some(c);
    }
    let n = (c as u32).checked_sub('０' as u32)?;
    char::from_digit(n, 10)
}

/// `c` as a character of an alphanumeric code: an ASCII letter (upper-cased)
/// or digit, a full-width one (`Ａ`, `ａ`, `１`) as the ASCII one.
pub(crate) fn alphanumeric(c: char) -> Option<char> {
    let c = match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0)?,
        c => c,
    };
    c.is_ascii_alphanumeric().then(|| c.to_ascii_uppercase())
}

/// `c` as a character of a code of `validation`, or none if it takes none.
fn code_char(c: char, validation: OtpInputValidationType) -> Option<char> {
    match validation {
        OtpInputValidationType::Numeric => digit(c),
        OtpInputValidationType::Alphanumeric => alphanumeric(c),
    }
}

/// What the field lost at its end (characters) and what it gained, from
/// `before` to `after`.
pub(crate) fn diff<'a>(before: &str, after: &'a str) -> (usize, &'a str) {
    let prefix = before
        .char_indices()
        .zip(after.chars())
        .find(|((_, a), b)| a != b)
        .map_or_else(|| before.len().min(after.len()), |((i, _), _)| i);
    // `prefix` is a boundary of both: the strings agree up to it.
    let deleted = before[prefix..].chars().count();
    (deleted, &after[prefix..])
}

/// The code after an edit of `shown` that removed `deleted` characters at
/// its end and inserted `inserted`: the characters of it `validation`
/// takes appended while the code is shorter than `length`, or, `length` of
/// them at once, the code replaced by the first `length`.
fn edit(
    shown: &str,
    deleted: usize,
    inserted: &str,
    length: usize,
    validation: OtpInputValidationType,
) -> String {
    let digits: Vec<char> = inserted
        .chars()
        .filter_map(|c| code_char(c, validation))
        .collect();
    if length > 0 && digits.len() >= length {
        return digits[..length].iter().collect();
    }
    let mut chars: Vec<char> = shown.chars().collect();
    chars.truncate(chars.len().saturating_sub(deleted));
    for d in digits {
        if chars.len() >= length {
            break;
        }
        chars.push(d);
    }
    chars.into_iter().collect()
}

/// `text`'s length in UTF-16 units, as inputs count their selection.
pub(crate) fn utf16_len(text: &str) -> u32 {
    text.encode_utf16().count() as u32
}

#[cfg(test)]
mod tests {
    use nsh_core::platform::Os;

    use super::{OtpInputValidationType, 
        corrects_caret, diff, digit, drag_selection, echoed, edit, group_count, is_double_click,
        long_press_ms,
    };

    #[test]
    fn only_a_short_tap_on_a_field_with_digits_corrects_the_caret() {
        let android = long_press_ms(Os::Android);
        // A tap on digits: the cells place the caret.
        assert!(corrects_caret(false, 0.0, android));
        assert!(corrects_caret(false, 150.0, android));
        // An empty field's caret is 0 already: the write would only close
        // the edit menu (Paste) on iOS.
        assert!(!corrects_caret(true, 0.0, android));
        // A long press is the platform's: its menu, loupe and handle.
        assert!(!corrects_caret(false, 400.0, android));
        assert!(!corrects_caret(false, 900.0, android));
        // No Start seen: held is infinite, a long press.
        assert!(!corrects_caret(false, f64::INFINITY, android));
    }

    #[test]
    fn a_press_is_long_at_each_platforms_own_delay() {
        // iOS starts its long press at 0.5 s: 450 ms is still a tap there,
        // and a long press on Android.
        assert!(corrects_caret(false, 450.0, long_press_ms(Os::Ios)));
        assert!(!corrects_caret(false, 500.0, long_press_ms(Os::Ios)));
        assert!(!corrects_caret(false, 450.0, long_press_ms(Os::Android)));
    }

    #[test]
    fn a_drag_back_to_where_it_began_is_a_caret_there() {
        assert_eq!(drag_selection(1, 3), (1, 3));
        assert_eq!(drag_selection(3, 1), (1, 3));
        assert_eq!(drag_selection(1, 1), (1, 1));
    }

    #[test]
    fn a_double_click_is_two_clicks_soon_and_at_the_same_place() {
        assert!(is_double_click((1000.0, 35.0), (1200.0, 37.0)));
        // Different cells: two carets.
        assert!(!is_double_click((1000.0, 5.0), (1200.0, 85.0)));
        // Too late.
        assert!(!is_double_click((1000.0, 35.0), (1600.0, 35.0)));
    }

    #[test]
    fn a_reported_code_coming_back_late_is_an_echo() {
        let mut echoes = vec!["1".to_owned(), "13".to_owned(), "135".to_owned()];
        // The app took "1" while "13" and "135" were typed.
        assert!(echoed(&mut echoes, "1"));
        assert_eq!(echoes, ["13", "135"]);
        assert!(echoed(&mut echoes, "135"));
        assert!(echoes.is_empty());
        // A code the app sets itself is none.
        assert!(!echoed(&mut echoes, ""));
    }

    #[test]
    fn keys_append_digits_up_to_the_length_and_backspace_removes_the_last() {
        // `gpui-base`'s `keyboard_editing_backspaces_and_stops_at_length`.
        assert_eq!(edit("12", 1, "", 4, OtpInputValidationType::Numeric), "1");
        assert_eq!(edit("12", 0, "３", 4, OtpInputValidationType::Numeric), "123");
        assert_eq!(edit("1234", 0, "5", 4, OtpInputValidationType::Numeric), "1234");
        assert_eq!(edit("12", 0, "a", 4, OtpInputValidationType::Numeric), "12");
        assert_eq!(edit("", 1, "", 4, OtpInputValidationType::Numeric), "");
    }

    #[test]
    fn a_whole_code_at_once_replaces_the_code() {
        assert_eq!(edit("12", 0, "987-654", 6, OtpInputValidationType::Numeric), "987654");
        assert_eq!(edit("123456", 0, "9876543", 6, OtpInputValidationType::Numeric), "987654");
        // Fewer digits than the length are appended.
        assert_eq!(edit("12", 0, "3-4", 6, OtpInputValidationType::Numeric), "1234");
        assert_eq!(edit("1234", 0, "5678", 6, OtpInputValidationType::Numeric), "123456");
    }

    #[test]
    fn full_width_digits_are_ascii_and_nothing_else_is_a_digit() {
        assert_eq!(digit('０'), Some('0'));
        assert_eq!(digit('９'), Some('9'));
        assert_eq!(digit('7'), Some('7'));
        assert_eq!(digit('a'), None);
        assert_eq!(digit('٣'), None);
        assert_eq!(digit('-'), None);
    }

    #[test]
    fn the_field_reports_what_it_lost_and_gained_at_its_end() {
        assert_eq!(diff("12", "123"), (0, "3"));
        assert_eq!(diff("123", "12"), (1, ""));
        assert_eq!(diff("12", "12"), (0, ""));
        assert_eq!(diff("123", ""), (3, ""));
        assert_eq!(diff("1２", "1２3"), (0, "3"));
        assert_eq!(diff("1２", "13"), (1, "3"));
        // A secure field typed in again starts over.
        assert_eq!(diff("1234", "5"), (4, "5"));
    }

    #[test]
    fn invalid_group_counts_are_safely_clamped() {
        // `gpui-component`'s test of `resolved_groups`.
        assert_eq!(group_count(6, 0), 1);
        assert_eq!(group_count(6, 20), 6);
        assert_eq!(group_count(0, 0), 1);
        assert_eq!(group_count(5, 2), 2);
    }
}
