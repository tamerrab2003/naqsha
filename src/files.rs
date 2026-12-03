//! Opening and saving files. The desktop app uses native file dialogs and the disk; the browser
//! version uses the browser's file picker, downloads and the page URL.
use crate::app::App;
use std::path::PathBuf;

/// What a picked file is for.
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(not(feature = "pro"), allow(dead_code))]
pub enum Purpose { Open, Script, Pipeline, Flows, Image, /** a file for a Pro feature, by name */ Ext(&'static str) }

/// A file the user chose, read into memory.
pub struct Picked {
    pub purpose: Purpose,
    pub name: String,
    /// Where it lives on disk (desktop only).
    pub path: Option<PathBuf>,
    pub bytes: Result<Vec<u8>, String>,
}

pub type Filters = &'static [(&'static str, &'static [&'static str])];

pub const OPEN_FILTERS: Filters = &[
    ("All supported", &["nqs", "schx", "vsdx", "drawio", "xml", "svg", "json", "yml", "yaml", "groovy", "jenkinsfile"]),
    ("Naqsha diagram", &["nqs", "schx"]),
    ("Microsoft Visio", &["vsdx"]),
    ("draw.io / diagrams.net", &["drawio", "xml"]),
    ("SVG", &["svg"]),
    ("CI/CD pipeline (GitHub, GitLab, Azure, Bitbucket, Jenkins)", &["yml", "yaml", "groovy", "jenkinsfile"]),
    ("Node-RED flows", &["json"]),
];

/// True in the browser build.
pub const WEB: bool = cfg!(target_arch = "wasm32");
/// What holds one diagram: a window on the desktop, a tab in the browser.
pub const WINDOW: &str = if WEB { "tab" } else { "window" };

/// Files picked, waiting for the next frame.
static PICKED: std::sync::Mutex<Vec<Picked>> = std::sync::Mutex::new(Vec::new());
/// Answers to save / folder dialogs: the question's number and the path chosen (None: cancelled).
static ANSWERS: std::sync::Mutex<Vec<(u64, Option<PathBuf>)>> = std::sync::Mutex::new(Vec::new());

/// What to do with a path once the user has chosen it (on the main thread, in a frame).
pub type Then = Box<dyn FnOnce(&mut App, &egui::Painter, PathBuf)>;

fn wake() { if let Some(c) = crate::platform::CTX.get() { c.request_repaint(); } }

/// Wait for a dialog's answer on a helper thread.
///
/// Every desktop dialog is asked for this way. A dialog that blocks (rfd's plain `FileDialog`)
/// runs its own event loop inside our frame, and on macOS winit aborts the app when any event
/// (a repaint request, the window losing focus) arrives while that loop runs. The async dialog
/// opens as a sheet and returns at once; its answer comes here.
#[cfg(not(target_arch = "wasm32"))]
fn when_answered<T: Send + 'static>(fut: impl std::future::Future<Output = T> + Send + 'static, then: impl FnOnce(T) + Send + 'static) {
    std::thread::spawn(move || { then(block_on(fut)); wake(); });
}

/// Run a future to its end on this thread.
#[cfg(not(target_arch = "wasm32"))]
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};
    struct Unpark(std::thread::Thread);
    impl Wake for Unpark { fn wake(self: Arc<Self>) { self.0.unpark(); } }
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut f = std::pin::pin!(f);
    loop {
        match f.as_mut().poll(&mut cx) { Poll::Ready(v) => return v, Poll::Pending => std::thread::park() }
    }
}

/// Add an extension from the first filter when the name has none.
fn with_ext(p: PathBuf, filters: Filters) -> PathBuf {
    if p.extension().is_none() { p.with_extension(filters.first().and_then(|f| f.1.first()).copied().unwrap_or("nqs")) } else { p }
}

