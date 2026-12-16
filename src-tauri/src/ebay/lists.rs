//! eBay's lists of the languages cards are printed in and of the countries they are made in, as its sites write
//! them.
//!
//! A listing keeps an ISO code (`ja`, `JP`; `model::ListingPlan`) and each site is sent its own word for it:
//! "Language" takes any text, "Country of Origin" only a value of the site's list. The values are what the
//! Taxonomy API's `get_item_aspects_for_category` answered in December 2026 for trading cards (183454) and
//! sports cards (261328), whose lists are the same; `real_ebay_item_specifics` asks eBay again. Every language
//! eBay lists is here. Of its 244 places, nine have no row: the ones a code doesn't name on every site (the two
//! Virgin Islands, Sint Maarten and Sint Eustatius, French Guiana, which ebay.nl calls "Frans-Guinea") and the
//! ones without a code (Gaza Strip, West Bank, Madeira, the Canary Islands). ebay.pl lists 240.
//!
//! `src/lib/ebayLists.ts` has the codes with ebay.com's names for the dialog (`the_dialog_lists_the_same`).

/// A code and its value in each language sites are written in, in the order of the columns below.
pub type Row = (&'static str, [&'static str; 7]);

pub const EN: usize = 0;
pub const DE: usize = 1;
pub const FR: usize = 2;
pub const IT: usize = 3;
pub const ES: usize = 4;
pub const NL: usize = 5;
pub const PL: usize = 6;

/// What `list` calls `code` (in any case) in the language of `column`.
pub fn value(list: &[Row], code: &str, column: usize) -> Option<&'static str> {
    let code = code.trim();
    list.iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(code))
        .and_then(|(_, values)| values.get(column).copied())
}

/// By ISO 639 code.
pub const LANGUAGES: &[Row] = &[
    (
        "ar",
        [
            "Arabic", "Arabisch", "Arabe", "Arabo", "Árabe", "Arabisch", "Arabski",
        ],
    ),
    (
        "bg",
        [
            "Bulgarian",
            "Bulgarisch",
            "Bulgare",
            "Bulgaro",
            "Búlgaro",
            "Bulgaars",
            "Bułgarski",
        ],
    ),
    (
        "bn",
        [
            "Bengali",
            "Bengalisch",
            "Bengali",
            "Bengali",
            "Bengalí",
            "Bengaals",
            "Bengalski",
        ],
    ),
    (
        "ca",
        [
            "Catalan",
            "Katalanisch",
            "Catalan",
            "Catalano",
            "Catalán",
            "Catalaans",
            "Kataloński",
        ],
    ),
    (
        "cs",
        [
            "Czech",
            "Tschechisch",
            "Tchèque",
            "Ceco",
            "Checo",
            "Tsjechisch",
            "Czeski",
        ],
    ),
    (
        "cy",
        [
            "Welsh",
            "Walisisch",
            "Gallois",
            "Gallese",
            "Galés",
            "Welsh",
            "Walijski",
        ],
    ),
    (
        "da",
        [
            "Danish", "Dänisch", "Danois", "Danese", "Danés", "Deens", "Duński",
        ],
    ),
    (
        "de",
        [
            "German",
            "Deutsch",
            "Allemand",
            "Tedesco",
            "Alemán",
            "Duits",
            "Niemiecki",
        ],
    ),
    (
        "el",
        [
            "Greek",
            "Griechisch",
            "Grec",
            "Greco",
            "Griego",
            "Grieks",
            "Grecki",
        ],
    ),
    (
        "en",
        [
            "English",
            "Englisch",
            "Anglais",
            "Inglese",
            "Inglés",
            "Engels",
            "Angielski",
        ],
    ),
    (
        "es",
        [
            "Spanish",
            "Spanisch",
            "Espagnole",
            "Spagnolo",
            "Español",
            "Spaans",
            "Hiszpański",
        ],
    ),
    (
        "eu",
        [
            "Basque",
            "Baskisch",
            "Basque",
            "Basco",
            "Euskera",
            "Baskisch",
            "Baskijski",
        ],
    ),
    (
        "fi",
        [
            "Finnish",
            "Finnisch",
            "Finnois",
            "Finlandese",
            "Finés",
            "Fins",
            "Fiński",
        ],
    ),
    (
        "fr",
        [
            "French",
            "Französisch",
            "Français",
            "Francese",
            "Francés",
            "Frans",
            "Francuski",
        ],
    ),
    (
        "ga",
        [
            "Irish",
            "Irisch",
            "Irlandais",
            "Irlandesi",
            "Irlandés",
            "Iers",
            "Irlandzki",
        ],
    ),
    (
        "gd",
        [
            "Scottish Gaelic",
            "Schottisch Gälisch",
            "Gaélique écossais",
            "Gaelico scozzese",
            "Gaélico escocés",
            "Schots-Gaelisch",
            "Gaelicki szkocki",
        ],
    ),
    (
        "gl",
        [
            "Galician",
            "Galicisch",
            "Galicien",
            "Galiziano",
            "Gallego",
            "Galicisch",
            "Galicyjski",
        ],
    ),
    (
        "he",
        [
            "Hebrew",
            "Hebräisch",
            "Hébreu",
            "Ebraico",
            "Hebreo",
            "Hebreeuws",
            "Hebrajski",
        ],
    ),
    (
        "hi",
        [
            "Hindi/Urdu",
            "Hindi/Urdu",
            "Hindi/Urdu",
            "Hindi, urdu",
            "Hindi o urdu",
            "Hindi/Urdu",
            "Hindi/Urdu",
        ],
    ),
    (
        "hu",
        [
            "Hungarian",
            "Ungarisch",
            "Hongrois",
            "Ungherese",
            "Húngaro",
            "Hongaars",
            "Węgierski",
        ],
    ),
    (
        "it",
        [
            "Italian",
            "Italienisch",
            "Italienne",
            "Italiano",
            "Italiano",
            "Italiaans",
            "Włoski",
        ],
    ),
    (
        "ja",
        [
            "Japanese",
            "Japanisch",
            "Japonais",
            "Giapponese",
            "Japonés",
            "Japans",
            "Japoński",
        ],
    ),
    (
        "ko",
        [
            "Korean",
            "Koreanisch",
            "Coréen",
            "Coreano",
            "Coreano",
            "Koreaans",
            "Koreański",
        ],
    ),
    (
        "la",
        [
            "Latin", "Latein", "Latin", "Latino", "Latín", "Latijn", "Łacina",
        ],
    ),
    (
        "ms",
        [
            "Malay",
            "Malaiisch",
            "Malais",
            "Malese",
            "Malayo",
            "Maleis",
            "Malajski",
        ],
    ),
    (
        "nl",
        [
            "Dutch",
            "Niederländisch",
            "Néerlandais",
            "Olandese",
            "Holandés",
            "Nederlands",
            "Holenderski",
        ],
    ),
    (
        "no",
        [
            "Norwegian",
            "Norwegisch",
            "Norvégien",
            "Norvegese",
            "Noruego",
            "Noors",
            "Norweski",
        ],
    ),
    (
        "pl",
        [
            "Polish", "Polnisch", "Polonais", "Polacco", "Polaco", "Pools", "Polski",
        ],
    ),
    (
        "pt",
        [
            "Portuguese",
            "Portugiesisch",
            "Portugais",
            "Portoghese",
            "Portugués",
            "Portugees",
            "Portugalski",
        ],
    ),
    (
        "ru",
        [
            "Russian", "Russisch", "Russe", "Russo", "Ruso", "Russisch", "Rosyjski",
        ],
    ),
    (
        "sk",
        [
            "Slovak",
            "Slowakisch",
            "Slovak",
            "Slovacco",
            "Eslovaco",
            "Slovaaks",
            "Słowacki",
        ],
    ),
    (
        "sl",
        [
            "Slovenian",
            "Slowenisch",
            "Slovène",
            "Sloveno",
            "Esloveno",
            "Sloveens",
            "Słoweński",
        ],
    ),
    (
        "sr",
        [
            "Serbian", "Serbisch", "Serbe", "Serbo", "Serbio", "Servisch", "Serbski",
        ],
    ),
    (
        "sv",
        [
            "Swedish",
            "Schwedisch",
            "Suédois",
            "Svedese",
            "Sueco",
            "Zweeds",
            "Szwedzki",
        ],
    ),
    (
        "th",
        [
            "Thai",
            "Thai",
            "Thai",
            "Tailandese",
            "Tailandés",
            "Thais",
            "Tajski",
        ],
    ),
    (
        "tr",
        [
            "Turkish",
            "Türkisch",
            "Turc",
            "Turco",
            "Turco",
            "Turks",
            "Turecki",
        ],
    ),
    (
        "vi",
        [
            "Vietnamese",
            "Vietnamesisch",
            "Vietnamien",
            "Vietnamita",
            "Vietnamita",
            "Vietnamees",
            "Wietnamski",
        ],
    ),
    (
        "zh",
        [
            "Chinese",
            "Chinesisch",
            "Chinois",
            "Cinese",
            "Chino",
            "Chinees",
            "Chiński",
        ],
    ),
];

