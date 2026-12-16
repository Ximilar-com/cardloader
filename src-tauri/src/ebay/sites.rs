//! The eBay sites: where each is, its currency and language, and the words a listing there is written in.
//!
//! Every site has EBAY_US's categories (183454, 261328, 259104) and condition descriptor ids; what differs is the
//! language. Item specifics are named in it ("Spiel", not "Game"), and so are the values of eBay's own lists that a
//! listing uses (a comic's era and grade, a sport). The words below are what the Taxonomy API's
//! `get_item_aspects_for_category` answered on each site's default category tree in December 2026; every name was
//! there on every site that uses it. A game or sport a site doesn't list is sent as the US name (free text).
//! `real_ebay_item_specifics` asks eBay again.

use super::lists;

/// One eBay site (marketplace).
#[derive(Debug, PartialEq)]
pub struct Site {
    pub id: &'static str,
    /// Its domain: ebay.de.
    pub site: &'static str,
    pub currency: &'static str,
    /// `Content-Language` of listings and `Accept-Language` of searches, as eBay's "Marketplace ID values" give it.
    pub language: &'static str,
    /// An inventory item's `locale`.
    pub locale: &'static str,
    pub words: &'static Words,
}

/// The sites cards are listed on and searched on (eBay's "Buy API marketplace support"). Mirrored by
/// `src/lib/ebaySites.ts`.
pub const SITES: &[Site] = &[
    site("EBAY_US", "ebay.com", "USD", "en-US", &EN_US),
    site("EBAY_GB", "ebay.co.uk", "GBP", "en-GB", &EN_GB),
    site("EBAY_DE", "ebay.de", "EUR", "de-DE", &DE),
    site("EBAY_FR", "ebay.fr", "EUR", "fr-FR", &FR),
    site("EBAY_IT", "ebay.it", "EUR", "it-IT", &IT),
    site("EBAY_ES", "ebay.es", "EUR", "es-ES", &ES),
    site("EBAY_NL", "ebay.nl", "EUR", "nl-NL", &NL),
    site("EBAY_BE", "ebay.be", "EUR", "nl-BE", &NL_BE),
    site("EBAY_AT", "ebay.at", "EUR", "de-AT", &DE),
    site("EBAY_IE", "ebay.ie", "EUR", "en-IE", &EN_GB),
    site("EBAY_CH", "ebay.ch", "CHF", "de-CH", &DE),
    site("EBAY_PL", "ebay.pl", "PLN", "pl-PL", &PL),
    site("EBAY_CA", "ebay.ca", "CAD", "en-CA", &EN_US),
    site("EBAY_AU", "ebay.com.au", "AUD", "en-AU", &EN_AU),
    // Its item specifics are named in English, as on ebay.com.
    site("EBAY_HK", "ebay.com.hk", "HKD", "zh-HK", &EN_US),
    // eBay lists Singapore's language as en-US.
    site("EBAY_SG", "ebay.com.sg", "SGD", "en-US", &EN_US),
];

/// ebay.com: also the US English of the marketplace files (TCGplayer, Whatnot, Shopify).
pub const US: &Site = &SITES[0];

const fn site(
    id: &'static str,
    domain: &'static str,
    currency: &'static str,
    language: &'static str,
    words: &'static Words,
) -> Site {
    Site {
        id,
        site: domain,
        currency,
        language,
        locale: locale(language),
        words,
    }
}

/// `de-DE` as a locale: `de_DE`.
const fn locale(language: &'static str) -> &'static str {
    match language.as_bytes() {
        b"en-US" => "en_US",
        b"en-GB" => "en_GB",
        b"de-DE" => "de_DE",
        b"fr-FR" => "fr_FR",
        b"it-IT" => "it_IT",
        b"es-ES" => "es_ES",
        b"nl-NL" => "nl_NL",
        b"nl-BE" => "nl_BE",
        b"de-AT" => "de_AT",
        b"en-IE" => "en_IE",
        b"de-CH" => "de_CH",
        b"pl-PL" => "pl_PL",
        b"en-CA" => "en_CA",
        b"en-AU" => "en_AU",
        b"zh-HK" => "zh_HK",
        _ => panic!("a site's language without its locale"),
    }
}

/// The site `id` names (in any case), else ebay.com.
pub fn site_of(id: &str) -> &'static Site {
    SITES
        .iter()
        .find(|s| s.id.eq_ignore_ascii_case(id.trim()))
        .unwrap_or(&SITES[0])
}

impl Site {
    pub fn is_us(&self) -> bool {
        self.id == "EBAY_US"
    }
}