impl App {
    /// Ask for a file. The result arrives through `take_picked`, a frame or more later.
    pub fn pick_file(&mut self, purpose: Purpose, title: &str, filters: Filters) {
        let mut d = rfd::AsyncFileDialog::new().set_title(title);
        for (n, e) in filters { d = d.add_filter(*n, e); }
        #[cfg(not(target_arch = "wasm32"))]
        when_answered(d.pick_file(), move |h| {
            if let Some(h) = h {
                let p = h.path().to_path_buf();
                let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let bytes = std::fs::read(&p).map_err(|e| e.to_string());
                if let Ok(mut q) = PICKED.lock() { q.push(Picked { purpose, name, path: Some(p), bytes }); }
            }
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            if let Some(h) = d.pick_file().await {
                let bytes = h.read().await;
                if let Ok(mut q) = PICKED.lock() { q.push(Picked { purpose, name: h.file_name(), path: None, bytes: Ok(bytes) }); }
                wake();
            }
        });
    }

    pub fn take_picked(&mut self) -> Vec<Picked> {
        let mut v = std::mem::take(&mut self.picked);
        if let Ok(mut q) = PICKED.lock() { v.extend(q.drain(..)); }
        v
    }

    /// Ask where to save; `then` gets the path (with an extension) in a later frame. Nothing
    /// happens if the user cancels. In the browser a save is a download, so the name is used as is.
    pub fn ask_save(&mut self, title: &str, name: &str, filters: Filters, then: impl FnOnce(&mut App, &egui::Painter, PathBuf) + 'static) {
        let id = self.ask(Box::new(then));
        // debug builds only: NAQSHA_SAVE_TO=<folder> saves there without asking (screen recordings,
        // headless tests: a display without a file-chooser service can't show the dialog)
        #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
        if let Some(dir) = std::env::var_os("NAQSHA_SAVE_TO") {
            if let Ok(mut q) = ANSWERS.lock() { q.push((id, Some(with_ext(PathBuf::from(dir).join(name), filters)))); }
            wake();
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut d = rfd::AsyncFileDialog::new().set_title(title).set_file_name(name);
            for (n, e) in filters { d = d.add_filter(*n, e); }
            when_answered(d.save_file(), move |h| {
                if let Ok(mut q) = ANSWERS.lock() { q.push((id, h.map(|h| with_ext(h.path().to_path_buf(), filters)))); }
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = title;
            if let Ok(mut q) = ANSWERS.lock() { q.push((id, Some(with_ext(PathBuf::from(name), filters)))); }
            wake();
        }
    }

    /// Ask for a folder (desktop); `then` gets it in a later frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ask_folder(&mut self, title: &str, then: impl FnOnce(&mut App, &egui::Painter, PathBuf) + 'static) {
        let id = self.ask(Box::new(then));
        when_answered(rfd::AsyncFileDialog::new().set_title(title).pick_folder(), move |h| {
            if let Ok(mut q) = ANSWERS.lock() { q.push((id, h.map(|h| h.path().to_path_buf()))); }
        });
    }

    fn ask(&mut self, then: Then) -> u64 {
        self.ask_seq += 1;
        self.asks.push((self.ask_seq, then));
        self.ask_seq
    }

    /// Carry out what was waiting for a save or folder dialog that has been answered.
    pub fn handle_answers(&mut self, painter: &egui::Painter) {
        let answers: Vec<(u64, Option<PathBuf>)> = ANSWERS.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default();
        for (id, path) in answers {
            let Some(i) = self.asks.iter().position(|a| a.0 == id) else { continue };
            let (_, then) = self.asks.remove(i);
            if let Some(p) = path { then(self, painter, p); }
        }
    }
}

/// A file dropped onto the page: read it, then open it like a picked file.
#[cfg(target_arch = "wasm32")]
pub fn read_dropped(f: egui::DroppedFileHandle) {
    wasm_bindgen_futures::spawn_local(async move {
        let name = f.path().file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let lower = name.to_lowercase();
        let purpose = if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") { Purpose::Image } else { Purpose::Open };
        let bytes = f.bytes_async().await;
        if let Ok(mut q) = PICKED.lock() { q.push(Picked { purpose, name, path: None, bytes }); }
        wake();
    });
}

/// Hand a file to the browser as a download.
#[cfg(target_arch = "wasm32")]
pub fn download(name: &str, bytes: &[u8], mime: &str) -> Result<(), String> {
    use wasm_bindgen::JsCast;
    let err = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts).map_err(err)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(err)?;
    let win = web_sys::window().ok_or("no window")?;
    let doc = win.document().ok_or("no document")?;
    let a: web_sys::HtmlAnchorElement = doc.create_element("a").map_err(err)?.dyn_into().map_err(|_| "no anchor".to_string())?;
    a.set_href(&url);
    a.set_download(name);
    a.click();
    // let the download start before the object URL goes away
    let revoke = wasm_bindgen::closure::Closure::once_into_js(move || { let _ = web_sys::Url::revoke_object_url(&url); });
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 60_000);
    Ok(())
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn mime_for(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "vsdx" => "application/vnd.ms-visio.drawing.main+xml",
        "drawio" => "application/vnd.jgraph.mxfile",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "csv" => "text/csv",
        "dxf" => "image/vnd.dxf",
        _ => "application/json",
    }
}

