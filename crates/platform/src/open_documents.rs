//! Files the operating system asks the app to open: on macOS, a double-click in Finder, a drop on
//! the Dock icon, or `open -a Cutset file.fcproj` (docs/adr/0003-open-documents.md).
//!
//! macOS does not pass these files on the command line. It sends an "open documents" Apple Event,
//! and AppKit hands it to the application delegate's `application:openURLs:`. The delegate is
//! winit's, which has no such method, so AppKit fell back to its document controller and showed
//! "Cutset cannot open files in the Video Editing Project format" (upstream #1229 only registered
//! the document type). [`install`] adds the method to the delegate's class while the app finishes
//! launching, before AppKit delivers the event of a cold start.
//!
//! The paths wait in a queue: [`take`] drains it (the app does at startup, to open them instead of
//! Home or the demo, and on every pass after that), and the waker set with [`set_waker`] asks for
//! a pass when they arrive while the app is already running. On other systems files arrive as
//! command-line arguments, [`install`] does nothing and the queue stays empty.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// Paths received and not yet taken.
static PENDING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
/// Asks the UI for a pass (egui's `request_repaint`).
static WAKER: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

/// Start receiving open-documents requests. Call once on the main thread, before the event loop
/// runs; returns whether this system delivers them this way (macOS).
pub fn install() -> bool {
    #[cfg(target_os = "macos")]
    {
        ffi::observe_launch()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// Call `wake` whenever paths arrive (only the first waker set is kept).
pub fn set_waker(wake: impl Fn() + Send + Sync + 'static) {
    let _ = WAKER.set(Box::new(wake));
}

/// The paths received since the last call, in the order they arrived.
pub fn take() -> Vec<PathBuf> {
    PENDING.lock().map(|mut pending| std::mem::take(&mut *pending)).unwrap_or_default()
}

/// Queue `paths` and wake the UI.
fn receive(paths: Vec<PathBuf>) {
    if paths.is_empty() {
        return;
    }
    if let Ok(mut pending) = PENDING.lock() {
        pending.extend(paths);
    }
    if let Some(wake) = WAKER.get() {
        wake();
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod ffi {
    use std::ffi::CStr;
    use std::path::PathBuf;
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2::ffi::class_addMethod;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::sel;
    use objc2_app_kit::{NSApplication, NSApplicationWillFinishLaunchingNotification};
    use objc2_foundation::{MainThreadMarker, NSArray, NSNotification, NSNotificationCenter, NSURL};

    /// `-(void)application:(NSApplication *)app openURLs:(NSArray<NSURL *> *)urls`.
    const TYPES: &CStr = c"v@:@@";

    type OpenUrls = extern "C-unwind" fn(&AnyObject, Sel, &NSApplication, &NSArray<NSURL>);

    /// Watch for `NSApplicationWillFinishLaunchingNotification`: by then winit has set its delegate,
    /// and AppKit has not yet delivered the launch's open-documents event.
    pub(super) fn observe_launch() -> bool {
        if MainThreadMarker::new().is_none() {
            log::warn!("open documents: not installed off the main thread");
            return false;
        }
        let block = RcBlock::new(|_: NonNull<NSNotification>| add_open_urls());
        let center = NSNotificationCenter::defaultCenter();
        // SAFETY: the notification name is AppKit's own constant, read once on the main thread;
        // `obj` is nil (any sender) and so is `queue`, so the block runs synchronously on the
        // posting thread, the main thread. The block only calls `add_open_urls`, which checks
        // that it is on the main thread. The returned observer token is kept for the life of the
        // process (it is posted once per launch; the observer is never removed).
        let token = unsafe { center.addObserverForName_object_queue_usingBlock(Some(NSApplicationWillFinishLaunchingNotification), None, None, &block) };
        std::mem::forget(token);
        true
    }

    /// Add `application:openURLs:` to the class of the app's current delegate.
    fn add_open_urls() {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let Some(delegate) = NSApplication::sharedApplication(mtm).delegate() else {
            log::warn!("open documents: the application has no delegate");
            return;
        };
        let object: &AnyObject = delegate.as_ref();
        let class: &AnyClass = object.class();
        let open_urls: OpenUrls = open_urls;
        // SAFETY: `Imp` is the untyped function pointer the runtime stores; the runtime calls it
        // back with the signature `TYPES` declares, which is the signature of `open_urls`.
        let imp = unsafe { std::mem::transmute::<OpenUrls, Imp>(open_urls) };
        // SAFETY: `class` is a registered class (the class of a live object); `class_addMethod`
        // only adds the method when the class does not implement it already (it returns NO and
        // changes nothing otherwise) and does not mutate the class through the shared reference
        // in a way Rust observes. `TYPES` is a NUL-terminated encoding matching `open_urls`.
        let added = unsafe { class_addMethod(std::ptr::from_ref(class).cast_mut(), sel!(application:openURLs:), imp, TYPES.as_ptr()) };
        if !added.as_bool() {
            log::warn!("open documents: the delegate already handles application:openURLs:");
        }
    }

    /// AppKit's call. No panic may unwind into AppKit, so the work runs under `catch_unwind`.
    extern "C-unwind" fn open_urls(_this: &AnyObject, _cmd: Sel, _app: &NSApplication, urls: &NSArray<NSURL>) {
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::receive(file_paths(urls))));
        if caught.is_err() {
            log::error!("open documents: a panic while receiving files was stopped");
        }
    }

    /// The local file paths among `urls` (other URL schemes are not files to open).
    fn file_paths(urls: &NSArray<NSURL>) -> Vec<PathBuf> {
        urls.iter().filter(|url| url.isFileURL()).filter_map(|url| url.path().map(|p| PathBuf::from(p.to_string()))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn received_paths_are_taken_once_in_order() {
        let before = take();
        receive(vec![PathBuf::from("/a.fcproj")]);
        receive(Vec::new());
        receive(vec![PathBuf::from("/b.mov"), PathBuf::from("/c.wav")]);
        let got = take();
        assert!(before.iter().all(|p| !got.contains(p)));
        assert_eq!(got, ["/a.fcproj", "/b.mov", "/c.wav"].map(PathBuf::from));
        assert!(take().is_empty(), "a second take returns nothing");
    }
}