/// Item specific names and values in a site's language.
#[derive(Debug, PartialEq)]
pub struct Words {
    pub game: &'static str,
    pub card_name: &'static str,
    pub set: &'static str,
    pub card_number: &'static str,
    /// "Year Manufactured": a whole number on every site, unlike the others (`listing::year_made`).
    pub year: &'static str,
    /// A sports card's season ("2022-23"), which the year can't say.
    pub season: &'static str,
    pub sport: &'static str,
    pub player: &'static str,
    pub series: &'static str,
    pub issue: &'static str,
    pub publisher: &'static str,
    pub publication_year: &'static str,
    pub era: &'static str,
    pub grader: &'static str,
    pub grade: &'static str,
    pub certificate: &'static str,
    /// Who made a card. ebay.nl says "Merk", ebay.be "Fabrikant" (`NL_BE`).
    pub manufacturer: &'static str,
    pub autographed: &'static str,
    pub vintage: &'static str,
    /// The language a card is printed in, and where it was made: the site's word for a code is in `lists`.
    pub language: &'static str,
    pub country: &'static str,
    /// What "Autographed" and "Vintage" take.
    pub yes: &'static str,
    pub no: &'static str,
    /// The column of `lists` in this language.
    pub list: usize,
    /// eBay's eras of comics as the site writes them; each names the year it starts.
    pub eras: &'static [&'static str],
    /// eBay's comic grades as the site writes them, each starting with its number ("9,8 bijna mint/mint").
    pub grades: &'static [&'static str],
    /// Ximilar's games the site names otherwise than ebay.com.
    pub games: &'static [(&'static str, &'static str)],
    /// Ximilar's sports as the site names them, where that isn't Ximilar's name.
    pub sports: &'static [(&'static str, &'static str)],
    pub text: Text,
}

/// The listing description's words.
#[derive(Debug, PartialEq)]
pub struct Text {
    pub set: &'static str,
    pub number: &'static str,
    pub year: &'static str,
    pub publisher: &'static str,
    pub issue: &'static str,
    pub cover_date: &'static str,
    pub graded: &'static str,
    pub certificate: &'static str,
    /// "The pictures show the card you will receive."
    pub card: &'static str,
    pub comic: &'static str,
}

/// How ebay.com names Ximilar's games (its "Game" list).
const US_GAMES: &[(&str, &str)] = &[
    ("Pokemon", "Pokémon TCG"),
    ("Magic The Gathering", "Magic: The Gathering"),
    ("YuGiOh!", "Yu-Gi-Oh! TCG"),
    ("One Piece", "One Piece CCG"),
    ("Lorcana", "Disney Lorcana TCG"),
    ("Lotr", "The Lord of the Rings TCG"),
    ("Digimon", "Digimon CCG"),
    ("Dragon Ball Super", "Dragon Ball Super Card Game"),
    ("Duel Masters", "Duel Masters TCG"),
    ("Final Fantasy", "Final Fantasy TCG"),
    ("Flesh and Blood", "Flesh and Blood TCG"),
    ("Force of Will", "Force of Will TCG"),
    ("MetaZoo", "MetaZoo CCG"),
    ("Vanguard", "Cardfight!! Vanguard TCG"),
];

fn find(list: &[(&str, &'static str)], key: &str) -> Option<&'static str> {
    list.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| *v)
}

impl Words {
    /// The "Game" item specific of Ximilar's game.
    pub fn game_value(&self, game: &str) -> String {
        find(self.games, game)
            .or_else(|| find(US_GAMES, game))
            .unwrap_or(game)
            .to_string()
    }

    /// The "Sport" item specific of Ximilar's sport.
    pub fn sport_value(&self, sport: &str) -> String {
        find(self.sports, sport).unwrap_or(sport).to_string()
    }

    /// The site's word for a language cards are printed in, by its code ("ja"); none for a code eBay's list
    /// doesn't have.
    pub fn language_of(&self, code: &str) -> Option<&'static str> {
        lists::value(lists::LANGUAGES, code, self.list)
    }

    /// The site's name of a country cards are made in, by its code ("JP").
    pub fn country_of(&self, code: &str) -> Option<&'static str> {
        lists::value(lists::COUNTRIES, code, self.list)
    }

    /// What the site's yes-or-no item specifics take.
    pub fn yes_no(&self, yes: bool) -> &'static str {
        match yes {
            true => self.yes,
            false => self.no,
        }
    }

    /// The era of a comic from `year`; none before the first.
    pub fn era_of(&self, year: u32) -> Option<&'static str> {
        self.eras
            .iter()
            .filter_map(|e| Some((first_year(e)?, *e)))
            .filter(|(start, _)| *start <= year)
            .max_by_key(|(start, _)| *start)
            .map(|(_, e)| e)
    }

    /// The listed comic grade nearest `grade`: "9.8 Near Mint/Mint".
    pub fn grade_of(&self, grade: f64) -> Option<&'static str> {
        self.grades
            .iter()
            .filter_map(|g| Some(((leading_number(g)? - grade).abs(), *g)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, g)| g)
    }
}

/// The first four-digit number: an era's start.
fn first_year(text: &str) -> Option<u32> {
    text.split(|c: char| !c.is_ascii_digit())
        .find(|d| d.len() == 4)?
        .parse()
        .ok()
}

/// "9,8 bijna mint" → 9.8.
fn leading_number(text: &str) -> Option<f64> {
    let number: String = text
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    number.replace(',', ".").parse().ok()
}

