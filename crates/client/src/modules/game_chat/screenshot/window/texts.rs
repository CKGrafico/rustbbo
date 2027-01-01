use crate::modules::game_chat::translate::engine::Language;

#[derive(Debug, PartialEq, Eq)]
pub struct Texts {
    title: &'static str,
    who: &'static str,
    everyone: &'static str,
    room: &'static str,
    avatars: &'static str,
    me: &'static str,
    how: &'static str,
    my_avatar: &'static str,
    shadows: &'static str,
    background: &'static str,
    view: &'static str,
    cropped: &'static str,
    again: &'static str,
    save: &'static str,
    saved: &'static str,
    folder: &'static str,
    size: &'static str,
    pub taking: &'static str,
}

const ENGLISH: Texts = Texts {
    title: "Screenshot",
    who: "What appears",
    everyone: "Room and avatars",
    room: "Only the room",
    avatars: "Only the avatars",
    me: "Only me",
    how: "Picture",
    my_avatar: "My avatar",
    shadows: "Shadows of the avatars",
    background: "Background colour",
    view: "Only what is on screen",
    cropped: "Without empty edges",
    again: "Take again",
    save: "Save",
    saved: "Saved to Downloads",
    folder: "Open folder",
    size: "%width% x %height% pixels",
    taking: "Taking the screenshot…",
};

const SPANISH: Texts = Texts {
    title: "Captura",
    who: "Qué sale",
    everyone: "Sala y avatares",
    room: "Solo la sala",
    avatars: "Solo los avatares",
    me: "Solo yo",
    how: "Imagen",
    my_avatar: "Mi avatar",
    shadows: "Sombras de los avatares",
    background: "Color de fondo",
    view: "Solo lo que se ve ahora",
    cropped: "Sin bordes vacíos",
    again: "Repetir",
    save: "Guardar",
    saved: "Guardada en Descargas",
    folder: "Abrir carpeta",
    size: "%width% x %height% píxeles",
    taking: "Haciendo la captura…",
};

const GERMAN: Texts = Texts {
    title: "Screenshot",
    who: "Was zu sehen ist",
    everyone: "Raum und Avatare",
    room: "Nur der Raum",
    avatars: "Nur die Avatare",
    me: "Nur ich",
    how: "Bild",
    my_avatar: "Mein Avatar",
    shadows: "Schatten der Avatare",
    background: "Hintergrundfarbe",
    view: "Nur der sichtbare Teil",
    cropped: "Ohne leere Ränder",
    again: "Wiederholen",
    save: "Speichern",
    saved: "In Downloads gespeichert",
    folder: "Ordner öffnen",
    size: "%width% x %height% Pixel",
    taking: "Screenshot wird gemacht…",
};

const FRENCH: Texts = Texts {
    title: "Capture",
    who: "Ce qui apparaît",
    everyone: "Appart et avatars",
    room: "Seulement l'appart",
    avatars: "Seulement les avatars",
    me: "Seulement moi",
    how: "Image",
    my_avatar: "Mon avatar",
    shadows: "Ombres des avatars",
    background: "Couleur de fond",
    view: "Seulement ce qui se voit",
    cropped: "Sans bords vides",
    again: "Refaire",
    save: "Enregistrer",
    saved: "Enregistrée dans Téléchargements",
    folder: "Ouvrir le dossier",
    size: "%width% x %height% pixels",
    taking: "Capture en cours…",
};

const ITALIAN: Texts = Texts {
    title: "Screenshot",
    who: "Cosa si vede",
    everyone: "Stanza e avatar",
    room: "Solo la stanza",
    avatars: "Solo gli avatar",
    me: "Solo io",
    how: "Immagine",
    my_avatar: "Il mio avatar",
    shadows: "Ombre degli avatar",
    background: "Colore di sfondo",
    view: "Solo ciò che si vede ora",
    cropped: "Senza bordi vuoti",
    again: "Ripeti",
    save: "Salva",
    saved: "Salvato in Download",
    folder: "Apri cartella",
    size: "%width% x %height% pixel",
    taking: "Sto facendo lo screenshot…",
};

