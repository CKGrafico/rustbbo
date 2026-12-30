use std::path::{Path, PathBuf};

use crate::project::Project;
use crate::{Trouble, dev, files, home};

const FOLDER: &str = "gallery";
const FILES: [(&str, &[u8]); 14] = [
    ("Cargo.toml", include_bytes!("../gallery/Cargo.toml.txt")),
    ("src/lib.rs", include_bytes!("../gallery/src/lib.rs")),
    ("src/pages.rs", include_bytes!("../gallery/src/pages.rs")),
    ("texts/es.json", include_bytes!("../gallery/texts/es.json")),
    ("images/icon.png", include_bytes!("../gallery/images/icon.png")),
    ("images/buttons.png", include_bytes!("../gallery/images/buttons.png")),
    ("images/fields.png", include_bytes!("../gallery/images/fields.png")),
    ("images/choices.png", include_bytes!("../gallery/images/choices.png")),
    ("images/lists.png", include_bytes!("../gallery/images/lists.png")),
    ("images/tables.png", include_bytes!("../gallery/images/tables.png")),
    ("images/words.png", include_bytes!("../gallery/images/words.png")),
    ("images/messages.png", include_bytes!("../gallery/images/messages.png")),
    ("images/drawings.png", include_bytes!("../gallery/images/drawings.png")),
    ("images/colours.png", include_bytes!("../gallery/images/colours.png")),
];

fn write(folder: &Path) -> Result<(), Trouble> {
    for (name, bytes) in FILES {
        let path = folder.join(name);
        if std::fs::read(&path).is_ok_and(|old| old == bytes) {
            continue;
        }
        files::write(&path, bytes)?;
    }
    Ok(())
}

pub fn open(client: Option<PathBuf>, language: Option<&str>) -> Result<(), Trouble> {
    let folder = home::folder()?.join(FOLDER);
    write(&folder)?;
    println!("Its code is in {}. Change it and save to see what happens: the next time it begins anew", folder.display());
    dev::follow(vec![Project::open(&folder)?], client, language)
}

#[cfg(test)]
mod tests {
    use plugins::permission::Permission;

    use super::*;
    use crate::uses::Uses;

    fn code() -> String {
        let is_code = |name: &str| name.starts_with("src/");
        FILES.iter().filter(|(name, _)| is_code(name)).map(|(_, bytes)| String::from_utf8_lossy(bytes)).collect()
    }

    #[test]
    fn the_gallery_is_a_plugin_without_gaps_that_declares_what_it_uses() {
        let folder = std::env::temp_dir().join(format!("gallery-{}", std::process::id()));
        write(&folder).expect("the files");
        let project = Project::open(&folder).expect("a plugin");
        assert_eq!(project.gaps(), Vec::<String>::new());
        std::fs::remove_dir_all(&folder).expect("the folder of the test");
        let uses = Uses::from_code(&code());
        let declared: Vec<&str> = project.about.permissions.keys().map(String::as_str).collect();
        assert_eq!(declared, ["clipboard"]);
        assert!(uses.first(Permission::Clipboard).is_some() && uses.first(Permission::Speak).is_none());
    }

    #[test]
    fn every_picture_it_uses_is_with_it() {
        let code = code();
        let used: Vec<&str> = code.split("image!(\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
        assert!(!used.is_empty());
        for name in used {
            assert!(FILES.iter().any(|(file, _)| *file == format!("images/{name}")), "{name}");
        }
    }
}