const EN_US: Words = Words {
    game: "Game",
    card_name: "Card Name",
    set: "Set",
    card_number: "Card Number",
    year: "Year Manufactured",
    season: "Season",
    sport: "Sport",
    player: "Player/Athlete",
    series: "Series Title",
    issue: "Issue Number",
    publisher: "Publisher",
    publication_year: "Publication Year",
    era: "Era",
    grader: "Professional Grader",
    grade: "Grade",
    certificate: "Certification Number",
    manufacturer: "Manufacturer",
    autographed: "Autographed",
    vintage: "Vintage",
    language: "Language",
    country: "Country of Origin",
    yes: "Yes",
    no: "No",
    list: lists::EN,
    eras: &[
        "Bronze Age (1970-83)",
        "Copper Age (1984-1991)",
        "Golden Age (1938-55)",
        "Modern Age (1992-Now)",
        "Platinum Age (1897-1937)",
        "Silver Age (1956-69)",
    ],
    grades: &[
        "0.5 Poor",
        "1.0 Fair",
        "1.5 Fair/Good",
        "1.8 Good-",
        "2.0 Good",
        "2.5 Good+",
        "3.0 Good/Very Good",
        "3.5 Very Good-",
        "4.0 Very Good",
        "4.5 Very Good+",
        "5.0 Very Good/Fine",
        "5.5 Fine-",
        "6.0 Fine",
        "6.5 Fine+",
        "7.0 Fine/Very Fine",
        "7.5 Very Fine-",
        "8.0 Very Fine",
        "8.5 Very Fine+",
        "9.0 Very Fine/Near Mint",
        "9.2 Near Mint-",
        "9.4 Near Mint",
        "9.6 Near Mint+",
        "9.8 Near Mint/Mint",
        "9.9 Mint",
        "10 Gem Mint",
    ],
    games: &[],
    sports: &[
        ("Hockey", "Ice Hockey"),
        ("MMA", "Mixed Martial Arts (MMA)"),
    ],
    text: Text {
        set: "Set",
        number: "Number",
        year: "Year",
        publisher: "Publisher",
        issue: "Issue",
        cover_date: "Cover date",
        graded: "Graded",
        certificate: "certificate",
        card: "The pictures show the card you will receive.",
        comic: "The pictures show the comic you will receive.",
    },
};

const EN_GB: Words = Words {
    game: "Game",
    card_name: "Card Name",
    set: "Set",
    card_number: "Card Number",
    year: "Year Manufactured",
    season: "Season",
    sport: "Sport",
    player: "Player/Athlete",
    series: "Series Title",
    issue: "Issue Number",
    publisher: "Publisher",
    publication_year: "Publication Year",
    era: "Era",
    grader: "Professional Grader",
    grade: "Grade",
    certificate: "Certification Number",
    manufacturer: "Manufacturer",
    autographed: "Autographed",
    vintage: "Vintage",
    language: "Language",
    country: "Country of Origin",
    yes: "Yes",
    no: "No",
    list: lists::EN,
    eras: &[
        "Bronze Age (1970-83)",
        "Copper Age (1984-1991)",
        "Golden Age (1938-55)",
        "Modern Age (1992-Now)",
        "Platinum Age (1897-1937)",
        "Silver Age (1956-69)",
    ],
    grades: &[
        "0.5 Poor",
        "1.0 Fair",
        "1.5 Fair/Good",
        "1.8 Good-",
        "2.0 Good",
        "2.5 Good+",
        "3.0 Good/Very Good",
        "3.5 Very Good-",
        "4.0 Very Good",
        "4.5 Very Good+",
        "5.0 Very Good/Fine",
        "5.5 Fine-",
        "6.0 Fine",
        "6.5 Fine+",
        "7.0 Fine/Very Fine",
        "7.5 Very Fine-",
        "8.0 Very Fine",
        "8.5 Very Fine+",
        "9.0 Very Fine/Near Mint",
        "9.2 Near Mint-",
        "9.4 Near Mint",
        "9.6 Near Mint+",
        "9.8 Near Mint/Mint",
        "9.9 Mint",
        "10 Gem Mint",
    ],
    games: &[],
    sports: &[
        ("Football", "American Football"),
        ("Hockey", "Ice Hockey"),
        ("MMA", "Mixed Martial Arts"),
        ("Soccer", "Football"),
    ],
    text: Text {
        set: "Set",
        number: "Number",
        year: "Year",
        publisher: "Publisher",
        issue: "Issue",
        cover_date: "Cover date",
        graded: "Graded",
        certificate: "certificate",
        card: "The pictures show the card you will receive.",
        comic: "The pictures show the comic you will receive.",
    },
};

