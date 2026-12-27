use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use platform::clock::SystemTime;
use platform::folder;
use plugin_host::{EXTENSION, LARGEST_FILE, PROGRAM, Package, PackageError};
use ui::skin::Rect;

use super::kept::storage;

const SETTINGS: &str = "settings.json";
const WINDOWS: &str = "windows.json";
const DATA: &str = "data";

#[derive(Default)]
pub struct Watched {
    seen: BTreeMap<PathBuf, SystemTime>,
}

pub struct Change {
    pub path: PathBuf,
    pub package: Option<Result<Package, PackageError>>,
}

async fn changed_at(entry: &folder::Entry) -> Option<SystemTime> {
    if entry.is_folder && platform::RUNS_IN_A_PAGE {
        return None;
    }
    if entry.is_folder {
        return Some(folder::find(&entry.path.join(PROGRAM)).await?.changed);
    }
    entry.path.extension().filter(|extension| *extension == EXTENSION)?;
    Some(entry.changed)
}

pub async fn bytes_of(path: &Path) -> Result<Vec<u8>, PackageError> {
    folder::read(path, LARGEST_FILE).await.map_err(|e| if e.kind() == ErrorKind::FileTooLarge { PackageError::TooLarge } else { e.into() })
}

async fn read(path: &Path) -> Result<Package, PackageError> {
    if path.is_dir() { Package::from_folder(path) } else { Package::from_bytes(&bytes_of(path).await?) }
}

impl Watched {
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.seen.keys().map(PathBuf::as_path)
    }

    pub fn forget(&mut self, path: &Path) {
        self.seen.remove(path);
    }

    pub async fn changes(&mut self, folder: &Path) -> Vec<Change> {
        let Ok(entries) = folder::list(folder).await else { return Vec::new() };
        let mut found = BTreeMap::new();
        for entry in entries {
            if let Some(at) = changed_at(&entry).await {
                found.insert(entry.path, at);
            }
        }
        if found == self.seen {
            return Vec::new();
        }
        let gone = self.seen.keys().filter(|path| !found.contains_key(*path));
        let mut changes: Vec<Change> = gone.map(|path| Change { path: path.clone(), package: None }).collect();
        for (path, _) in found.iter().filter(|(path, at)| self.seen.get(*path) != Some(at)) {
            changes.push(Change { path: path.clone(), package: Some(read(path).await) });
        }
        self.seen = found;
        changes
    }
}

fn beside(path: &Path, file: &str) -> PathBuf {
    if path.is_dir() { path.join(file) } else { path.with_extension(file) }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saved {
    pub settings: Option<String>,
    pub windows: BTreeMap<String, Rect>,
    pub files: BTreeMap<String, Vec<u8>>,
}

impl Saved {
    pub async fn read(path: &Path) -> Self {
        let windows = folder::read(&beside(path, WINDOWS), LARGEST_FILE).await.unwrap_or_default();
        let windows: BTreeMap<String, [i32; 4]> = serde_json::from_slice(&windows).unwrap_or_default();
        Self {
            settings: folder::read(&settings(path), LARGEST_FILE).await.ok().and_then(|text| String::from_utf8(text).ok()),
            windows: windows.into_iter().map(|(name, [x, y, w, h])| (name, Rect::new(x, y, w, h))).collect(),
            files: storage::read(&data_folder(path)).await,
        }
    }
}

pub fn settings(path: &Path) -> PathBuf {
    beside(path, SETTINGS)
}

pub fn windows(path: &Path, windows: &BTreeMap<String, Rect>) -> (PathBuf, Vec<u8>) {
    let places: BTreeMap<&String, [i32; 4]> = windows.iter().map(|(name, at)| (name, [at.x, at.y, at.w, at.h])).collect();
    (beside(path, WINDOWS), serde_json::to_vec(&places).unwrap_or_default())
}

pub fn data_folder(path: &Path) -> PathBuf {
    beside(path, DATA)
}

pub fn packed(folder: &Path, id: &str) -> PathBuf {
    folder.join(format!("{id}.{EXTENSION}"))
}

pub async fn delete(path: &Path) -> std::io::Result<()> {
    folder::remove(path).await?;
    let gone = |result: std::io::Result<()>| result.or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) });
    for file in [SETTINGS, WINDOWS] {
        gone(folder::remove(&beside(path, file)).await)?;
    }
    gone(folder::remove_all(&data_folder(path)).await)
}

pub async fn saved_size(path: &Path) -> u64 {
    let mut files = folder::list(&data_folder(path)).await.unwrap_or_default();
    for file in [SETTINGS, WINDOWS] {
        files.extend(folder::find(&beside(path, file)).await);
    }
    files.iter().filter(|file| !file.is_folder).map(|file| file.length).sum()
}

#[cfg(test)]
mod tests {
    use platform::task::block_on;

    use super::*;

    #[test]
    fn nothing_of_a_removed_plugin_is_left_and_the_others_stay() {
        let folder = std::env::temp_dir().join(format!("plugin-store-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let (path, other) = (packed(&folder, "night-light"), packed(&folder, "night"));
        for path in [&path, &other] {
            std::fs::write(path, "x").expect("a file");
            std::fs::write(settings(path), "{}").expect("its settings");
            let (file, text) = windows(path, &BTreeMap::new());
            std::fs::write(file, text).expect("where its windows were");
            std::fs::create_dir_all(data_folder(path)).expect("a folder for its files");
            std::fs::write(data_folder(path).join("notes"), "12345").expect("a file of it");
            assert_eq!(block_on(saved_size(path)), 9);
            assert_eq!(block_on(Saved::read(path)).files.keys().collect::<Vec<_>>(), ["notes"]);
        }
        block_on(delete(&path)).expect("both files go");
        let mut left: Vec<_> = folder.read_dir().expect("the folder").flatten().map(|entry| entry.file_name()).collect();
        left.sort();
        assert_eq!(left, ["night.data", "night.plugin", "night.settings.json", "night.windows.json"]);
        assert!(block_on(delete(&path)).is_err());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_folder_that_cannot_be_read_takes_no_plugin_away() {
        let folder = std::env::temp_dir().join(format!("closed-plugins-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        std::fs::write(packed(&folder, "night-light"), "x").expect("a plugin");
        let mut watched = Watched::default();
        assert_eq!(block_on(watched.changes(&folder)).len(), 1);
        std::fs::remove_dir_all(&folder).expect("it goes");
        std::fs::write(&folder, "x").expect("a file where the folder was");
        assert!(block_on(watched.changes(&folder)).is_empty());
        std::fs::remove_file(&folder).expect("the file goes");
        assert!(block_on(watched.changes(&folder)).iter().all(|change| change.package.is_none()));
        assert_eq!(watched.paths().count(), 0, "a folder that is not there has no plugins");
    }

    #[test]
    fn a_file_that_is_too_large_is_not_read_whole() {
        let path = std::env::temp_dir().join(format!("large-package-{}.plugin", std::process::id()));
        let file = std::fs::File::create(&path).expect("a file");
        file.set_len(LARGEST_FILE as u64).expect("the largest one");
        assert_eq!(block_on(bytes_of(&path)).map(|bytes| bytes.len()).ok(), Some(LARGEST_FILE));
        file.set_len(LARGEST_FILE as u64 + 1).expect("one more byte");
        assert!(matches!(block_on(bytes_of(&path)), Err(PackageError::TooLarge)));
        drop(file);
        std::fs::remove_file(path).expect("the file of the test");
    }
}
