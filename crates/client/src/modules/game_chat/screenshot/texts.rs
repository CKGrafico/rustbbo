use crate::modules::game_chat::translate::engine::Language;
use crate::scene::screenshot::Refusal;

#[derive(Debug, PartialEq, Eq)]
pub struct Texts {
    too_large: &'static str,
    not_drawn: &'static str,
}

const ENGLISH: Texts = Texts {
    too_large: "The room is too large to take a screenshot of it on this computer.",
    not_drawn: "The screenshot could not be taken. Please try again.",
};

const SPANISH: Texts = Texts {
    too_large: "La sala es demasiado grande para hacerle una captura en este equipo.",
    not_drawn: "No se pudo hacer la captura. Inténtalo de nuevo.",
};

const GERMAN: Texts = Texts {
    too_large: "Der Raum ist zu groß für einen Screenshot auf diesem Computer.",
    not_drawn: "Der Screenshot hat nicht geklappt. Versuche es noch einmal.",
};

const FRENCH: Texts = Texts {
    too_large: "L'appart est trop grand pour une capture sur cet ordinateur.",
    not_drawn: "La capture n'a pas pu être faite. Réessaie.",
};

const ITALIAN: Texts = Texts {
    too_large: "La stanza è troppo grande per uno screenshot su questo computer.",
    not_drawn: "Non è stato possibile fare lo screenshot. Riprova.",
};

const PORTUGUESE: Texts = Texts {
    too_large: "O quarto é grande demais para uma captura neste computador.",
    not_drawn: "Não foi possível fazer a captura. Tente de novo.",
};

const DUTCH: Texts = Texts {
    too_large: "De kamer is te groot voor een screenshot op deze computer.",
    not_drawn: "De screenshot is niet gelukt. Probeer het opnieuw.",
};

const FINNISH: Texts = Texts {
    too_large: "Huone on liian suuri kuvakaappaukseen tällä tietokoneella.",
    not_drawn: "Kuvakaappaus ei onnistunut. Yritä uudelleen.",
};

const TURKISH: Texts = Texts {
    too_large: "Oda bu bilgisayarda ekran görüntüsü almak için çok büyük.",
    not_drawn: "Ekran görüntüsü alınamadı. Tekrar dene.",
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
    pub fn refusal(&self, refusal: Refusal) -> &'static str {
        match refusal {
            Refusal::TooLarge => self.too_large,
            Refusal::Lost => self.not_drawn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_is_told_in_the_language_of_the_hotel() {
        assert_eq!(for_hotel(Some("es")).refusal(Refusal::TooLarge), SPANISH.too_large);
        assert_eq!(for_hotel(None).refusal(Refusal::Lost), ENGLISH.not_drawn);
        assert_ne!(ENGLISH.refusal(Refusal::TooLarge), ENGLISH.refusal(Refusal::Lost));
    }
}
