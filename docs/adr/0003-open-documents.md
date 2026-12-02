# ADR 0003: receive the files macOS asks the app to open, in `crates/platform`

- **Status:** proposed (2026-12-02). The owner asked for the bug to be fixed; approval of this
  extra `unsafe` scope is recorded here when given. Extends the scope of
  [ADR 0001](0001-platform-ffi.md), whose containment rules apply unchanged.

## Context

Double-clicking a `.fcproj` in Finder started Cutset and showed "The document “X.fcproj” could not
be opened. Cutset cannot open files in the Video Editing Project format." Dropping a project or a
clip on the Dock icon did the same. Upstream issue storytold/filmcraft#1229 reported it; its fix
(storytold/filmcraft#1310) declared the document type in `Info.plist` only.

macOS does not pass such files on the command line. It sends an "open documents" Apple Event, and
AppKit calls the application delegate's `application:openURLs:`. The delegate is winit's
(`WinitApplicationDelegate`), which does not implement it, so AppKit falls back to its document
controller, which knows no document class for the type and shows the error. winit 0.30 has no API
for these files, and replacing its delegate would lose the launch and terminate callbacks winit
depends on. Adding the method needs the Objective-C runtime, which is `unsafe` Rust. ADR 0001
allows `unsafe` only for OS media FFI and says anything else needs a new decision: this is that
decision.

## Decision

`crates/platform` may also receive the files the operating system asks the app to open, in one
FFI module (`open_documents`), under ADR 0001's containment rules:

1. `#[allow(unsafe_code)]` is on the macOS-only `ffi` submodule; the queue and the public API are
   safe code. Every `unsafe` block carries a `// SAFETY:` comment.
2. The module observes `NSApplicationWillFinishLaunchingNotification` (posted after winit has set
   its delegate, before AppKit delivers a cold start's open-documents event) and adds
   `application:openURLs:` to the delegate's class with `class_addMethod`, which changes nothing if
   the class already has the method. It replaces no existing method.
3. The added method runs under `catch_unwind`: no panic reaches AppKit. It only queues the local
   file paths and calls the waker.
4. The public API is `install()`, `set_waker(..)` and `take() -> Vec<PathBuf>`, safe on every
   target. Elsewhere `install()` returns `false` and the queue stays empty: Windows and Linux pass
   these files as command-line arguments, which the app already handles.

The app takes the queue at startup (so a project opened from Finder opens instead of Home or the
demo) and on every pass after that, through the same path as a file dropped on the window: a
project opens as File ▸ Open would, asking about unsaved changes first; media are imported.

## Consequences

- Finder double-clicks, the Dock icon and `open -a Cutset X` open projects and import media.
- A winit upgrade that implements `application:openURLs:` itself makes `class_addMethod` return
  `NO`; the module logs it and winit's own handling applies, so this module can then be removed.
- Verified by hand on a bundled build: double-click a project with the app closed and while it is
  running. The queue is covered by a unit test; the AppKit path has no automated test.