const EN_AU: Words = Words {
    game: "Game",
    card_name: "Card Name",
    set: "Set",
    card_number: "Card Number",
    year: "Year Manufactured",
    season: "Season",
    sport: "Sport",
    player: "Player/Athlete",
    series: "Series Title",
    issue: "Issue Number",
    publisher: "Publisher",
    publication_year: "Publication Year",
    era: "Era",
    grader: "Professional Grader",
    grade: "Grade",
    certificate: "Certification Number",
    manufacturer: "Manufacturer",
    autographed: "Autographed",
    vintage: "Vintage",
    language: "Language",
    country: "Country of Origin",
    yes: "Yes",
    no: "No",
    list: lists::EN,
    eras: &[
        "Bronze Age (1970-83)",
        "Copper Age (1984-1991)",
        "Golden Age (1938-55)",
        "Modern Age (1992-Now)",
        "Platinum Age (1897-1937)",
        "Silver Age (1956-69)",
    ],
    grades: &[
        "0.5 Poor",
        "1.0 Fair",
        "1.5 Fair/Good",
        "1.8 Good-",
        "2.0 Good",
        "2.5 Good+",
        "3.0 Good/Very Good",
        "3.5 Very Good-",
        "4.0 Very Good",
        "4.5 Very Good+",
        "5.0 Very Good/Fine",
        "5.5 Fine-",
        "6.0 Fine",
        "6.5 Fine+",
        "7.0 Fine/Very Fine",
        "7.5 Very Fine-",
        "8.0 Very Fine",
        "8.5 Very Fine+",
        "9.0 Very Fine/Near Mint",
        "9.2 Near Mint-",
        "9.4 Near Mint",
        "9.6 Near Mint+",
        "9.8 Near Mint/Mint",
        "9.9 Mint",
        "10 Gem Mint",
    ],
    games: &[],
    sports: &[
        ("Football", "American Football"),
        ("Hockey", "Ice Hockey"),
        ("MMA", "Mixed Martial Arts"),
    ],
    text: Text {
        set: "Set",
        number: "Number",
        year: "Year",
        publisher: "Publisher",
        issue: "Issue",
        cover_date: "Cover date",
        graded: "Graded",
        certificate: "certificate",
        card: "The pictures show the card you will receive.",
        comic: "The pictures show the comic you will receive.",
    },
};

const DE: Words = Words {
    game: "Spiel",
    card_name: "Kartenname",
    set: "Edition",
    card_number: "Kartennummer",
    year: "Herstellungsjahr",
    season: "Saison",
    sport: "Sportart",
    player: "Spieler/Sportler",
    series: "Serie",
    issue: "Auflagennummer",
    publisher: "Verlag",
    publication_year: "Erscheinungsjahr",
    era: "Epoche",
    grader: "Bewertungsexperte",
    grade: "Bewertung",
    certificate: "Zertifikationsnummer",
    manufacturer: "Hersteller",
    autographed: "Mit Autogramm",
    vintage: "Vintage",
    language: "Sprache",
    country: "Ursprungsland",
    yes: "Ja",
    no: "Nein",
    list: lists::DE,
    eras: &[
        "Bronze Age (1970-83)",
        "Copper Age (1984-1991)",
        "Golden Age (1938-55)",
        "Modern Age (Ab 1992)",
        "Platinum Age (1897-1937)",
        "Silver Age (1956-69)",
    ],
    grades: &[
        "0.5 PR Poor (Zustand 4-)",
        "1.0 FR Fair (Zustand 4)",
        "1.5 FR/GD Fair/Good (Zustand 4 +)",
        "1.8 GD- Good- (Zustand 3 -)",
        "2.0 GD Good (Zustand 3 / 3 -)",
        "2.5 GD+ Good+ (Zustand 3)",
        "3.0 GD/VG Good/Very Good (Zustand 3+ / 3)",
        "3.5 VG- Very Good- (Zustand 2 - / 3 +)",
        "4.0 VG Very Good (Zustand 2-)",
        "4.5 VG+ Very Good+ (Zustand 2 / 2-)",
        "5.0 VG/FN Very Good/Fine (Zustand 2)",
        "5.5 FN- Fine- (Zustand 2 + / 2)",
        "6.0 FN Fine (Zustand 2 +)",
        "6.5 FN+ Fine+ (Zustand 1- / 2+)",
        "7.0 FN/VF Fine/Very Fine (Zustand 1-)",
        "7.5 VF- Very Fine- (Zustand 1 / 1-)",
        "8.0 VF Very Fine (Zustand 1)",
        "8.5 VF+ Very Fine+ (Zustand 1+ / 1)",
        "9.0 VF/NM Very Fine/Near Mint (Zustand 1+)",
        "9.2 NM- Near Mint- (Zustand 0- / 1+)",
        "9.4 NM Near Mint (Zustand 0-)",
        "9.6 NM+ Near Mint+ (Zustand 0 / 0-)",
        "9.8 NM/M Near Mint/Mint (Zustand 0)",
        "9.9 M Mint (Zustand 0+/0)",
        "10.0 GM Gem Mint (Zustand 0+)",
    ],
    games: &[
        ("Digimon", "Digimon Sammelkartenspiel"),
        ("Duel Masters", "Duel Masters Sammelkartenspiel"),
        ("Force of Will", "Force of Will Sammelkartenspiel"),
        ("One Piece", "One Piece Sammelkartenspiel"),
        ("Weiss Schwarz", "Weiß/Schwarz"),
        ("Vanguard", "Cardfight Vanguard TCG"),
    ],
    sports: &[
        ("Hockey", "Eishockey"),
        ("MMA", "Mixed Martial Arts"),
        ("Soccer", "Fußball"),
    ],
    text: Text {
        set: "Set",
        number: "Nummer",
        year: "Jahr",
        publisher: "Verlag",
        issue: "Ausgabe",
        cover_date: "Erscheinungsdatum",
        graded: "Bewertet",
        certificate: "Zertifikat",
        card: "Die Bilder zeigen die Karte, die Sie erhalten.",
        comic: "Die Bilder zeigen den Comic, den Sie erhalten.",
    },
};

