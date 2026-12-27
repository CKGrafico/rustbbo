use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use super::files;
use crate::exchange::FolderEntry;

fn entry(path: &Path) -> Option<FolderEntry> {
    let data = path.metadata().ok()?;
    Some(FolderEntry { path: path.to_owned(), is_folder: data.is_dir(), length: data.len(), changed: data.modified().ok()? })
}

pub async fn list(folder: &Path) -> io::Result<Vec<FolderEntry>> {
    match folder.read_dir() {
        Ok(inside) => Ok(inside.flatten().filter_map(|found| entry(&found.path())).collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

pub async fn find(path: &Path) -> Option<FolderEntry> {
    entry(path)
}

pub async fn read(path: &Path, largest: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(largest as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > largest { Err(io::ErrorKind::FileTooLarge.into()) } else { Ok(bytes) }
}

pub async fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    files::replace(path, bytes)
}

pub async fn rename(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

pub async fn remove(path: &Path) -> io::Result<()> {
    fs::remove_file(path)
}

pub async fn remove_all(path: &Path) -> io::Result<()> {
    fs::remove_dir_all(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::block_on;

    #[test]
    fn a_file_is_written_found_moved_and_removed() {
        let folder = std::env::temp_dir().join(format!("folder-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let (first, second) = (folder.join("inside/first"), folder.join("inside/second"));
        block_on(async {
            assert!(list(&folder).await.expect("no folder is an empty one").is_empty() && find(&first).await.is_none());
            write(&first, b"12345").await.expect("its folder is made too");
            assert_eq!(read(&first, 5).await.expect("the file"), b"12345");
            assert_eq!(read(&first, 4).await.map_err(|e| e.kind()), Err(io::ErrorKind::FileTooLarge));
            assert!(list(&first).await.is_err(), "a file is not a folder");
            rename(&first, &second).await.expect("another name");
            let found: Vec<_> =
                list(&folder.join("inside")).await.expect("the folder").into_iter().map(|entry| (entry.path, entry.length)).collect();
            assert_eq!(found, [(second.clone(), 5)]);
            remove(&second).await.expect("it goes");
            assert_eq!(remove(&second).await.map_err(|e| e.kind()), Err(io::ErrorKind::NotFound));
            remove_all(&folder).await.expect("nothing is left");
        });
        assert!(!folder.exists());
    }
}
