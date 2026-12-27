use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{ClipboardEvent, HtmlDocument};

use super::task;
use crate::clock::Duration;

const PLAIN: &str = "text/plain";
const PASTE_EVENT_WAIT: Duration = Duration::from_millis(100);

#[derive(Default)]
struct Paste {
    is_awaited: Cell<bool>,
    text: RefCell<Option<String>>,
}

impl Paste {
    fn arrive(&self, text: Option<String>) {
        if self.is_awaited.replace(false) {
            *self.text.borrow_mut() = text;
        }
    }
}

// A page inside another one, as in the Chrome extension, may not use `navigator.clipboard`: only the events of the browser
// reach the clipboard there.
pub struct Clipboard {
    paste: Rc<Paste>,
}

impl Default for Clipboard {
    fn default() -> Self {
        let paste = Rc::new(Paste::default());
        if let Err(e) = listen(&paste) {
            log::warn!("clipboard not heard: {}", super::reason(&e));
        }
        Self { paste }
    }
}

fn document() -> Option<HtmlDocument> {
    web_sys::window()?.document()?.dyn_into().ok()
}

fn listen(paste: &Rc<Paste>) -> Result<(), JsValue> {
    let paste = paste.clone();
    let heard = Closure::<dyn FnMut(ClipboardEvent)>::new(move |event: ClipboardEvent| {
        paste.arrive(event.clipboard_data().and_then(|data| data.get_data(PLAIN).ok()));
    });
    document().ok_or(JsValue::NULL)?.add_event_listener_with_callback("paste", heard.as_ref().unchecked_ref())?;
    heard.forget();
    Ok(())
}

fn browser_clipboard() -> Option<web_sys::Clipboard> {
    let window = web_sys::window().filter(web_sys::Window::is_secure_context)?;
    Some(window.navigator().clipboard())
}

fn copy_with_an_event(text: String) -> Result<bool, JsValue> {
    let document = document().ok_or(JsValue::NULL)?;
    let fill = Closure::<dyn FnMut(ClipboardEvent)>::new(move |event: ClipboardEvent| {
        if let Some(data) = event.clipboard_data()
            && data.set_data(PLAIN, &text).is_ok()
        {
            event.prevent_default();
        }
    });
    let listener = fill.as_ref().unchecked_ref();
    document.add_event_listener_with_callback("copy", listener)?;
    let copied = document.exec_command("copy");
    document.remove_event_listener_with_callback("copy", listener)?;
    copied
}

impl Clipboard {
    pub fn write(&mut self, text: String) {
        task::spawn("clipboard-write", async move || {
            if let Some(clipboard) = browser_clipboard()
                && JsFuture::from(clipboard.write_text(&text)).await.is_ok()
            {
                return;
            }
            match copy_with_an_event(text) {
                Ok(true) => {}
                Ok(false) => log::warn!("clipboard not written"),
                Err(e) => log::warn!("clipboard not written: {}", super::reason(&e)),
            }
        });
    }

    pub fn request(&mut self) {
        self.paste.text.take();
        self.paste.is_awaited.set(true);
        let paste = self.paste.clone();
        task::spawn("clipboard-read", async move || {
            task::sleep(PASTE_EVENT_WAIT).await;
            if !paste.is_awaited.get() {
                return;
            }
            let Some(clipboard) = browser_clipboard() else { return };
            match JsFuture::from(clipboard.read_text()).await {
                Ok(text) => paste.arrive(text.as_string()),
                Err(e) => log::warn!("clipboard not read: {}", super::reason(&e)),
            }
        });
    }

    pub fn take(&mut self) -> Option<String> {
        self.paste.text.take().filter(|text| !text.is_empty())
    }
}