/// Write a finished file: to `path` on the desktop, as a download (named after `path`) on the web.
pub fn deliver(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    { std::fs::write(path, bytes).map_err(|e| e.to_string()) }
    #[cfg(target_arch = "wasm32")]
    {
        let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "diagram".into());
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        download(&name, bytes, mime_for(&ext))
    }
}

// ---------------------------------------------------------------- browser page integration

/// The browser tab: title, "leave page?" warning, and handing a document to a new tab.
#[cfg(target_arch = "wasm32")]
pub mod web {
    use wasm_bindgen::JsCast;

    pub fn set_title(t: &str) {
        if let Some(d) = web_sys::window().and_then(|w| w.document()) { d.set_title(t); }
    }

    /// Warn before closing or reloading the tab while there are unsaved changes.
    pub fn install_unload_guard() {
        let Some(win) = web_sys::window() else { return };
        let f = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(|e: web_sys::BeforeUnloadEvent| {
            if crate::platform::DIRTY.load(std::sync::atomic::Ordering::SeqCst) {
                e.prevent_default();
                e.set_return_value("You have unsaved changes");
            }
        });
        win.set_onbeforeunload(Some(f.as_ref().unchecked_ref()));
        f.forget();
    }

    fn storage() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }

    pub fn param(name: &str) -> Option<String> {
        let search = web_sys::window()?.location().search().ok()?;
        web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(name)
    }

    /// Open a document in a new browser tab. Returns false if the browser blocked the new tab.
    pub fn open_in_new_tab(doc: &crate::model::Document, name: &str) -> bool {
        let Some(win) = web_sys::window() else { return false };
        let key = format!("naqsha-handoff-{}", (js_sys::Math::random() * 1e12) as u64);
        let Ok(json) = serde_json::to_string(&(doc, name)) else { return false };
        let Some(st) = storage() else { return false };
        if st.set_item(&key, &json).is_err() { return false; }
        let path = win.location().pathname().unwrap_or_default();
        match win.open_with_url_and_target(&format!("{path}?doc={key}"), "_blank") {
            Ok(Some(_)) => true,
            _ => { let _ = st.remove_item(&key); false }
        }
    }

    /// What this tab was opened with: a handed-over document (`?doc=`) or a template (`?template=`).
    pub fn start_document() -> Option<(crate::model::Document, String)> {
        if let Some(key) = param("doc") {
            let st = storage()?;
            let json = st.get_item(&key).ok()??;
            let _ = st.remove_item(&key);
            return serde_json::from_str(&json).ok();
        }
        if let Some(id) = param("template") {
            // built-in templates by id (`?template=cicd`), Pro ones with their prefix (`?template=pro:pump_station`)
            let e = crate::templates::builtin().into_iter().chain(crate::pro::templates()).find(|e| e.id == id)?;
            return Some((e.doc, e.name.to_string()));
        }
        None
    }

    /// Running in a browser on a Mac (shortcuts use ⌘ there)?
    pub fn is_mac() -> bool {
        web_sys::window().and_then(|w| w.navigator().user_agent().ok()).map_or(false, |ua| ua.contains("Mac"))
    }
}