const PORTUGUESE: Texts = Texts {
    title: "Captura",
    who: "O que aparece",
    everyone: "Quarto e avatares",
    room: "Só o quarto",
    avatars: "Só os avatares",
    me: "Só eu",
    how: "Imagem",
    my_avatar: "Meu avatar",
    shadows: "Sombras dos avatares",
    background: "Cor de fundo",
    view: "Só o que se vê agora",
    cropped: "Sem bordas vazias",
    again: "Repetir",
    save: "Salvar",
    saved: "Salva em Downloads",
    folder: "Abrir pasta",
    size: "%width% x %height% pixels",
    taking: "Fazendo a captura…",
};

const DUTCH: Texts = Texts {
    title: "Screenshot",
    who: "Wat erop staat",
    everyone: "Kamer en avatars",
    room: "Alleen de kamer",
    avatars: "Alleen de avatars",
    me: "Alleen ik",
    how: "Afbeelding",
    my_avatar: "Mijn avatar",
    shadows: "Schaduw van avatars",
    background: "Achtergrondkleur",
    view: "Alleen wat je nu ziet",
    cropped: "Zonder lege randen",
    again: "Opnieuw",
    save: "Opslaan",
    saved: "Opgeslagen in Downloads",
    folder: "Map openen",
    size: "%width% x %height% pixels",
    taking: "Screenshot maken…",
};

const FINNISH: Texts = Texts {
    title: "Kuvakaappaus",
    who: "Mitä kuvassa on",
    everyone: "Huone ja hahmot",
    room: "Vain huone",
    avatars: "Vain hahmot",
    me: "Vain minä",
    how: "Kuva",
    my_avatar: "Oma hahmo",
    shadows: "Hahmojen varjot",
    background: "Taustaväri",
    view: "Vain nyt näkyvä osa",
    cropped: "Ilman tyhjiä reunoja",
    again: "Ota uudelleen",
    save: "Tallenna",
    saved: "Tallennettu Lataukset-kansioon",
    folder: "Avaa kansio",
    size: "%width% x %height% pikseliä",
    taking: "Otetaan kuvaa…",
};

const TURKISH: Texts = Texts {
    title: "Ekran görüntüsü",
    who: "Görüntüde ne var",
    everyone: "Oda ve avatarlar",
    room: "Yalnızca oda",
    avatars: "Yalnızca avatarlar",
    me: "Yalnızca ben",
    how: "Resim",
    my_avatar: "Avatarım",
    shadows: "Avatar gölgeleri",
    background: "Arka plan rengi",
    view: "Yalnızca ekrandaki kısım",
    cropped: "Boş kenarlar olmadan",
    again: "Yeniden çek",
    save: "Kaydet",
    saved: "İndirilenler klasörüne kaydedildi",
    folder: "Klasörü aç",
    size: "%width% x %height% piksel",
    taking: "Görüntü alınıyor…",
};

pub fn for_hotel(hotel: Option<&str>) -> &'static Texts {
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
    pub fn captions(&self) -> [(&'static str, String); 16] {
        [
            ("screenshot_window", self.title.into()),
            ("who", self.who.into()),
            ("layer_all_label", self.everyone.into()),
            ("layer_room_label", self.room.into()),
            ("layer_avatars_label", self.avatars.into()),
            ("layer_me_label", self.me.into()),
            ("how", self.how.into()),
            ("has_me_label", self.my_avatar.into()),
            ("has_shadows_label", self.shadows.into()),
            ("has_background_label", self.background.into()),
            ("is_view_label", self.view.into()),
            ("is_cropped_label", self.cropped.into()),
            ("again", self.again.into()),
            ("save", self.save.into()),
            ("saved", self.saved.into()),
            ("folder", self.folder.into()),
        ]
    }

    pub fn measures(&self, width: u32, height: u32) -> String {
        self.size.replace("%width%", &width.to_string()).replace("%height%", &height.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_speaks_the_language_of_the_hotel() {
        assert_eq!((for_hotel(Some("es")), for_hotel(Some("com.br")), for_hotel(None)), (&SPANISH, &PORTUGUESE, &ENGLISH));
        for texts in [&ENGLISH, &SPANISH, &GERMAN, &FRENCH, &ITALIAN, &PORTUGUESE, &DUTCH, &FINNISH, &TURKISH] {
            assert!(texts.measures(640, 480).starts_with("640 x 480 "), "{}", texts.size);
        }
    }
}