/// By ISO 3166 code.
pub const COUNTRIES: &[Row] = &[
    (
        "AD",
        [
            "Andorra", "Andorra", "Andorre", "Andorra", "Andorra", "Andorra", "Andora",
        ],
    ),
    (
        "AE",
        [
            "United Arab Emirates",
            "Vereinigte Arabische Emirate",
            "Émirats arabes unis",
            "Emirati Arabi Uniti",
            "Emiratos Árabes Unidos",
            "Verenigde Arabische Emiraten",
            "Zjednoczone Emiraty Arabskie",
        ],
    ),
    (
        "AF",
        [
            "Afghanistan",
            "Afghanistan",
            "Afghanistan",
            "Afghanistan",
            "Afganistán",
            "Afghanistan",
            "Afganistan",
        ],
    ),
    (
        "AG",
        [
            "Antigua and Barbuda",
            "Antigua und Barbuda",
            "Antigua-et-Barbuda",
            "Antigua e Barbuda",
            "Antigua y Barbuda",
            "Antigua en Barbuda",
            "Antigua i Barbuda",
        ],
    ),
    (
        "AI",
        [
            "Anguilla", "Anguilla", "Anguilla", "Anguilla", "Anguila", "Anguilla", "Anguilla",
        ],
    ),
    (
        "AL",
        [
            "Albania", "Albanien", "Albanie", "Albania", "Albania", "Albanië", "Albania",
        ],
    ),
    (
        "AM",
        [
            "Armenia", "Armenien", "Arménie", "Armenia", "Armenia", "Armenië", "Armenia",
        ],
    ),
    (
        "AO",
        [
            "Angola", "Angola", "Angola", "Angola", "Angola", "Angola", "Angola",
        ],
    ),
    (
        "AR",
        [
            "Argentina",
            "Argentinien",
            "Argentine",
            "Argentina",
            "Argentina",
            "Argentinië",
            "Argentyna",
        ],
    ),
    (
        "AT",
        [
            "Austria",
            "Österreich",
            "Autriche",
            "Austria",
            "Austria",
            "Oostenrijk",
            "Austria",
        ],
    ),
    (
        "AU",
        [
            "Australia",
            "Australien",
            "Australie",
            "Australia",
            "Australia",
            "Australië",
            "Australia",
        ],
    ),
    (
        "AW",
        [
            "Aruba", "Aruba", "Aruba", "Aruba", "Aruba", "Aruba", "Aruba",
        ],
    ),
    (
        "AZ",
        [
            "Azerbaijan",
            "Aserbaidschan",
            "Azerbaïdjan",
            "Azerbaigian",
            "Azerbaiyán",
            "Azerbeidzjan",
            "Azerbejdżan",
        ],
    ),
    (
        "BA",
        [
            "Bosnia and Herzegovina",
            "Bosnien und Herzegowina",
            "Bosnie-Herzégovine",
            "Bosnia-Erzegovina",
            "Bosnia-Herzegovina",
            "Bosnië en Herzegovina",
            "Bośnia i Hercegowina",
        ],
    ),
    (
        "BB",
        [
            "Barbados", "Barbados", "Barbade", "Barbados", "Barbados", "Barbados", "Barbados",
        ],
    ),
    (
        "BD",
        [
            "Bangladesh",
            "Bangladesch",
            "Bangladesh",
            "Bangladesh",
            "Bangladés",
            "Bangladesh",
            "Bangladesz",
        ],
    ),
    (
        "BE",
        [
            "Belgium", "Belgien", "Belgique", "Belgio", "Bélgica", "België", "Belgia",
        ],
    ),
    (
        "BF",
        [
            "Burkina Faso",
            "Burkina Faso",
            "Burkina Faso",
            "Burkina Faso",
            "Burkina Faso",
            "Burkina Faso",
            "Burkina Faso",
        ],
    ),
    (
        "BG",
        [
            "Bulgaria",
            "Bulgarien",
            "Bulgarie",
            "Bulgaria",
            "Bulgaria",
            "Bulgarije",
            "Bułgaria",
        ],
    ),
    (
        "BH",
        [
            "Bahrain", "Bahrain", "Bahreïn", "Bahrain", "Baréin", "Bahrein", "Bahrajn",
        ],
    ),
    (
        "BI",
        [
            "Burundi", "Burundi", "Burundi", "Burundi", "Burundi", "Burundi", "Burundi",
        ],
    ),
    (
        "BJ",
        [
            "Benin", "Benin", "Bénin", "Benin", "Benín", "Benin", "Benin",
        ],
    ),
    (
        "BL",
        [
            "Saint Barthélemy",
            "Saint Barthélemy",
            "Saint-Barthélemy",
            "Saint Barthélemy",
            "San Bartolomé",
            "Saint-Barthélemy",
            "Saint-Barthélemy",
        ],
    ),
    (
        "BM",
        [
            "Bermuda", "Bermuda", "Bermudes", "Bermuda", "Bermudas", "Bermuda", "Bermudy",
        ],
    ),
    (
        "BN",
        [
            "Brunei Darussalam",
            "Brunei Darussalam",
            "Brunei Darussalam",
            "Brunei Darussalam",
            "Brunéi",
            "Brunei Darussalam",
            "Brunei",
        ],
    ),
    (
        "BO",
        [
            "Bolivia", "Bolivien", "Bolivie", "Bolivia", "Bolivia", "Bolivia", "Boliwia",
        ],
    ),
    (
        "BR",
        [
            "Brazil",
            "Brasilien",
            "Brésil",
            "Brasile",
            "Brasil",
            "Brazilië",
            "Brazylia",
        ],
    ),
    (
        "BS",
        [
            "Bahamas", "Bahamas", "Bahamas", "Bahamas", "Bahamas", "Bahama's", "Bahamy",
        ],
    ),
    (
        "BT",
        [
            "Bhutan", "Bhutan", "Bhoutan", "Bhutan", "Bután", "Bhutan", "Bhutan",
        ],
    ),
    (
        "BW",
        [
            "Botswana", "Botsuana", "Botswana", "Botswana", "Botsuana", "Botswana", "Botswana",
        ],
    ),
    (
        "BY",
        [
            "Belarus",
            "Belarus",
            "Biélorussie",
            "Bielorussia",
            "Bielorrusia",
            "Belarus",
            "Białoruś",
        ],
    ),
    (
        "BZ",
        [
            "Belize", "Belize", "Belize", "Belize", "Belice", "Belize", "Belize",
        ],
    ),
    (
        "CA",
        [
            "Canada", "Kanada", "Canada", "Canada", "Canadá", "Canada", "Kanada",
        ],
    ),
    (
        "CC",
        [
            "Cocos (Keeling) Islands",
            "Kokosinseln (Keelinginseln)",
            "Îles Cocos (Keeling)",
            "Isole Cocos (Keeling)",
            "Islas Cocos (Keeling)",
            "Cocos- (Keeling-) Eilanden",
            "Wyspy Kokosowe",
        ],
    ),
    (
        "CD",
        [
            "Congo, The Democratic Republic of the",
            "Kongo, Demokratische Republik",
            "République démocratique du Congo",
            "Congo, Repubblica democratica del",
            "Congo, República Democrática del",
            "Congo, Democratische Republiek",
            "Demokratyczna Republika Kongo",
        ],
    ),
    (
        "CF",
        [
            "Central African Republic",
            "Zentralafrikanische Republik",
            "République centrafricaine",
            "Repubblica Centrafricana",
            "República Centroafricana",
            "Centraal-Afrikaanse Republiek",
            "Republika Środkowoafrykańska",
        ],
    ),
    (
        "CG",
        [
            "Congo, Republic of the",
            "Kongo, Republik",
            "République du Congo",
            "Congo, Repubblica del",
            "Congo, República del",
            "Congo, Republiek",
            "Kongo",
        ],
    ),
    (
        "CH",
        [
            "Switzerland",
            "Schweiz",
            "Suisse",
            "Svizzera",
            "Suiza",
            "Zwitserland",
            "Szwajcaria",
        ],
    ),
    (
        "CI",
        [
            "Côte d'Ivoire",
            "Côte d'Ivoire",
            "Côte d'Ivoire",
            "Costa d'Avorio",
            "Costa de Marfil",
            "Ivoorkust",
            "Wybrzeże Kości Słoniowej",
        ],
    ),
    (
        "CK",
        [
            "Cook Islands",
            "Cookinseln",
            "Îles Cook",
            "Isole Cook",
            "Islas Cook",
            "Cookeilanden",
            "Wyspy Cooka",
        ],
    ),
    (
        "CL",
        ["Chile", "Chile", "Chili", "Cile", "Chile", "Chili", "Chile"],
    ),
    (
        "CM",
        [
            "Cameroon", "Kamerun", "Cameroun", "Camerun", "Camerún", "Kameroen", "Kamerun",
        ],
    ),
    (
        "CN",
        ["China", "China", "Chine", "Cina", "China", "China", "Chiny"],
    ),
    (
        "CO",
        [
            "Colombia",
            "Kolumbien",
            "Colombie",
            "Colombia",
            "Colombia",
            "Colombia",
            "Kolumbia",
        ],
    ),
    (
        "CR",
        [
            "Costa Rica",
            "Costa Rica",
            "Costa Rica",
            "Costa Rica",
            "Costa Rica",
            "Costa Rica",
            "Kostaryka",
        ],
    ),
    (
        "CU",
        ["Cuba", "Kuba", "Cuba", "Cuba", "Cuba", "Cuba", "Kuba"],
    ),
    (
        "CV",
        [
            "Cape Verde",
            "Kap Verde",
            "Cap-Vert",
            "Capo Verde",
            "Cabo Verde",
            "Kaapverdië",
            "Republika Zielonego Przylądka",
        ],
    ),
    (
        "CW",
        [
            "Curacao", "Curaçao", "Curaçao", "Curacao", "Curazao", "Curaçao", "Curaçao",
        ],
    ),
    (
        "CX",
        [
            "Christmas Islands",
            "Weihnachtsinseln",
            "Île Christmas",
            "Isola di Natale",
            "Isla de Navidad",
            "Christmas Islands",
            "Wyspy Bożego Narodzenia",
        ],
    ),
    (
        "CY",
        [
            "Cyprus", "Zypern", "Chypre", "Cipro", "Chipre", "Cyprus", "Cypr",
        ],
    ),
    (
        "CZ",
        [
            "Czech Republic",
            "Tschechische Republik",
            "République tchèque",
            "Repubblica Ceca",
            "República Checa",
            "Tsjechische Republiek",
            "Czechy",
        ],
    ),
    (
        "DE",
        [
            "Germany",
            "Deutschland",
            "Allemagne",
            "Germania",
            "Alemania",
            "Duitsland",
            "Niemcy",
        ],
    ),
    (
        "DJ",
        [
            "Djibouti",
            "Dschibuti",
            "Djibouti",
            "Gibuti",
            "Yibuti",
            "Djibouti",
            "Dżibuti",
        ],
    ),
    (
        "DK",
        [
            "Denmark",
            "Dänemark",
            "Danemark",
            "Danimarca",
            "Dinamarca",
            "Denemarken",
            "Dania",
        ],
    ),
    (
        "DM",
        [
            "Dominica",
            "Dominica",
            "Dominique",
            "Dominica",
            "Dominica",
            "Dominica",
            "Dominika",
        ],
    ),
    (
        "DO",
        [
            "Dominican Republic",
            "Dominikanische Republik",
            "République dominicaine",
            "Repubblica Dominicana",
            "República Dominicana",
            "Dominicaanse Republiek",
            "Dominikana",
        ],
    ),
    (
        "DZ",
        [
            "Algeria", "Algerien", "Algérie", "Algeria", "Argelia", "Algerije", "Algieria",
        ],
    ),
    (
        "EC",
        [
            "Ecuador",
            "Ecuador",
            "Équateur",
            "Ecuador",
            "Ecuador",
            "Ecuador",
            "Ekwador",
        ],
    ),
    (
        "EE",
        [
            "Estonia", "Estland", "Estonie", "Estonia", "Estonia", "Estland", "Estonia",
        ],
    ),
    (
        "EG",
        [
            "Egypt", "Ägypten", "Égypte", "Egitto", "Egipto", "Egypte", "Egipt",
        ],
    ),
    (
        "ER",
        [
            "Eritrea",
            "Eritrea",
            "Érythrée",
            "Eritrea",
            "Eritrea",
            "Eritrea",
            "Erytrea",
        ],
    ),
    (
        "ES",
        [
            "Spain",
            "Spanien",
            "Espagne",
            "Spagna",
            "España",
            "Spanje",
            "Hiszpania",
        ],
    ),
    (
        "ET",
        [
            "Ethiopia",
            "Äthiopien",
            "Éthiopie",
            "Etiopia",
            "Etiopía",
            "Ethiopië",
            "Etiopia",
        ],
    ),
    (
        "FI",
        [
            "Finland",
            "Finnland",
            "Finlande",
            "Finlandia",
            "Finlandia",
            "Finland",
            "Finlandia",
        ],
    ),
    (
        "FJ",
        ["Fiji", "Fidschi", "Fidji", "Fiji", "Fiyi", "Fiji", "Fidżi"],
    ),
    (
        "FK",
        [
            "Falkland Islands",
            "Falklandinseln",
            "Îles Malouines",
            "Isole Falkland",
            "Islas Malvinas",
            "Falklandeilanden",
            "Falklandy (Malwiny)",
        ],
    ),
    (
        "FM",
        [
            "Micronesia, Federated States of",
            "Mikronesien, Föderierte Staaten von",
            "États fédérés de Micronésie",
            "Micronesia, Stati federati di",
            "Micronesia, Estados Federados de",
            "Federale Staten van Micronesië",
            "Mikronezja",
        ],
    ),
    (
        "FO",
        [
            "Faroe Islands",
            "Färöer-Inseln",
            "Îles Féroé",
            "Isole Faroe",
            "Islas Feroe",
            "Faeröer",
            "Wyspy Owcze",
        ],
    ),
    (
        "FR",
        [
            "France",
            "Frankreich",
            "France",
            "Francia",
            "Francia",
            "Frankrijk",
            "Francja",
        ],
    ),
    (
        "GA",
        [
            "Gabon", "Gabun", "Gabon", "Gabon", "Gabón", "Gabon", "Gabon",
        ],
    ),
    (
        "GB",
        [
            "United Kingdom",
            "Vereinigtes Königreich",
            "Royaume-Uni",
            "Regno Unito",
            "Reino Unido",
            "Verenigd Koninkrijk",
            "Zjednoczone Królestwo",
        ],
    ),
    (
        "GD",
        [
            "Grenada", "Grenada", "Grenade", "Grenada", "Granada", "Grenada", "Grenada",
        ],
    ),
    (
        "GE",
        [
            "Georgia", "Georgien", "Géorgie", "Georgia", "Georgia", "Georgië", "Gruzja",
        ],
    ),
    (
        "GG",
        [
            "Guernsey",
            "Guernsey",
            "Guernesey",
            "Guernsey",
            "Guernsey",
            "Guernsey",
            "Guernsey",
        ],
    ),
    (
        "GH",
        [
            "Ghana", "Ghana", "Ghana", "Ghana", "Ghana", "Ghana", "Ghana",
        ],
    ),
    (
        "GI",
        [
            "Gibraltar",
            "Gibraltar",
            "Gibraltar",
            "Gibilterra",
            "Gibraltar",
            "Gibraltar",
            "Gibraltar",
        ],
    ),
    (
        "GL",
        [
            "Greenland",
            "Grönland",
            "Groenland",
            "Groenlandia",
            "Groenlandia",
            "Groenland",
            "Grenlandia",
        ],
    ),
    (
        "GM",
        [
            "Gambia", "Gambia", "Gambie", "Gambia", "Gambia", "Gambia", "Gambia",
        ],
    ),
    (
        "GN",
        [
            "Guinea", "Guinea", "Guinée", "Guinea", "Guinea", "Guinee", "Gwinea",
        ],
    ),
    (
        "GP",
        [
            "Guadeloupe",
            "Guadeloupe",
            "Guadeloupe",
            "Guadalupa",
            "Guadalupe",
            "Guadeloupe",
            "Gwadelupa",
        ],
    ),
    (
        "GQ",
        [
            "Equatorial Guinea",
            "Äquatorialguinea",
            "Guinée équatoriale",
            "Guinea Equatoriale",
            "Guinea Ecuatorial",
            "Equatoriaal-Guinee",
            "Gwinea Równikowa",
        ],
    ),
    (
        "GR",
        [
            "Greece",
            "Griechenland",
            "Grèce",
            "Grecia",
            "Grecia",
            "Griekenland",
            "Grecja",
        ],
    ),
    (
        "GS",
        [
            "South Georgia and the South Sandwich Islands",
            "Südgeorgien und die Südlichen Sandwichinseln",
            "Géorgie du Sud-et-les îles Sandwich du Sud",
            "Georgia del Sud e Isole Sandwich Australi",
            "Islas Georgias del Sur y Sándwich del Sur",
            "South Georgia en de South Sandwich Eilanden",
            "Georgia Południowa i Sandwich Południowy",
        ],
    ),
    (
        "GT",
        [
            "Guatemala",
            "Guatemala",
            "Guatemala",
            "Guatemala",
            "Guatemala",
            "Guatemala",
            "Gwatemala",
        ],
    ),
    (
        "GU",
        ["Guam", "Guam", "Guam", "Guam", "Guam", "Guam", "Guam"],
    ),
    (
        "GW",
        [
            "Guinea-Bissau",
            "Guinea-Bissau",
            "Guinée-Bissau",
            "Guinea-Bissau",
            "Guinea-Bisáu",
            "Guinee-Bissau",
            "Gwinea Bissau",
        ],
    ),
    (
        "GY",
        [
            "Guyana", "Guyana", "Guyana", "Guyana", "Guyana", "Guyana", "Gujana",
        ],
    ),
    (
        "HK",
        [
            "Hong Kong",
            "Hongkong",
            "Hong Kong",
            "Hong Kong",
            "Hong Kong",
            "Hong Kong",
            "Hongkong",
        ],
    ),
    (
        "HM",
        [
            "Heard Island and Mcdonald Islands",
            "Heard und McDonaldinseln",
            "Îles Heard-et-MacDonald",
            "Isole Heard e McDonald",
            "Islas Heard y McDonald",
            "Heard en McDonaldeilanden",
            "Wyspy Heard i McDonalda",
        ],
    ),
    (
        "HN",
        [
            "Honduras", "Honduras", "Honduras", "Honduras", "Honduras", "Honduras", "Honduras",
        ],
    ),
    (
        "HR",
        [
            "Croatia",
            "Kroatien",
            "Croatie",
            "Croazia",
            "Croacia",
            "Kroatië",
            "Chorwacja",
        ],
    ),
    (
        "HT",
        [
            "Haiti", "Haiti", "Haïti", "Haiti", "Haití", "Haïti", "Haiti",
        ],
    ),
    (
        "HU",
        [
            "Hungary",
            "Ungarn",
            "Hongrie",
            "Ungheria",
            "Hungría",
            "Hongarije",
            "Węgry",
        ],
    ),
    (
        "ID",
        [
            "Indonesia",
            "Indonesien",
            "Indonésie",
            "Indonesia",
            "Indonesia",
            "Indonesië",
            "Indonezja",
        ],
    ),
    (
        "IE",
        [
            "Ireland", "Irland", "Irlande", "Irlanda", "Irlanda", "Ierland", "Irlandia",
        ],
    ),
    (
        "IL",
        [
            "Israel", "Israel", "Israël", "Israele", "Israel", "Israël", "Izrael",
        ],
    ),
    (
        "IN",
        [
            "India", "Indien", "Inde", "India", "India", "India", "Indie",
        ],
    ),
    (
        "IO",
        [
            "British Indian Ocean Territory",
            "Britisches Territorium im Indischen Ozean",
            "Territoire britannique de l'océan Indien",
            "Territorio britannico dell'Oceano Indiano",
            "Territorio Británico del Océano Índico",
            "Brits Indische Oceaanterritorium",
            "Brytyjskie Terytorium Oceanu Indyjskiego",
        ],
    ),
    (
        "IQ",
        ["Iraq", "Irak", "Irak", "Iraq", "Iraq", "Irak", "Irak"],
    ),
    (
        "IR",
        [
            "Iran, Islamic Republic of",
            "Iran, Islamische Republik",
            "République islamique d'Iran",
            "Iran, Repubblica Islamica dell'",
            "Irán, República Islámica de",
            "Islamitische Republiek Iran",
            "Iran",
        ],
    ),
    (
        "IS",
        [
            "Iceland", "Island", "Islande", "Islanda", "Islandia", "IJsland", "Islandia",
        ],
    ),
    (
        "IT",
        [
            "Italy", "Italien", "Italie", "Italia", "Italia", "Italië", "Włochy",
        ],
    ),
    (
        "JE",
        [
            "Jersey", "Jersey", "Jersey", "Jersey", "Jersey", "Jersey", "Jersey",
        ],
    ),
    (
        "JM",
        [
            "Jamaica",
            "Jamaika",
            "Jamaïque",
            "Giamaica",
            "Jamaica",
            "Jamaica",
            "Jamajka",
        ],
    ),
    (
        "JO",
        [
            "Jordan",
            "Jordanien",
            "Jordanie",
            "Giordania",
            "Jordania",
            "Jordanië",
            "Jordania",
        ],
    ),
    (
        "JP",
        [
            "Japan", "Japan", "Japon", "Giappone", "Japón", "Japan", "Japonia",
        ],
    ),
    (
        "KE",
        [
            "Kenya", "Kenia", "Kenya", "Kenya", "Kenia", "Kenia", "Kenia",
        ],
    ),
    (
        "KG",
        [
            "Kyrgyzstan",
            "Kirgisistan",
            "Kirghizistan",
            "Kirghizistan",
            "Kirguistán",
            "Kirgizië",
            "Kirgistan",
        ],
    ),
    (
        "KH",
        [
            "Cambodia",
            "Kambodscha",
            "Cambodge",
            "Cambogia",
            "Camboya",
            "Cambodja",
            "Kambodża",
        ],
    ),
    (
        "KI",
        [
            "Kiribati", "Kiribati", "Kiribati", "Kiribati", "Kiribati", "Kiribati", "Kiribati",
        ],
    ),
    (
        "KM",
        [
            "Comoros", "Komoren", "Comores", "Comore", "Comoras", "Comoren", "Komory",
        ],
    ),
    (
        "KN",
        [
            "Saint Kitts and Nevis",
            "St. Kitts und Nevis",
            "Saint-Christophe-et-Niévès",
            "Saint Kitts e Nevis",
            "San Cristóbal y Nieves",
            "Saint Kitts en Nevis",
            "Saint Kitts i Nevis",
        ],
    ),
    (
        "KP",
        [
            "North Korea (Democratic People's Republic of Korea)",
            "Nordkorea (Demokratische Volksrepublik Korea)",
            "Corée du Nord (République populaire démocratique de Corée)",
            "Corea del Nord (Repubblica Popolare Democratica di Corea)",
            "Corea del Norte (República Popular Democrática de Corea)",
            "Noord-Korea (Democratische Volksrepubliek Korea)",
            "Korea Północna (Koreańska Republika Ludowo-Demokratyczna)",
        ],
    ),
    (
        "KR",
        [
            "South Korea (Republic of Korea)",
            "Südkorea (Republik Korea)",
            "Corée du Sud (République de Corée)",
            "Corea del Sud (Repubblica di Corea)",
            "Corea del Sur (República de Corea)",
            "Zuid-Korea (Republiek Korea)",
            "Korea Południowa",
        ],
    ),
    (
        "KW",
        [
            "Kuwait", "Kuwait", "Koweït", "Kuwait", "Kuwait", "Koeweit", "Kuwejt",
        ],
    ),
    (
        "KY",
        [
            "Cayman Islands",
            "Kaimaninseln",
            "Îles Caïmans",
            "Isole Cayman",
            "Islas Caimán",
            "Kaaimaneilanden",
            "Kajmany",
        ],
    ),
    (
        "KZ",
        [
            "Kazakhstan",
            "Kasachstan",
            "Kazakhstan",
            "Kazakistan",
            "Kazajistán",
            "Kazachstan",
            "Kazachstan",
        ],
    ),
    (
        "LA",
        [
            "Lao People's Democratic Republic",
            "Laos, Demokratische Volksrepublik",
            "République démocratique populaire lao",
            "Repubblica Popolare Democratica del Laos",
            "República Democrática Popular Lao",
            "Democratische Volksrepubliek Laos",
            "Laos",
        ],
    ),
    (
        "LB",
        [
            "Lebanon", "Libanon", "Liban", "Libano", "Líbano", "Libanon", "Liban",
        ],
    ),
    (
        "LC",
        [
            "Saint Lucia",
            "St. Lucia",
            "Sainte-Lucie",
            "Saint Lucia",
            "Santa Lucía",
            "Saint Lucia",
            "Saint Lucia",
        ],
    ),
    (
        "LI",
        [
            "Liechtenstein",
            "Liechtenstein",
            "Liechtenstein",
            "Liechtenstein",
            "Liechtenstein",
            "Liechtenstein",
            "Liechtenstein",
        ],
    ),
    (
        "LK",
        [
            "Sri Lanka",
            "Sri Lanka",
            "Sri Lanka",
            "Sri Lanka",
            "Sri Lanka",
            "Sri Lanka",
            "Sri Lanka",
        ],
    ),
    (
        "LR",
        [
            "Liberia", "Liberia", "Liberia", "Liberia", "Liberia", "Liberia", "Liberia",
        ],
    ),
    (
        "LS",
        [
            "Lesotho", "Lesotho", "Lesotho", "Lesotho", "Lesoto", "Lesotho", "Lesotho",
        ],
    ),
    (
        "LT",
        [
            "Lithuania",
            "Litauen",
            "Lituanie",
            "Lituania",
            "Lituania",
            "Litouwen",
            "Litwa",
        ],
    ),
    (
        "LU",
        [
            "Luxembourg",
            "Luxemburg",
            "Luxembourg",
            "Lussemburgo",
            "Luxemburgo",
            "Luxemburg",
            "Luksemburg",
        ],
    ),
    (
        "LV",
        [
            "Latvia", "Lettland", "Lettonie", "Lettonia", "Letonia", "Letland", "Łotwa",
        ],
    ),
    (
        "LY",
        [
            "Libya", "Libyen", "Libye", "Libia", "Libia", "Libië", "Libia",
        ],
    ),
    (
        "MA",
        [
            "Morocco",
            "Marokko",
            "Maroc",
            "Marocco",
            "Marruecos",
            "Marokko",
            "Maroko",
        ],
    ),
    (
        "MC",
        [
            "Monaco", "Monaco", "Monaco", "Monaco", "Mónaco", "Monaco", "Monako",
        ],
    ),
    (
        "MD",
        [
            "Moldova, Republic of",
            "Moldau, Republik",
            "République de Moldavie",
            "Moldavia, Repubblica di",
            "Moldavia, República de",
            "Republiek Moldavië",
            "Mołdawia",
        ],
    ),
    (
        "ME",
        [
            "Montenegro",
            "Montenegro",
            "Monténégro",
            "Montenegro",
            "Montenegro",
            "Montenegro",
            "Czarnogóra",
        ],
    ),
    (
        "MF",
        [
            "Saint-Martin",
            "Saint-Martin",
            "Saint-Martin",
            "Saint-Martin",
            "San Martín",
            "Saint-Martin",
            "Saint-Martin",
        ],
    ),
    (
        "MG",
        [
            "Madagascar",
            "Madagaskar",
            "Madagascar",
            "Madagascar",
            "Madagascar",
            "Madagaskar",
            "Madagaskar",
        ],
    ),
    (
        "MH",
        [
            "Marshall Islands",
            "Marshallinseln",
            "Îles Marshall",
            "Isole Marshall",
            "Islas Marshall",
            "Marshalleilanden",
            "Wyspy Marshalla",
        ],
    ),
    (
        "MK",
        [
            "North Macedonia",
            "Nordmazedonien",
            "Macédoine du Nord",
            "Macedonia del Nord",
            "Macedonia del Norte",
            "Noord-Macedonië",
            "Północna Macedonia",
        ],
    ),
    (
        "ML",
        ["Mali", "Mali", "Mali", "Mali", "Malí", "Mali", "Mali"],
    ),
    (
        "MM",
        [
            "Myanmar / Burma",
            "Myanmar /Birma",
            "Myanmar/Birmanie",
            "Myanmar / Birmania",
            "Myanmar/Birmania",
            "Myanmar / Birma",
            "Mjanma / Birma",
        ],
    ),
    (
        "MN",
        [
            "Mongolia",
            "Mongolei",
            "Mongolie",
            "Mongolia",
            "Mongolia",
            "Mongolië",
            "Mongolia",
        ],
    ),
    (
        "MO",
        [
            "Macau", "Macau", "Macao", "Macau", "Macao", "Macau", "Makau",
        ],
    ),
    (
        "MP",
        [
            "Northern Mariana Islands",
            "Nördliche Marianen",
            "Îles Mariannes du Nord",
            "Isole Marianne settentrionali",
            "Islas Marianas del Norte",
            "Noordelijke Marianen",
            "Mariany Północne",
        ],
    ),
    (
        "MQ",
        [
            "Martinique",
            "Martinique",
            "Martinique",
            "Martinica",
            "Martinica",
            "Martinique",
            "Martynika",
        ],
    ),
    (
        "MR",
        [
            "Mauritania",
            "Mauretanien",
            "Mauritanie",
            "Mauritania",
            "Mauritania",
            "Mauritanië",
            "Mauretania",
        ],
    ),
    (
        "MS",
        [
            "Montserrat",
            "Montserrat",
            "Montserrat",
            "Montserrat",
            "Montserrat",
            "Montserrat",
            "Montserrat",
        ],
    ),
    (
        "MT",
        [
            "Malta", "Malta", "Malte", "Malta", "Malta", "Malta", "Malta",
        ],
    ),
    (
        "MU",
        [
            "Mauritius",
            "Mauritius",
            "Maurice",
            "Mauritius",
            "Mauricio",
            "Mauritius",
            "Mauritius",
        ],
    ),
    (
        "MV",
        [
            "Maldives",
            "Malediven",
            "Maldives",
            "Maldive",
            "Maldivas",
            "Maldiven",
            "Malediwy",
        ],
    ),
    (
        "MW",
        [
            "Malawi", "Malawi", "Malawi", "Malawi", "Malaui", "Malawi", "Malawi",
        ],
    ),
    (
        "MX",
        [
            "Mexico", "Mexiko", "Mexique", "Messico", "México", "Mexico", "Meksyk",
        ],
    ),
    (
        "MY",
        [
            "Malaysia",
            "Malaysia",
            "Malaisie",
            "Malesia",
            "Malasia",
            "Maleisië",
            "Malezja",
        ],
    ),
    (
        "MZ",
        [
            "Mozambique",
            "Mosambik",
            "Mozambique",
            "Mozambico",
            "Mozambique",
            "Mozambique",
            "Mozambik",
        ],
    ),
    (
        "NA",
        [
            "Namibia", "Namibia", "Namibie", "Namibia", "Namibia", "Namibië", "Namibia",
        ],
    ),
    (
        "NC",
        [
            "New Caledonia",
            "Neukaledonien",
            "Nouvelle-Calédonie",
            "Nuova Caledonia",
            "Nueva Caledonia",
            "Nieuw-Caledonië",
            "Nowa Kaledonia",
        ],
    ),
    (
        "NE",
        [
            "Niger", "Niger", "Niger", "Niger", "Níger", "Niger", "Niger",
        ],
    ),
    (
        "NF",
        [
            "Norfolk Island",
            "Norfolkinsel",
            "Île Norfolk",
            "Isola Norfolk",
            "Isla Norfolk",
            "Norfolkeiland",
            "Wyspa Norfolk",
        ],
    ),
    (
        "NG",
        [
            "Nigeria", "Nigeria", "Nigeria", "Nigeria", "Nigeria", "Nigeria", "Nigeria",
        ],
    ),
    (
        "NI",
        [
            "Nicaragua",
            "Nicaragua",
            "Nicaragua",
            "Nicaragua",
            "Nicaragua",
            "Nicaragua",
            "Nikaragua",
        ],
    ),
    (
        "NL",
        [
            "Netherlands",
            "Niederlande",
            "Pays-Bas",
            "Paesi Bassi",
            "Países Bajos",
            "Nederland",
            "Holandia",
        ],
    ),
    (
        "NO",
        [
            "Norway",
            "Norwegen",
            "Norvège",
            "Norvegia",
            "Noruega",
            "Noorwegen",
            "Norwegia",
        ],
    ),
    (
        "NP",
        [
            "Nepal", "Nepal", "Népal", "Nepal", "Nepal", "Nepal", "Nepal",
        ],
    ),
    (
        "NR",
        [
            "Nauru", "Nauru", "Nauru", "Nauru", "Nauru", "Nauru", "Nauru",
        ],
    ),
    (
        "NU",
        ["Niue", "Niue", "Niue", "Niue", "Niue", "Niue", "Niue"],
    ),
    (
        "NZ",
        [
            "New Zealand",
            "Neuseeland",
            "Nouvelle-Zélande",
            "Nuova Zelanda",
            "Nueva Zelanda",
            "Nieuw-Zeeland",
            "Nowa Zelandia",
        ],
    ),
    (
        "OM",
        ["Oman", "Oman", "Oman", "Oman", "Omán", "Oman", "Oman"],
    ),
    (
        "PA",
        [
            "Panama", "Panama", "Panama", "Panama", "Panamá", "Panama", "Panama",
        ],
    ),
    (
        "PE",
        ["Peru", "Peru", "Pérou", "Perù", "Perú", "Peru", "Peru"],
    ),
    (
        "PF",
        [
            "French Polynesia Includes Tahiti",
            "Französisch-Polynesien, einschließlich Tahiti",
            "Polynésie française, y compris Tahiti",
            "Polinesia francese (inclusa Tahiti)",
            "Polinesia Francesa (incluida Tahití)",
            "Frans-Polynesië Inclusief Tahiti",
            "Polinezja Francuska z Tahiti",
        ],
    ),
    (
        "PG",
        [
            "Papua New Guinea",
            "Papua-Neuguinea",
            "Papouasie-Nouvelle-Guinée",
            "Papua Nuova Guinea",
            "Papúa Nueva Guinea",
            "Papoea-Nieuw-Guinea",
            "Papua-Nowa Gwinea",
        ],
    ),
    (
        "PH",
        [
            "Philippines",
            "Philippinen",
            "Philippines",
            "Filippine",
            "Filipinas",
            "Filipijnen",
            "Filipiny",
        ],
    ),
    (
        "PK",
        [
            "Pakistan",
            "Pakistan",
            "Pakistan",
            "Pakistan",
            "Pakistán",
            "Pakistan",
            "Pakistan",
        ],
    ),
    (
        "PL",
        [
            "Poland", "Polen", "Pologne", "Polonia", "Polonia", "Polen", "Polska",
        ],
    ),
    (
        "PM",
        [
            "Saint Pierre and Miquelon",
            "Saint-Pierre und Miquelon",
            "Saint-Pierre-et-Miquelon",
            "Saint Pierre e Miquelon",
            "San Pedro y Miquelón",
            "Saint Pierre en Miquelon",
            "Saint Pierre i Miquelon",
        ],
    ),
    (
        "PR",
        [
            "Puerto Rico",
            "Puerto Rico",
            "Porto Rico",
            "Porto Rico",
            "Puerto Rico",
            "Puerto Rico",
            "Portoryko",
        ],
    ),
    (
        "PT",
        [
            "Portugal",
            "Portugal",
            "Portugal",
            "Portogallo",
            "Portugal",
            "Portugal",
            "Portugalia",
        ],
    ),
    (
        "PW",
        [
            "Palau", "Palau", "Palaos", "Palau", "Palaos", "Palau", "Palau",
        ],
    ),
    (
        "PY",
        [
            "Paraguay", "Paraguay", "Paraguay", "Paraguay", "Paraguay", "Paraguay", "Paragwaj",
        ],
    ),
    (
        "QA",
        [
            "Qatar", "Katar", "Qatar", "Qatar", "Qatar", "Qatar", "Katar",
        ],
    ),
    (
        "RE",
        [
            "Reunion", "Réunion", "Réunion", "Riunione", "Reunión", "Réunion", "Reunion",
        ],
    ),
    (
        "RO",
        [
            "Romania",
            "Rumänien",
            "Roumanie",
            "Romania",
            "Rumanía",
            "Roemenië",
            "Rumunia",
        ],
    ),
    (
        "RS",
        [
            "Serbia", "Serbien", "Serbie", "Serbia", "Serbia", "Servië", "Serbia",
        ],
    ),
    (
        "RU",
        [
            "Russian Federation",
            "Russische Föderation",
            "Fédération de Russie",
            "Federazione Russa",
            "Rusia, Federación de",
            "Russische Federatie",
            "Rosja",
        ],
    ),
    (
        "RW",
        [
            "Rwanda", "Ruanda", "Rwanda", "Ruanda", "Ruanda", "Rwanda", "Rwanda",
        ],
    ),
    (
        "SA",
        [
            "Saudi Arabia",
            "Saudi-Arabien",
            "Arabie saoudite",
            "Arabia Saudita",
            "Arabia Saudí",
            "Saudi-Arabië",
            "Arabia Saudyjska",
        ],
    ),
    (
        "SB",
        [
            "Solomon Islands",
            "Salomonen",
            "Îles Salomon",
            "Isole Salomone",
            "Islas Salomón",
            "Salomonseilanden",
            "Wyspy Salomona",
        ],
    ),
    (
        "SC",
        [
            "Seychelles",
            "Seychellen",
            "Seychelles",
            "Seychelles",
            "Seychelles",
            "Seychellen",
            "Seszele",
        ],
    ),
    (
        "SD",
        [
            "Sudan", "Sudan", "Soudan", "Sudan", "Sudán", "Soedan", "Sudan",
        ],
    ),
    (
        "SE",
        [
            "Sweden", "Schweden", "Suède", "Svezia", "Suecia", "Zweden", "Szwecja",
        ],
    ),
    (
        "SG",
        [
            "Singapore",
            "Singapur",
            "Singapour",
            "Singapore",
            "Singapur",
            "Singapore",
            "Singapur",
        ],
    ),
    (
        "SH",
        [
            "Saint Helena",
            "St. Helena",
            "Sainte-Hélène",
            "Sant'Elena",
            "Santa Elena",
            "Sint-Helena",
            "Święta Helena",
        ],
    ),
    (
        "SI",
        [
            "Slovenia",
            "Slowenien",
            "Slovénie",
            "Slovenia",
            "Eslovenia",
            "Slovenië",
            "Słowenia",
        ],
    ),
    (
        "SJ",
        [
            "Svalbard and Jan Mayen",
            "Svalbard und Jan Mayen",
            "Svalbard et Jan Mayen",
            "Svalbard e Jan Mayen",
            "Svalbard y Jan Mayen",
            "Spitsbergen en Jan Mayen",
            "Svalbard i Jan Mayen",
        ],
    ),
    (
        "SK",
        [
            "Slovakia",
            "Slowakei",
            "Slovaquie",
            "Slovacchia",
            "Eslovaquia",
            "Slowakije",
            "Słowacja",
        ],
    ),
    (
        "SL",
        [
            "Sierra Leone",
            "Sierra Leone",
            "Sierra Leone",
            "Sierra Leone",
            "Sierra Leona",
            "Sierra Leone",
            "Sierra Leone",
        ],
    ),
    (
        "SM",
        [
            "San Marino",
            "San Marino",
            "Saint-Marin",
            "San Marino",
            "San Marino",
            "San Marino",
            "San Marino",
        ],
    ),
    (
        "SN",
        [
            "Senegal",
            "Senegal",
            "Sénégal",
            "Senegal",
            "Senegal",
            "Senegal",
            "Senegal",
        ],
    ),
    (
        "SO",
        [
            "Somalia", "Somalia", "Somalie", "Somalia", "Somalia", "Somalië", "Somalia",
        ],
    ),
    (
        "SR",
        [
            "Suriname", "Surinam", "Suriname", "Suriname", "Surinam", "Suriname", "Surinam",
        ],
    ),
    (
        "ST",
        [
            "Sao Tome and Principe",
            "São Tomé und Príncipe",
            "Sao Tomé-et-Principe",
            "São Tomé e Príncipe",
            "Santo Tomé y Príncipe",
            "Sao Tome en Principe",
            "Wyspy Świętego Tomasza i Książęca",
        ],
    ),
    (
        "SV",
        [
            "El Salvador",
            "El Salvador",
            "Salvador",
            "El Salvador",
            "El Salvador",
            "El Salvador",
            "Salwador",
        ],
    ),
    (
        "SY",
        [
            "Syria", "Syrien", "Syrie", "Siria", "Siria", "Syrië", "Syria",
        ],
    ),
    (
        "SZ",
        [
            "Eswatini", "Eswatini", "Eswatini", "Eswatini", "Esuatini", "Eswatini", "Eswatini",
        ],
    ),
    (
        "TA",
        [
            "Tristan da Cunha",
            "Tristan da Cunha",
            "Tristan da Cunha",
            "Tristan da Cunha",
            "Tristán de Acuña",
            "Tristan da Cunha",
            "Tristan da Cunha",
        ],
    ),
    (
        "TC",
        [
            "Turks and Caicos Islands",
            "Turks- und Caicosinseln",
            "Îles Turques-et-Caïques",
            "Isole Turks e Caicos",
            "Islas Turcas y Caicos",
            "Turks- en Caicoseilanden",
            "Turks i Caicos",
        ],
    ),
    (
        "TD",
        ["Chad", "Tschad", "Tchad", "Ciad", "Chad", "Tsjaad", "Czad"],
    ),
    (
        "TF",
        [
            "French Southern Territories and Antartic Lands",
            "Französische Südgebiete und Antarktisgebiete",
            "Territoires français du Sud et terres antarctiques",
            "Terre Australi e Antartiche Francesi",
            "Territorios Australes Franceses e Islas Antárticas",
            "Franse Zuidelijke en Antarctische Gebieden en Antarctische Landen",
            "Francuskie Terytoria Południowe",
        ],
    ),
    (
        "TG",
        ["Togo", "Togo", "Togo", "Togo", "Togo", "Togo", "Togo"],
    ),
    (
        "TH",
        [
            "Thailand",
            "Thailand",
            "Thaïlande",
            "Thailandia",
            "Tailandia",
            "Thailand",
            "Tajlandia",
        ],
    ),
    (
        "TJ",
        [
            "Tajikistan",
            "Tadschikistan",
            "Tadjikistan",
            "Tagikistan",
            "Tayikistán",
            "Tadzjikistan",
            "Tadżykistan",
        ],
    ),
    (
        "TK",
        [
            "Tokelau", "Tokelau", "Tokelau", "Tokelau", "Tokelau", "Tokelau", "Tokelau",
        ],
    ),
    (
        "TM",
        [
            "Turkmenistan",
            "Turkmenistan",
            "Turkménistan",
            "Turkmenistan",
            "Turkmenistán",
            "Turkmenistan",
            "Turkmenistan",
        ],
    ),
    (
        "TN",
        [
            "Tunisia", "Tunesien", "Tunisie", "Tunisia", "Túnez", "Tunesië", "Tunezja",
        ],
    ),
    (
        "TO",
        [
            "Tonga", "Tonga", "Tonga", "Tonga", "Tonga", "Tonga", "Tonga",
        ],
    ),
    (
        "TR",
        [
            "Türkiye", "Türkei", "Turquie", "Turchia", "Turquía", "Turkije", "Turcja",
        ],
    ),
    (
        "TT",
        [
            "Trinidad and Tobago",
            "Trinidad und Tobago",
            "Trinité-et-Tobago",
            "Trinidad e Tobago",
            "Trinidad y Tobago",
            "Trinidad en Tobago",
            "Trynidad i Tobago",
        ],
    ),
    (
        "TV",
        [
            "Tuvalu", "Tuvalu", "Tuvalu", "Tuvalu", "Tuvalu", "Tuvalu", "Tuvalu",
        ],
    ),
    (
        "TW",
        [
            "Taiwan", "Taiwan", "Taïwan", "Taiwan", "Taiwán", "Taiwan", "Tajwan",
        ],
    ),
    (
        "TZ",
        [
            "Tanzania, United Republic of",
            "Tansania, Vereinigte Republik",
            "République unie de Tanzanie",
            "Tanzania, Repubblica Unita di",
            "Tanzania, República Unida de",
            "Tanzania, Verenigde Republiek",
            "Tanzania",
        ],
    ),
    (
        "UA",
        [
            "Ukraine",
            "Ukraine",
            "Ukraine",
            "Ucraina",
            "Ucrania",
            "Oekraïne",
            "Ukraina",
        ],
    ),
    (
        "UG",
        [
            "Uganda", "Uganda", "Ouganda", "Uganda", "Uganda", "Uganda", "Uganda",
        ],
    ),
    (
        "US",
        [
            "United States",
            "USA",
            "États-Unis",
            "Stati Uniti",
            "Estados Unidos",
            "Verenigde Staten",
            "Stany Zjednoczone",
        ],
    ),
    (
        "UY",
        [
            "Uruguay", "Uruguay", "Uruguay", "Uruguay", "Uruguay", "Uruguay", "Urugwaj",
        ],
    ),
    (
        "UZ",
        [
            "Uzbekistan",
            "Usbekistan",
            "Ouzbékistan",
            "Uzbekistan",
            "Uzbekistán",
            "Oezbekistan",
            "Uzbekistan",
        ],
    ),
    (
        "VA",
        [
            "Vatican City",
            "Vatikanstadt",
            "Cité du Vatican",
            "Città del Vaticano",
            "Ciudad del Vaticano",
            "Vaticaan-Stad",
            "Watykan",
        ],
    ),
    (
        "VC",
        [
            "Saint Vincent and the Grenadines",
            "St. Vincent und die Grenadinen",
            "Saint-Vincent-et-les-Grenadines",
            "Saint Vincent e Grenadine",
            "San Vicente y las Granadinas",
            "Saint Vincent en de Grenadines",
            "Saint Vincent i Grenadyny",
        ],
    ),
    (
        "VE",
        [
            "Venezuela",
            "Venezuela",
            "Venezuela",
            "Venezuela",
            "Venezuela",
            "Venezuela",
            "Wenezuela",
        ],
    ),
    (
        "VN",
        [
            "Vietnam",
            "Vietnam",
            "Viêt Nam",
            "Vietnam",
            "Vietnam",
            "Vietnam",
            "Wietnam",
        ],
    ),
    (
        "VU",
        [
            "Vanuatu", "Vanuatu", "Vanuatu", "Vanuatu", "Vanuatu", "Vanuatu", "Vanuatu",
        ],
    ),
    (
        "WF",
        [
            "Wallis and Futuna",
            "Wallis und Futuna",
            "Wallis-et-Futuna",
            "Wallis e Futuna",
            "Wallis y Futuna",
            "Wallis en Futuna",
            "Wallis i Futuna",
        ],
    ),
    (
        "WS",
        [
            "Samoa", "Samoa", "Samoa", "Samoa", "Samoa", "Samoa", "Samoa",
        ],
    ),
    (
        "XK",
        [
            "Kosovo", "Kosovo", "Kosovo", "Kosovo", "Kósovo", "Kosovo", "Kosowo",
        ],
    ),
    (
        "YE",
        [
            "Yemen", "Jemen", "Yémen", "Yemen", "Yemen", "Jemen", "Jemen",
        ],
    ),
    (
        "YT",
        [
            "Mayotte", "Mayotte", "Mayotte", "Mayotte", "Mayotte", "Mayotte", "Majotta",
        ],
    ),
    (
        "ZA",
        [
            "South Africa",
            "Südafrika",
            "Afrique du Sud",
            "Sud Africa",
            "Sudáfrica",
            "Zuid-Afrika",
            "Południowa Afryka",
        ],
    ),
    (
        "ZM",
        [
            "Zambia", "Sambia", "Zambie", "Zambia", "Zambia", "Zambia", "Zambia",
        ],
    ),
    (
        "ZW",
        [
            "Zimbabwe", "Simbabwe", "Zimbabwe", "Zimbabwe", "Zimbabue", "Zimbabwe", "Zimbabwe",
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The options dialog offers these codes, each with ebay.com's name for it.
    #[test]
    fn the_dialog_lists_the_same() {
        let ts = include_str!("../../../src/lib/ebayLists.ts");
        for (name, list) in [("EBAY_LANGUAGES", LANGUAGES), ("EBAY_COUNTRIES", COUNTRIES)] {
            let start = ts.find(&format!("{name}: [string, string][] = [")).unwrap();
            let text = &ts[start..start + ts[start..].find("];").unwrap()];
            let theirs: Vec<&str> = text.split('"').skip(1).step_by(2).collect();
            let ours: Vec<&str> = list.iter().flat_map(|(code, v)| [*code, v[EN]]).collect();
            assert_eq!(theirs, ours, "{name}");
        }
    }

    /// A code is there once, and no site has one word for two of them.
    #[test]
    fn every_value_is_one_code() {
        for list in [LANGUAGES, COUNTRIES] {
            for column in EN..=PL {
                let mut seen = std::collections::HashSet::new();
                for (code, values) in list {
                    assert!(!values[column].trim().is_empty(), "{code}");
                    assert!(seen.insert(values[column]), "{code}: {}", values[column]);
                }
            }
            let codes: std::collections::HashSet<_> = list.iter().map(|(c, _)| c).collect();
            assert_eq!(codes.len(), list.len());
        }
        assert_eq!(value(COUNTRIES, "jp", DE), Some("Japan"));
        assert_eq!(value(COUNTRIES, "US", DE), Some("USA"));
        assert_eq!(value(LANGUAGES, "ja", PL), Some("Japoński"));
        assert_eq!(value(LANGUAGES, "xx", EN), None);
    }
}
