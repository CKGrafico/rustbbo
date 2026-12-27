use std::cell::RefCell;
use std::io;
use std::path::{Component, Path, PathBuf};

use js_sys::{ArrayBuffer, IteratorNext, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    File, FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemGetDirectoryOptions, FileSystemGetFileOptions, FileSystemHandle,
    FileSystemHandleKind, FileSystemRemoveOptions, FileSystemWritableFileStream,
};

use super::handed;
use crate::clock::{Duration, UNIX_EPOCH};
use crate::exchange::FolderEntry;

const NOT_FOUND: [&str; 2] = ["NotFoundError", "TypeMismatchError"];
const NOT_ALLOWED: &str = "NotAllowedError";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Missing {
    Make,
    Refuse,
}

struct Chosen {
    at: PathBuf,
    handle: FileSystemDirectoryHandle,
}

thread_local! {
    static CHOSEN: RefCell<Option<Chosen>> = const { RefCell::new(None) };
}

pub fn choose(at: PathBuf, handle: FileSystemDirectoryHandle) {
    CHOSEN.set(Some(Chosen { at, handle }));
}

fn failure(error: &JsValue) -> io::Error {
    let name = error.dyn_ref::<js_sys::Error>().map(|error| String::from(error.name())).unwrap_or_default();
    let kind = match name.as_str() {
        name if NOT_FOUND.contains(&name) => io::ErrorKind::NotFound,
        NOT_ALLOWED => io::ErrorKind::PermissionDenied,
        _ => io::ErrorKind::Other,
    };
    io::Error::new(kind, super::reason(error))
}

async fn root(path: &Path) -> Result<(FileSystemDirectoryHandle, PathBuf), JsValue> {
    let chosen = CHOSEN.with_borrow(|chosen| {
        let chosen = chosen.as_ref()?;
        Some((chosen.handle.clone(), path.strip_prefix(&chosen.at).ok()?.to_owned()))
    });
    if let Some(found) = chosen {
        return Ok(found);
    }
    let storage = web_sys::window().ok_or(JsValue::NULL)?.navigator().storage();
    Ok((JsFuture::from(storage.get_directory()).await?.dyn_into()?, path.to_owned()))
}

async fn folder(path: &Path, missing: Missing) -> Result<FileSystemDirectoryHandle, JsValue> {
    let (mut handle, rest) = root(path).await?;
    let options = FileSystemGetDirectoryOptions::new();
    options.set_create(missing == Missing::Make);
    for part in rest.components() {
        let Component::Normal(name) = part else { continue };
        let inside = handle.get_directory_handle_with_options(&name.to_string_lossy(), &options);
        handle = JsFuture::from(inside).await?.dyn_into()?;
    }
    Ok(handle)
}

fn split(path: &Path) -> Result<(&Path, String), JsValue> {
    let name = path.file_name().ok_or(JsValue::NULL)?.to_string_lossy().into_owned();
    Ok((path.parent().unwrap_or(Path::new("")), name))
}

async fn file(path: &Path, missing: Missing) -> Result<FileSystemFileHandle, JsValue> {
    let (parent, name) = split(path)?;
    let options = FileSystemGetFileOptions::new();
    options.set_create(missing == Missing::Make);
    let handle = folder(parent, missing).await?.get_file_handle_with_options(&name, &options);
    JsFuture::from(handle).await?.dyn_into()
}

async fn entry(path: PathBuf, handle: &FileSystemHandle) -> Result<FolderEntry, JsValue> {
    if handle.kind() == FileSystemHandleKind::Directory {
        return Ok(FolderEntry { path, is_folder: true, length: 0, changed: UNIX_EPOCH });
    }
    let file: File = JsFuture::from(handle.unchecked_ref::<FileSystemFileHandle>().get_file()).await?.dyn_into()?;
    let changed = UNIX_EPOCH + Duration::from_millis(file.last_modified() as u64);
    Ok(FolderEntry { path, is_folder: false, length: file.size() as u64, changed })
}

async fn entries(path: &Path) -> Result<Vec<FolderEntry>, JsValue> {
    let inside = folder(path, Missing::Refuse).await?.values();
    let mut found = Vec::new();
    loop {
        let next: IteratorNext = JsFuture::from(inside.next()?).await?.unchecked_into();
        if next.done() {
            return Ok(found);
        }
        let handle: FileSystemHandle = next.value().unchecked_into();
        match entry(path.join(handle.name()), &handle).await {
            Ok(entry) => found.push(entry),
            Err(e) if failure(&e).kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
}

async fn contents(path: &Path, largest: usize) -> Result<Option<Vec<u8>>, JsValue> {
    let file: File = JsFuture::from(file(path, Missing::Refuse).await?.get_file()).await?.dyn_into()?;
    if file.size() > largest as f64 {
        return Ok(None);
    }
    let buffer: ArrayBuffer = JsFuture::from(file.array_buffer()).await?.dyn_into()?;
    Ok(Some(Uint8Array::new(&buffer).to_vec()))
}

async fn put(path: &Path, bytes: &[u8]) -> Result<(), JsValue> {
    let file = file(path, Missing::Make).await?;
    let stream: FileSystemWritableFileStream = JsFuture::from(file.create_writable()).await?.dyn_into()?;
    JsFuture::from(stream.write_with_js_u8_array(&Uint8Array::from(bytes))?).await?;
    JsFuture::from(stream.close()).await?;
    Ok(())
}

async fn take_away(path: &Path, options: &FileSystemRemoveOptions) -> Result<(), JsValue> {
    let (parent, name) = split(path)?;
    let parent = folder(parent, Missing::Refuse).await?;
    JsFuture::from(parent.remove_entry_with_options(&name, options)).await?;
    Ok(())
}

pub async fn list(folder: &Path) -> io::Result<Vec<FolderEntry>> {
    match entries(folder).await.map_err(|e| failure(&e)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        found => found,
    }
}

pub async fn find(path: &Path) -> Option<FolderEntry> {
    let handle = file(path, Missing::Refuse).await.ok()?;
    entry(path.to_owned(), &handle).await.ok()
}

pub async fn read(path: &Path, largest: usize) -> io::Result<Vec<u8>> {
    if let Some(bytes) = handed::take(path) {
        return if bytes.len() > largest { Err(io::ErrorKind::FileTooLarge.into()) } else { Ok(bytes) };
    }
    contents(path, largest).await.map_err(|e| failure(&e))?.ok_or_else(|| io::ErrorKind::FileTooLarge.into())
}

pub async fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    put(path, bytes).await.map_err(|e| failure(&e))
}

pub async fn rename(from: &Path, to: &Path) -> io::Result<()> {
    write(to, &read(from, usize::MAX).await?).await?;
    remove(from).await
}

pub async fn remove(path: &Path) -> io::Result<()> {
    take_away(path, &FileSystemRemoveOptions::new()).await.map_err(|e| failure(&e))
}

pub async fn remove_all(path: &Path) -> io::Result<()> {
    let options = FileSystemRemoveOptions::new();
    options.set_recursive(true);
    take_away(path, &options).await.map_err(|e| failure(&e))
}
