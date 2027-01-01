use std::io;

use crate::host::{Ctx, Event};
use crate::modules::game_chat::translate::engine::Language;
use crate::session::notification::{Notification, NotificationStyle};

pub const DOWNLOADS_LINK: &str = "downloads/open";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    Photo,
    Screenshot,
}

struct Texts {
    photo_saved: &'static str,
    photo_lost: &'static str,
    screenshot_saved: &'static str,
    screenshot_lost: &'static str,
    open_folder: &'static str,
}

const ENGLISH: Texts = Texts {
    photo_saved: "Photo saved to your downloads folder.",
    photo_lost: "The photo could not be saved to your downloads folder.",
    screenshot_saved: "Screenshot saved to your downloads folder.",
    screenshot_lost: "The screenshot could not be saved to your downloads folder.",
    open_folder: "Click to open the folder.",
};

const SPANISH: Texts = Texts {
    photo_saved: "Foto guardada en tu carpeta de descargas.",
    photo_lost: "No se pudo guardar la foto en tu carpeta de descargas.",
    screenshot_saved: "Captura guardada en tu carpeta de descargas.",
    screenshot_lost: "No se pudo guardar la captura en tu carpeta de descargas.",
    open_folder: "Haz clic para abrir la carpeta.",
};

const GERMAN: Texts = Texts {
    photo_saved: "Foto im Ordner Downloads gespeichert.",
    photo_lost: "Das Foto konnte nicht im Ordner Downloads gespeichert werden.",
    screenshot_saved: "Screenshot im Ordner Downloads gespeichert.",
    screenshot_lost: "Der Screenshot konnte nicht im Ordner Downloads gespeichert werden.",
    open_folder: "Klicke, um den Ordner zu öffnen.",
};

const FRENCH: Texts = Texts {
    photo_saved: "Photo enregistrée dans ton dossier Téléchargements.",
    photo_lost: "La photo n'a pas pu être enregistrée dans ton dossier Téléchargements.",
    screenshot_saved: "Capture enregistrée dans ton dossier Téléchargements.",
    screenshot_lost: "La capture n'a pas pu être enregistrée dans ton dossier Téléchargements.",
    open_folder: "Clique pour ouvrir le dossier.",
};

const ITALIAN: Texts = Texts {
    photo_saved: "Foto salvata nella cartella dei download.",
    photo_lost: "Non è stato possibile salvare la foto nella cartella dei download.",
    screenshot_saved: "Screenshot salvato nella cartella dei download.",
    screenshot_lost: "Non è stato possibile salvare lo screenshot nella cartella dei download.",
    open_folder: "Clicca per aprire la cartella.",
};

const PORTUGUESE: Texts = Texts {
    photo_saved: "Foto salva na sua pasta de downloads.",
    photo_lost: "Não foi possível salvar a foto na sua pasta de downloads.",
    screenshot_saved: "Captura salva na sua pasta de downloads.",
    screenshot_lost: "Não foi possível salvar a captura na sua pasta de downloads.",
    open_folder: "Clique para abrir a pasta.",
};

const DUTCH: Texts = Texts {
    photo_saved: "Foto opgeslagen in je map Downloads.",
    photo_lost: "De foto kon niet worden opgeslagen in je map Downloads.",
    screenshot_saved: "Screenshot opgeslagen in je map Downloads.",
    screenshot_lost: "De screenshot kon niet worden opgeslagen in je map Downloads.",
    open_folder: "Klik om de map te openen.",
};

const FINNISH: Texts = Texts {
    photo_saved: "Kuva tallennettiin Lataukset-kansioon.",
    photo_lost: "Kuvaa ei voitu tallentaa Lataukset-kansioon.",
    screenshot_saved: "Kuvakaappaus tallennettiin Lataukset-kansioon.",
    screenshot_lost: "Kuvakaappausta ei voitu tallentaa Lataukset-kansioon.",
    open_folder: "Avaa kansio napsauttamalla.",
};

const TURKISH: Texts = Texts {
    photo_saved: "Fotoğraf indirilenler klasörüne kaydedildi.",
    photo_lost: "Fotoğraf indirilenler klasörüne kaydedilemedi.",
    screenshot_saved: "Ekran görüntüsü indirilenler klasörüne kaydedildi.",
    screenshot_lost: "Ekran görüntüsü indirilenler klasörüne kaydedilemedi.",
    open_folder: "Klasörü açmak için tıkla.",
};

fn for_hotel(hotel: Option<&str>) -> &'static Texts {
    match Language::for_hotel(hotel) {
        Language::Spanish => &SPANISH,
        Language::German => &GERMAN,
        Language::French => &FRENCH,
        Language::Italian => &ITALIAN,
        Language::Portuguese => &PORTUGUESE,
        Language::Dutch => &DUTCH,
        Language::Finnish => &FINNISH,
        Language::Turkish => &TURKISH,
        _ => &ENGLISH,
    }
}

impl Texts {
    fn notice(&self, picture: Picture, is_saved: bool) -> &'static str {
        match (picture, is_saved) {
            (Picture::Photo, true) => self.photo_saved,
            (Picture::Photo, false) => self.photo_lost,
            (Picture::Screenshot, true) => self.screenshot_saved,
            (Picture::Screenshot, false) => self.screenshot_lost,
        }
    }
}

pub fn not_saved(picture: Picture, hotel: Option<&str>) -> &'static str {
    for_hotel(hotel).notice(picture, false)
}

pub fn can_open_downloads() -> bool {
    platform::files::downloads().is_some()
}

pub fn open_downloads() {
    if let Some(folder) = platform::files::downloads() {
        platform::browser::show_folder(&folder);
    }
}

pub fn tell_saved(ctx: &mut Ctx, picture: Picture, saved: &io::Result<String>) {
    match saved {
        Ok(path) => log::info!("{picture:?} saved to {path}"),
        Err(e) => log::warn!("{picture:?} not saved: {e}"),
    }
    let texts = for_hotel(ctx.state.language_hotel());
    let text = texts.notice(picture, saved.is_ok());
    let told = if saved.is_ok() && can_open_downloads() {
        Notification::new(format!("{text} {}", texts.open_folder), NotificationStyle::Info).link(DOWNLOADS_LINK)
    } else {
        Notification::new(text, NotificationStyle::Info)
    };
    ctx.emit(Event::Notify(told));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photos_and_screenshots_say_whether_they_were_saved_in_the_language_of_the_hotel() {
        let notice = |picture, is_saved, hotel| for_hotel(hotel).notice(picture, is_saved);
        assert!(notice(Picture::Photo, true, Some("es")).starts_with("Foto guardada"));
        assert!(notice(Picture::Photo, true, Some("de")).starts_with("Foto im Ordner"));
        assert!(not_saved(Picture::Screenshot, Some("es")).starts_with("No se pudo"));
        assert_ne!(notice(Picture::Photo, true, None), notice(Picture::Photo, false, None));
    }
}