const FR: Words = Words {
    game: "Jeu",
    card_name: "Nom de la carte",
    set: "Set",
    card_number: "Numéro de carte",
    year: "Année de fabrication",
    season: "Saison",
    sport: "Sport",
    player: "Joueur ou athlète",
    series: "Titre de série",
    issue: "Numéro de série",
    publisher: "Éditeur",
    publication_year: "Année de publication",
    era: "Époque",
    grader: "Société de notation",
    grade: "Note",
    certificate: "Numéro de certification",
    manufacturer: "Fabricant",
    autographed: "Signé",
    vintage: "Vintage",
    language: "Langue",
    country: "Pays d'origine",
    yes: "Oui",
    no: "Non",
    list: lists::FR,
    eras: &[
        "Âge d'argent (1956-69)",
        "Âge d'or (1938-55)",
        "Âge de bronze (1970-83)",
        "Âge de cuivre (1984 à 1991)",
        "Âge de platine (1897-1937)",
        "Âge moderne (1992-présent)",
    ],
    grades: &[
        "0.5 Poor (Mauvais état)",
        "1.0 Fair (État raisonnable)",
        "1.5 Fair/Good (État raisonnable/bon état)",
        "1.8 Good- (Bon état-)",
        "2.0 Good (Bon état)",
        "2.5 Good+ (Bon état+)",
        "3.0 Good/Very Good (Bon état/très bon état)",
        "3.5 Very Good- (Très bon état-)",
        "4.0 Very Good (Très bon état)",
        "4.5 Very Good+ (Très bon état+)",
        "5.0 Very Good/Fine (Très bon état/excellent)",
        "5.5 Fine- (Excellent-)",
        "6.0 Fine (Excellent)",
        "6.5 Fine+ (Excellent+)",
        "7.0 Fine/Very Fine (Excellent/parfait état)",
        "7.5 Very Fine- (Parfait état-)",
        "8.0 Very Fine (Parfait état)",
        "8.5 Very Fine+ (Parfait état+)",
        "9.0 Very Fine/Near Mint (Parfait état/quasi-neuf)",
        "9.2 Near Mint- (Quasi-neuf-)",
        "9.4 Near Mint (Quasi neuf)",
        "9.6 Near Mint+ (Quasi neuf+)",
        "9.8 Near Mint/Mint (Quasi-neuf/neuf)",
        "9.9 Mint (Neuf)",
        "10 Gem Mint (Impeccable)",
    ],
    games: &[
        ("Digimon", "Digimon (JCC)"),
        ("Dragon Ball Super", "Jeu de cartes Dragon Ball Super"),
        ("Duel Masters", "Duel Masters (JCC)"),
        ("Final Fantasy", "Final Fantasy (JCC)"),
        ("Flesh and Blood", "Flesh and Blood (JCC)"),
        ("Force of Will", "Force of Will (JCC)"),
        ("Lotr", "Le Seigneur des Anneaux (JCC)"),
        ("Magic The Gathering", "Magic : l'assemblée (MTG)"),
        ("MetaZoo", "MetaZoo (JCC)"),
        ("One Piece", "One Piece (JCC)"),
        ("Pokemon", "Pokémon JCC"),
        ("Vanguard", "Cardfight!! Vanguard (JCC)"),
        ("YuGiOh!", "Yu-Gi-Oh!"),
    ],
    sports: &[
        ("Basketball", "Basket-ball"),
        ("Football", "Football américain"),
        ("Hockey", "Hockey sur glace"),
        ("MMA", "Arts martiaux mixtes"),
        ("Soccer", "Football"),
    ],
    text: Text {
        set: "Set",
        number: "Numéro",
        year: "Année",
        publisher: "Éditeur",
        issue: "Numéro",
        cover_date: "Date de couverture",
        graded: "Gradée",
        certificate: "certificat",
        card: "Les photos montrent la carte que vous recevrez.",
        comic: "Les photos montrent le comic que vous recevrez.",
    },
};

