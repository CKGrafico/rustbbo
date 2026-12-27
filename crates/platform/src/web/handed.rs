use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{DragEvent, Event, File, FileList, HtmlInputElement};

use super::task;

const PLACE: &str = "handed";
const LARGEST: f64 = (64 << 20) as f64;

thread_local! {
    static EXTENSION: Cell<&'static str> = const { Cell::new("") };
    static WAITING: RefCell<VecDeque<PathBuf>> = const { RefCell::new(VecDeque::new()) };
    static CONTENTS: RefCell<BTreeMap<PathBuf, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
}

fn is_wanted(file: &File) -> bool {
    let name = file.name();
    let extension = Path::new(&name).extension();
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION.get())) && file.size() <= LARGEST
}

async fn keep(file: File) -> Result<(), JsValue> {
    let buffer: ArrayBuffer = JsFuture::from(file.array_buffer()).await?.dyn_into()?;
    let path = Path::new(PLACE).join(file.name());
    CONTENTS.with_borrow_mut(|contents| contents.insert(path.clone(), Uint8Array::new(&buffer).to_vec()));
    WAITING.with_borrow_mut(|waiting| waiting.push_back(path));
    Ok(())
}

fn receive(files: Option<FileList>) {
    let Some(files) = files else { return };
    for file in (0..files.length()).filter_map(|at| files.get(at)).filter(is_wanted) {
        task::spawn("handed-file", async move || {
            if let Err(e) = keep(file).await {
                log::warn!("a file is not read: {}", super::reason(&e));
            }
        });
    }
}

fn on_page(kind: &str, answer: impl Fn(DragEvent) + 'static) -> Result<(), JsValue> {
    let answer = Closure::<dyn Fn(DragEvent)>::new(answer).into_js_value();
    web_sys::window().ok_or(JsValue::NULL)?.add_event_listener_with_callback(kind, answer.unchecked_ref())
}

pub fn listen(extension: &'static str) {
    EXTENSION.set(extension);
    let over = on_page("dragover", |event| event.prevent_default());
    let dropped = on_page("drop", |event| {
        event.prevent_default();
        receive(event.data_transfer().and_then(|carried| carried.files()));
    });
    if let Err(e) = over.and(dropped) {
        log::warn!("files cannot be dropped here: {}", super::reason(&e));
    }
}

fn open_picker() -> Result<(), JsValue> {
    let document = web_sys::window().and_then(|window| window.document()).ok_or(JsValue::NULL)?;
    let input: HtmlInputElement = document.create_element("input")?.dyn_into()?;
    input.set_type("file");
    input.set_accept(&format!(".{}", EXTENSION.get()));
    let chosen = Closure::once_into_js(|event: Event| {
        let input = event.target().and_then(|target| target.dyn_into::<HtmlInputElement>().ok());
        receive(input.and_then(|input| input.files()));
    });
    input.add_event_listener_with_callback("change", chosen.unchecked_ref())?;
    input.click();
    Ok(())
}

pub fn ask() {
    if let Err(e) = open_picker() {
        log::warn!("a file cannot be chosen: {}", super::reason(&e));
    }
}

pub fn next() -> Option<PathBuf> {
    WAITING.with_borrow_mut(VecDeque::pop_front)
}

pub fn take(path: &Path) -> Option<Vec<u8>> {
    CONTENTS.with_borrow_mut(|contents| contents.remove(path))
}
