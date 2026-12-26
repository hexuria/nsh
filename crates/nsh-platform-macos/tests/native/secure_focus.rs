//! #872: a press on a secure field gives the input the focus the macOS test
//! driver can name, and typed text lands. The secret itself is never printed.
//!
//! `NSH_SECURE_FOCUS_CHECK_ONLY=1` runs this check alone.

use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

use nsh_base::input;
use nsh_core::prelude::*;
use nsh_platform_macos::{
    self as platform,
    objc2::{MainThreadMarker, MainThreadOnly, msg_send},
    objc2_app_kit::{
        NSApplication, NSBackingStoreType, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType,
        NSWindow, NSWindowStyleMask,
    },
    objc2_foundation::{
        NSDate, NSDefaultRunLoopMode, NSPoint, NSProcessInfo, NSRect, NSSize, NSString,
    },
};

static LENGTH: AtomicUsize = AtomicUsize::new(0);

#[component]
fn Page() -> impl IntoElement {
    view().size_full().p(px(16.0)).child(
        input()
            .test_id("secure-pin")
            .masked(true)
            .w(px(160.0))
            .h(px(32.0))
            .p(px(6.0))
            .on_change(|text: &str| LENGTH.store(text.chars().count(), Ordering::SeqCst)),
    )
}

fn pump(app: &NSApplication, ms: u64) {
    let deadline = Instant::now() + Duration::from_millis(ms);
    // SAFETY: AppKit's immutable default run-loop mode.
    let mode = unsafe { NSDefaultRunLoopMode };
    while Instant::now() < deadline {
        if let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&NSDate::dateWithTimeIntervalSinceNow(0.002)),
            mode,
            true,
        ) {
            app.sendEvent(&event);
        }
        app.updateWindows();
    }
}

fn until(app: &NSApplication, what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "{what} never happened");
        pump(app, 10);
    }
}

fn mouse_event(
    kind: NSEventType,
    point: NSPoint,
    window: isize,
    ts: f64,
) -> objc2::rc::Retained<NSEvent> {
    NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        kind,
        point,
        NSEventModifierFlags::empty(),
        ts,
        window,
        None,
        0,
        1,
        1.0,
    )
    .unwrap()
}

/// Presses the input at `(x, y)`, window content coordinates.
fn press(window: &NSWindow, x: f64, y: f64) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let number = window.windowNumber();
    let now = NSProcessInfo::processInfo().systemUptime();
    // A field tracks the press until it sees the release inside `sendEvent`,
    // so the release is already queued, as the other input checks do it.
    app.postEvent_atStart(
        &mouse_event(
            NSEventType::LeftMouseUp,
            NSPoint::new(x, y),
            number,
            now + 0.05,
        ),
        false,
    );
    window.sendEvent(&mouse_event(
        NSEventType::LeftMouseDown,
        NSPoint::new(x, y),
        number,
        now,
    ));
    pump(&app, 150);
}

/// Types `text` into the focused editor as AppKit's input client insertion.
fn type_text(window: &NSWindow, text: &str) {
    let responder = window.firstResponder().expect("a focused editor");
    let text = NSString::from_str(text);
    // SAFETY: the first responder is the input's field editor, an
    // NSTextInputClient, on the main thread.
    let _: () = unsafe {
        msg_send![
            &*responder,
            insertText: &*text,
            replacementRange: objc2_foundation::NSRange::new(isize::MAX as usize, 0)
        ]
    };
    pump(
        &NSApplication::sharedApplication(MainThreadMarker::new().unwrap()),
        80,
    );
}

pub(super) fn run() {
    let mtm = MainThreadMarker::new().expect("the checks run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.finishLaunching();
    // SAFETY: a plain titled window, released by its owner.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(200.0, 200.0), NSSize::new(240.0, 120.0)),
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: the retained window owns its lifetime after close.
    unsafe { window.setReleasedWhenClosed(false) };
    let view = platform::AppView::new(
        mtm,
        platform::AppOptions {
            size: (240, 120),
            ..Default::default()
        },
    );
    let root = view.view();
    window.setContentView(Some(&root));
    view.load(platform::App::Rust(platform::Root::of::<Page>()));
    window.makeKeyAndOrderFront(None);
    app.activate();
    pump(&app, 300);

    press(&window, 40.0, 80.0);
    #[cfg(feature = "dev")]
    until(
        &app,
        "the secure input's focus is visible to the driver",
        || platform::text_input::test_focused(&window).is_some(),
    );
    type_text(&window, "1357");
    until(&app, "the typed text reaches the secure input", || {
        LENGTH.load(Ordering::SeqCst) == 4
    });
    window.close();
}