const IT: Words = Words {
    game: "Gioco",
    card_name: "Nome della carta",
    set: "Set",
    card_number: "Numero della carta",
    year: "Anno di fabbricazione",
    season: "Stagione",
    sport: "Sport",
    player: "Giocatore, atleta",
    series: "Titolo della serie",
    issue: "Numero di esemplare",
    publisher: "Editore",
    publication_year: "Anno di pubblicazione",
    era: "Epoca",
    grader: "Valutatore professionista",
    grade: "Classificazione",
    certificate: "Numero di certificazione",
    manufacturer: "Produttore",
    autographed: "Autografato",
    vintage: "Vintage",
    language: "Lingua",
    country: "Paese di origine",
    yes: "Sì",
    no: "No",
    list: lists::IT,
    eras: &[
        "Età del bronzo (1970-1983)",
        "Età dell'argento (1956-1969)",
        "Età dell'oro (1938-1955)",
        "Età del platino (1897-1937)",
        "Età del rame (1984-1991)",
        "Età moderna (1992-oggi)",
    ],
    grades: &[
        "0.5 Poor",
        "1.0 Fair",
        "1.5 Fair/Good",
        "1.8 Good-",
        "2.0 Good",
        "2.5 Good+",
        "3.0 Good/Very Good",
        "3.5 Very Good-",
        "4.0 Very Good",
        "4.5 Very Good+",
        "5.0 Very Good/Fine",
        "5.5 Fine-",
        "6.0 Fine",
        "6.5 Fine+",
        "7.0 Fine/Very Fine",
        "7.5 Very Fine-",
        "8.0 Very Fine",
        "8.5 Very Fine+",
        "9.0 Very Fine/Near Mint",
        "9.2 Near Mint-",
        "9.4 Near Mint",
        "9.6 Near Mint+",
        "9.8 Near Mint/Mint",
        "9.9 Mint",
        "10 Gem Mint",
    ],
    games: &[
        ("Digimon", "GCC Digimon"),
        ("Lotr", "Il signore degli anelli TCG"),
        ("MetaZoo", "GCC MetaZoo"),
        ("One Piece", "GCC One Piece"),
        ("Pokemon", "Pokémon"),
        ("YuGiOh!", "Yu-Gi-Oh!"),
    ],
    sports: &[
        ("Basketball", "Pallacanestro"),
        ("Hockey", "Hockey su ghiaccio"),
        ("MMA", "Arti marziali miste"),
        ("Soccer", "Calcio"),
    ],
    text: Text {
        set: "Set",
        number: "Numero",
        year: "Anno",
        publisher: "Editore",
        issue: "Numero",
        cover_date: "Data di copertina",
        graded: "Gradata",
        certificate: "certificato",
        card: "Le foto mostrano la carta che riceverai.",
        comic: "Le foto mostrano il fumetto che riceverai.",
    },
};

const ES: Words = Words {
    game: "Juego",
    card_name: "Nombre de la carta",
    set: "Colección",
    card_number: "Número de carta",
    year: "Año de fabricación",
    season: "Temporada",
    sport: "Deporte",
    player: "Deportista o atleta",
    series: "Título de la serie",
    issue: "Número de ejemplar",
    publisher: "Editorial",
    publication_year: "Año de publicación",
    era: "Época",
    grader: "Tasador profesional",
    grade: "Clasificación",
    certificate: "Número de certificación",
    manufacturer: "Fabricante",
    autographed: "Firmado",
    vintage: "Vintage",
    language: "Idioma",
    country: "País de origen",
    yes: "Sí",
    no: "No",
    list: lists::ES,
    eras: &[
        "Edad de bronce (1970-83)",
        "Edad de cobre (1984-1991)",
        "Edad de oro (1938-55)",
        "Edad de plata (1956-69)",
        "Edad de platino (1897-1937)",
        "Edad moderna (1992-actualidad)",
    ],
    grades: &[
        "0.5 Poor (Pobre estado)",
        "1.0 Fair (Estado regular)",
        "1.5 Fair/Good (Estado regular/Buen estado)",
        "1.8 Good- (Buen estado)",
        "2.0 Good (Buen estado)",
        "2.5 Good+ (Buen estado)",
        "3.0 Good/Very Good (Buen estado/Muy buen estado)",
        "3.5 Very Good- (Muy buen estado)",
        "4.0 Very Good (Muy buen estado)",
        "4.5 Very Good+ (Muy buen estado)",
        "5.0 Very Good/Fine (Muy buen estado/Excelente estado)",
        "5.5 Fine- (Excelente estado)",
        "6.0 Fine (Excelente estado)",
        "6.5 Fine+ (Excelente estado)",
        "7.0 Fine/Very Fine (Excelente estado/Perfecto estado)",
        "7.5 Very Fine- (Perfecto estado)",
        "8.0 Very Fine (Perfecto estado)",
        "8.5 Very Fine+ (Perfecto estado)",
        "9.0 Very Fine/Near Mint (Perfecto estado/Como nuevo)",
        "9.2 Near Mint- (Como nuevo)",
        "9.4 Near Mint (Como nuevo)",
        "9.6 Near Mint+ (Como nuevo)",
        "9.8 Near Mint/Mint (Como nuevo/Nuevo)",
        "9.9 Mint (Nuevo)",
        "10 Gem Mint (Nuevo impecable)",
    ],
    games: &[
        ("Lotr", "El Señor de los Anillos: el juego de cartas"),
        ("Pokemon", "Pokémon JCC"),
        ("YuGiOh!", "Yu-Gi-Oh! JCC"),
    ],
    sports: &[
        ("Baseball", "Béisbol"),
        ("Basketball", "Baloncesto"),
        ("Football", "Fútbol americano"),
        ("Hockey", "Hockey sobre hielo"),
        ("MMA", "Artes Marciales Mixtas (MMA)"),
        ("Soccer", "Fútbol"),
    ],
    text: Text {
        set: "Colección",
        number: "Número",
        year: "Año",
        publisher: "Editorial",
        issue: "Número",
        cover_date: "Fecha de portada",
        graded: "Calificada",
        certificate: "certificado",
        card: "Las fotos muestran la carta que recibirás.",
        comic: "Las fotos muestran el cómic que recibirás.",
    },
};

const NL: Words = Words {
    game: "Spel",
    card_name: "Kaartnaam",
    set: "Set",
    card_number: "Kaartnummer",
    year: "Productiejaar",
    season: "Seizoen",
    sport: "Sport/Activiteit",
    player: "Speler/sporter",
    series: "Serie",
    issue: "Uitgiftenummer",
    publisher: "Uitgever",
    publication_year: "Jaar van publicatie",
    era: "Periode",
    grader: "Professionele taxateur",
    grade: "Kwaliteit",
    certificate: "Verificatienummer",
    manufacturer: "Merk",
    autographed: "Gesigneerd",
    vintage: "Vintage",
    language: "Taal",
    country: "Land van herkomst",
    yes: "Ja",
    no: "Nee",
    list: lists::NL,
    eras: &[
        "Bronzen periode (1970-1983)",
        "Gouden periode (1938-1955)",
        "Koperen periode (1984-1991)",
        "Moderne periode (1992-nu)",
        "Platinum periode (1897-1937)",
        "Zilveren periode (1956-1969)",
    ],
    grades: &[
        "0,5 slecht",
        "1,0 redelijk",
        "1,5 redelijk/goed",
        "1.8 Goed-",
        "2,0 goed",
        "2,5 goed+",
        "3,0 goed/zeer goed",
        "3,5 zeer goed-",
        "4,0 zeer goed",
        "4,5 zeer goed+",
        "5,0 zeer goed/fraai",
        "5,5 fraai-",
        "6,0 fraai",
        "6,5 fraai+",
        "7,0 fraai/zeer fraai",
        "7,5 zeer fraai-",
        "8,0 zeer fraai",
        "8,5 zeer fraai+",
        "9,0 zeer fraai/bijna mint",
        "9,2 bijna mint-",
        "9,4 bijna mint",
        "9,6 bijna mint+",
        "9,8 bijna mint/mint",
        "9,9 mint",
        "10 gem mint",
    ],
    games: &[],
    sports: &[
        ("Baseball", "Honkbal"),
        ("Basketball", "Basketbal"),
        ("Football", "American football"),
        ("Hockey", "IJshockey"),
        ("MMA", "Mixed martial arts"),
        ("Soccer", "Voetbal"),
    ],
    text: Text {
        set: "Set",
        number: "Nummer",
        year: "Jaar",
        publisher: "Uitgever",
        issue: "Nummer",
        cover_date: "Coverdatum",
        graded: "Gegradeerd",
        certificate: "certificaat",
        card: "De foto's tonen de kaart die u ontvangt.",
        comic: "De foto's tonen het stripboek dat u ontvangt.",
    },
};

/// ebay.be: ebay.nl's words, except for who made a card.
const NL_BE: Words = Words {
    manufacturer: "Fabrikant",
    ..NL
};

const PL: Words = Words {
    game: "Gra",
    card_name: "Nazwa karty",
    set: "Zestaw",
    card_number: "Numer karty",
    year: "Rok produkcji",
    season: "Sezon",
    sport: "Sport",
    player: "Gracz/sportowiec",
    series: "Tytuł serii",
    issue: "Numer wydania",
    publisher: "Wydawca",
    publication_year: "Rok wydania",
    era: "Okres",
    grader: "Profesjonalny rzeczoznawca",
    grade: "Ocena",
    certificate: "Nr certyfikatu autentyczności",
    manufacturer: "Marka",
    autographed: "Sygnowanie",
    vintage: "Vintage",
    language: "Język",
    country: "Kraj pochodzenia",
    yes: "Tak",
    no: "Nie",
    list: lists::PL,
    eras: &[
        "Epoka brązu (1970 – 1983)",
        "Epoka miedzi (1984 – 1991)",
        "Epoka platyny (1897 – 1937)",
        "Epoka srebra (1956 – 1969)",
        "Współczesność (od 1992 r. do czasów obecnych)",
        "Złoty wiek (1938 – 1955)",
    ],
    grades: &[
        "0,5 ― słaby",
        "1,0 ― średni",
        "1,5 — średni/dobry",
        "1,8 — dobry -",
        "2,0 ― dobry",
        "2,5 — dobry +",
        "3,0 ― dobry / bardzo dobry",
        "3,5 — bardzo dobry -",
        "4,0 — bardzo dobry",
        "4,5 — bardzo dobry +",
        "5,0 — bardzo dobry / świetny",
        "5,5 — świetny -",
        "6,0 — świetny",
        "6,5 — świetny +",
        "7,0 — świetny/rewelacyjny",
        "7,5 ― rewelacyjny -",
        "8,0 — rewelacyjny",
        "8,5 ― rewelacyjny +",
        "9,0 ― rewelacyjny / prawie idealny",
        "9,2 — prawie idealny",
        "9,4 — prawie idealny",
        "9,5 — prawie idealny",
        "9,8 — prawie idealny / idealny",
        "9,9 — idealny",
        "10 — idealny",
    ],
    games: &[
        ("Digimon", "Gra w karty Digimon"),
        ("Dragon Ball Super", "Gra w karty Dragon Ball Super"),
        ("Duel Masters", "Karty kolekcjonerskie do gry Duel Masters"),
        (
            "Final Fantasy",
            "Karty kolekcjonerskie do gry Final Fantasy",
        ),
        (
            "Force of Will",
            "Karty kolekcjonerskie do gry Force of Will",
        ),
        ("One Piece", "Gra w karty One Piece"),
        ("Pokemon", "Karty kolekcjonerskie do gry Pokemon"),
        (
            "Vanguard",
            "Karty kolekcjonerskie do gry Cardfight!! Vanguard",
        ),
        ("YuGiOh!", "Karty kolekcjonerskie do gry Yu-Gi-Oh!"),
    ],
    sports: &[
        ("Basketball", "Koszykówka"),
        ("Hockey", "Hokej na lodzie"),
        ("MMA", "Mieszane sztuki walki"),
        ("Soccer", "Piłka nożna"),
    ],
    text: Text {
        set: "Zestaw",
        number: "Numer",
        year: "Rok",
        publisher: "Wydawca",
        issue: "Numer",
        cover_date: "Data na okładce",
        graded: "Oceniona",
        certificate: "certyfikat",
        card: "Zdjęcia przedstawiają kartę, którą otrzymasz.",
        comic: "Zdjęcia przedstawiają komiks, który otrzymasz.",
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_site_is_known_by_its_id() {
        assert_eq!(site_of("ebay_de").site, "ebay.de");
        assert_eq!(site_of("EBAY_DE").locale, "de_DE");
        assert_eq!(site_of("EBAY_BE").words.game, "Spel");
        assert_eq!(site_of("nowhere").id, "EBAY_US");
        for s in SITES {
            assert_eq!(s.locale.replace('_', "-"), s.language, "{}", s.id);
            assert_eq!(s.words.eras.len(), 6, "{}", s.id);
            assert_eq!(s.words.grades.len(), 25, "{}", s.id);
        }
    }

    #[test]
    fn eras_and_grades_are_the_sites_own() {
        let de = &DE;
        assert_eq!(de.era_of(1988), Some("Copper Age (1984-1991)"));
        assert_eq!(de.era_of(2005), Some("Modern Age (Ab 1992)"));
        assert_eq!(de.era_of(1900), Some("Platinum Age (1897-1937)"));
        assert_eq!(de.era_of(1850), None);
        assert_eq!(
            de.grade_of(9.8),
            Some("9.8 NM/M Near Mint/Mint (Zustand 0)")
        );
        assert_eq!(EN_US.grade_of(10.0), Some("10 Gem Mint"));
        assert_eq!(NL.grade_of(9.8), Some("9,8 bijna mint/mint"));
        assert_eq!(FR.era_of(1975), Some("Âge de bronze (1970-83)"));
    }

    #[test]
    fn games_and_sports_go_by_the_sites_names() {
        assert_eq!(EN_US.game_value("Pokemon"), "Pokémon TCG");
        assert_eq!(DE.game_value("Pokemon"), "Pokémon TCG");
        assert_eq!(FR.game_value("Pokemon"), "Pokémon JCC");
        assert_eq!(DE.game_value("One Piece"), "One Piece Sammelkartenspiel");
        assert_eq!(DE.game_value("Lotr"), "The Lord of the Rings TCG");
        assert_eq!(DE.game_value("Some New Game"), "Some New Game");
        assert_eq!(DE.sport_value("Soccer"), "Fußball");
        assert_eq!(EN_GB.sport_value("Soccer"), "Football");
        assert_eq!(EN_GB.sport_value("Football"), "American Football");
        assert_eq!(EN_US.sport_value("Football"), "Football");
        assert_eq!(EN_US.sport_value("Hockey"), "Ice Hockey");
    }
}
