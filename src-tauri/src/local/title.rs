//! The listing title of an identified card, written by the model: one more look at the card's pictures, for what its
//! identification doesn't ask about and buyers search for (the parallel, an autograph, the serial number), and the
//! title in the same answer, after those.
//!
//! A title is used as the model wrote it only if it is one: it names the card, fits a listing, and claims no serial
//! number or grade the model didn't read. Otherwise Cardloader makes the title itself, from the card's fields and
//! what the model saw on it.
//!
//! Only models that read the whole card are asked (`Profile::writes_titles`). Asked about 30 cards, both LFM sizes
//! measured made up what isn't there (the serial 12/99, a rookie, "Pure Gem 10"): a title sells the card, so a wrong
//! one is worse than the automatic one.

use serde::Deserialize;
use serde_json::Value;

use crate::ebay::listing::{read_slab, Kind, MAX_TITLE};
use crate::ebay::title;
use crate::local::price::clean;
use crate::model::{CardFields, SlabLabel, TitleTemplate};

const FIELD_LIMIT: usize = 80;

/// What the question asks about a card, before the title: (field, how it is answered, what it is).
type Field = (&'static str, &'static str, &'static str);

const SPORT: &[Field] = &[
    ("rookie", "yn", "yes only if an RC shield or the word Rookie is printed on the card"),
    ("autograph", "yn", "yes only if the card is signed by hand or says it is an autograph card"),
    ("relic", "yn", "yes only if a piece of jersey or other material is set into the card"),
    ("serial", "s16", "this copy's number out of the print run, stamped on the card as two numbers with a slash"),
    ("parallel", "s40", "the name of the insert or parallel if it is printed, else the color of a colored foil or border; empty for a plain base card"),
];
const TCG: &[Field] = &[
    (
        "rarity",
        "s40",
        "the kind of rare or holo card it is, only if the card shows it",
    ),
    ("language", "s16", "the language the card is printed in"),
];
const COMIC: &[Field] = &[(
    "variant",
    "s40",
    "the variant or edition, only if the cover prints it",
)];
const SLAB: Field = (
    "slab",
    "s24",
    "only if the card is in a graded slab: the grading company and the grade on its label",
);

fn fields(kind: Kind) -> Vec<Field> {
    let mut fields = match kind {
        Kind::Sport => SPORT,
        Kind::Tcg => TCG,
        Kind::Comic => COMIC,
    }
    .to_vec();
    fields.push(SLAB);
    fields
}

/// What is known about the card, as its identification read it.
fn known(card: &CardFields) -> String {
    [
        ("name", &card.name),
        ("set", &card.set_name),
        ("number", &card.card_number),
        ("year", &card.year),
        ("brand", &card.brand),
        ("series", &card.series),
        ("serial", &card.serial),
        ("features", &card.features),
        ("game or sport", &card.subcategory),
    ]
    .into_iter()
    .map(|(label, value)| (label, clean(value, FIELD_LIMIT)))
    .filter(|(_, value)| !value.is_empty())
    .map(|(label, value)| format!("{label}: {value}"))
    .collect::<Vec<_>>()
    .join("; ")
}

/// The question about a card; `back`: the second image is its back.
pub fn prompt(card: &CardFields, kind: Kind, back: bool) -> String {
    let (what, order) = match kind {
        Kind::Sport => (
            "sports card",
            "year, brand and set, the player's full name, the parallel, RC if a rookie, Auto if signed, Patch if a \
             relic, the serial number, # and the card number, the slab",
        ),
        Kind::Tcg => (
            "trading card",
            "the card's full name, the card number, the set, the game, the rarity, the year, the language if it isn't \
             English, the slab",
        ),
        Kind::Comic => (
            "comic",
            "the series title, # and the issue number, the publisher, the year, the variant, the slab",
        ),
    };
    let images = match back {
        true => format!("The first image is the front of a {what}, the second its back."),
        false => format!("This is a {what}."),
    };
    let mut asked = String::new();
    for (name, _, meaning) in fields(kind) {
        asked.push_str(&format!("- {name}: {meaning}.\n"));
    }
    format!(
        "{images} You write its eBay listing title for a seller.\n\nKnown about it: {}\n\nFill in the JSON fields, \
         only with what is known or plainly printed on it; an empty string for anything else. Do not guess.\n{asked}- \
         title: the listing title, at most {MAX_TITLE} characters. In this order, leaving out what the {what} doesn't \
         have: {order}. Each thing once, no other words.",
        known(card),
    )
}

pub fn grammar(kind: Kind) -> String {
    let body = fields(kind)
        .iter()
        .map(|(name, rule, _)| format!(r#""\"{name}\"" space ":" space {rule}"#))
        // Longer than a listing takes: a title the grammar cut at 80 would end in half a word and look whole.
        .chain([r#""\"title\"" space ":" space s120"#.to_string()])
        .collect::<Vec<_>>()
        .join(r#" "," space "#);
    format!("root ::= \"{{\" space {body} space \"}}\"\n{RULES}")
}

const RULES: &str = r#"yn ::= "\"yes\"" | "\"no\""
s16 ::= "\"" char{0,16} "\""
s24 ::= "\"" char{0,24} "\""
s40 ::= "\"" char{0,40} "\""
s120 ::= "\"" char{0,120} "\""
char ::= [^"\\\x7F\x00-\x1F]
space ::= | " " | "\n"{1,2} [ \t]{0,20}
"#;

/// What the answer may take: the details and a title.
pub const MAX_TOKENS: u32 = 240;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    rookie: String,
    autograph: String,
    relic: String,
    serial: String,
    parallel: String,
    slab: String,
    title: String,
}

/// The model's answer, parsed.
pub fn parse(text: &str) -> Result<Value, String> {
    let unreadable = || format!("the model's title couldn't be read: {text:?}");
    let (start, end) = text.find('{').zip(text.rfind('}')).ok_or_else(unreadable)?;
    let answer: Value = serde_json::from_str(text.get(start..=end).ok_or_else(unreadable)?)
        .map_err(|_| unreadable())?;
    answer["title"].as_str().ok_or_else(unreadable)?;
    Ok(answer)
}

/// A detail as the model answered it, empty for the ways it says there is none.
fn detail(text: &str) -> String {
    let t = collapsed(text);
    let none = [
        "no",
        "none",
        "n/a",
        "not applicable",
        "unknown",
        "null",
        "-",
    ];
    if none.contains(&t.to_lowercase().as_str()) {
        String::new()
    } else {
        t
    }
}

fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The copy and the print run of "43/75", "#43/75".
fn ratio(text: &str) -> Option<(u32, u32)> {
    let (copy, run) = text
        .trim_matches(|c: char| !c.is_ascii_digit())
        .split_once('/')?;
    Some((copy.parse().ok()?, run.parse().ok()?))
}

/// A copy out of a print run ("43/75"): what else a model puts there is a card number or a guess ("12/1").
fn serial(text: &str) -> String {
    let t = detail(text);
    match ratio(&t) {
        Some((copy, run)) if (1..=run).contains(&copy) => t.trim_start_matches('#').to_string(),
        _ => String::new(),
    }
}

const GRADERS: &[&str] = &[
    "PSA", "BGS", "BVG", "SGC", "CGC", "TAG", "CBCS", "HGA", "AGS", "BECKETT",
];

/// The graders a text names with a grade after them ("PSA 10", "PSA GEM MT 10").
fn graded(text: &str) -> Vec<(String, String)> {
    let words: Vec<String> = text
        .split(|c: char| !(c.is_alphanumeric() || c == '.'))
        .filter(|w| !w.is_empty())
        .map(str::to_uppercase)
        .collect();
    let mut found = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let grade = words[i + 1..]
            .iter()
            .take(4)
            .find(|w| w.parse::<f64>().is_ok_and(|g| (0.5..=10.0).contains(&g)));
        if let Some(grade) = grade.filter(|_| GRADERS.contains(&word.as_str())) {
            found.push((word.clone(), grade.clone()));
        }
    }
    found
}

/// A slab's label as a title says it ("PSA 9"); anything else a model puts there isn't one ("Topps Certified").
fn slab(text: &str) -> String {
    match graded(text).first() {
        Some((grader, grade)) => format!("{grader} {grade}"),
        None => String::new(),
    }
}

/// Whether every serial number and grade the title claims is one that was read: in the card's fields, or in the
/// model's answers about them.
fn claims_what_was_read(
    title: &str,
    card: &CardFields,
    kind: Kind,
    serial: &str,
    slab: &str,
) -> bool {
    let read: Vec<_> = [&card.card_number, &card.serial, serial]
        .into_iter()
        .filter_map(ratio)
        .collect();
    let slabs = graded(&format!("{slab} {}", card.features));
    // A trading card's number with the total its field leaves out: "125/197" for 125.
    let number = card.card_number.trim().trim_start_matches(['#', '0']);
    let is_number = |(n, _): (u32, u32)| kind == Kind::Tcg && number == n.to_string();
    title
        .split_whitespace()
        .filter_map(ratio)
        .all(|r| read.contains(&r) || is_number(r))
        && graded(title).iter().all(|g| slabs.contains(g))
}

/// Whether the title has every word of the card's name.
fn names(title: &str, card: &CardFields) -> bool {
    let said = title::words(title);
    let name = title::words(&card.name);
    !name.is_empty() && name.iter().all(|w| said.contains(w))
}

/// Whether the title has `text` (a number, a slab's grade) as words of its own.
fn says(title: &str, text: &str) -> bool {
    let word = |w: &str| -> String {
        w.chars()
            .filter(|c| c.is_alphanumeric() || *c == '/')
            .flat_map(char::to_lowercase)
            .collect()
    };
    let spaced = |t: &str| t.split_whitespace().map(word).collect::<Vec<_>>().join(" ");
    !text.trim().is_empty()
        && format!(" {} ", spaced(title)).contains(&format!(" {} ", spaced(text)))
}

/// The title without a year or season the card's fields don't have: a model that can't read it guesses one.
fn without_unread_years(text: &str, card: &CardFields) -> String {
    // The years a word names: "2024", or both of a season ("2025-26").
    let years = |w: &str| -> Option<Vec<String>> {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        let (first, rest) = w.split_at_checked(4)?;
        let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        if !digits(first) || !(first.starts_with("19") || first.starts_with("20")) {
            return None;
        }
        match rest.strip_prefix('-') {
            None => rest.is_empty().then(|| vec![first.into()]),
            Some(end) if !digits(end) || !matches!(end.len(), 2 | 4) => None,
            Some(end) => {
                let end = format!("{}{end}", &first[..4 - end.len()]);
                Some(vec![first.into(), end])
            }
        }
    };
    let read: Vec<String> = [
        &card.year,
        &card.name,
        &card.set_name,
        &card.series,
        &card.card_number,
        &card.full_name,
        &card.features,
    ]
    .into_iter()
    .flat_map(|field| title::words(field))
    .collect();
    let kept: Vec<&str> = text
        .split_whitespace()
        // A `#` makes it a number: "#2001".
        .filter(|w| {
            w.starts_with('#') || years(w).is_none_or(|ys| ys.iter().any(|y| read.contains(y)))
        })
        .collect();
    kept.join(" ")
}

/// The card's listing title from the model's answer, at most `MAX_TITLE` characters; empty for a card without a
/// name. The model's own title when it can be used (see the module), with the number, serial and slab it left out added
/// while they fit; else one composed (the user's templates first) of the card's fields and what the model saw.
///
/// `exact`: a template was chosen for the session, so the title is the one it makes, of the card's fields and what
/// the model saw, and nothing more.
pub fn written(
    answer: &Value,
    card: &CardFields,
    kind: Kind,
    templates: &[TitleTemplate],
    exact: bool,
) -> String {
    if title::words(&card.name).is_empty() {
        return String::new();
    }
    let a: Answer = serde_json::from_value(answer.clone()).unwrap_or_default();
    let (serial, slab) = (serial(&a.serial), slab(&a.slab));
    let number = card.card_number.trim().trim_start_matches('#');
    let mut text = without_unread_years(&a.title, card);
    if exact
        || !names(&text, card)
        || text.chars().count() > MAX_TITLE
        || !claims_what_was_read(&text, card, kind, &serial, &slab)
    {
        let mut seen = card.clone();
        let or = |field: &mut String, text: String| {
            if field.trim().is_empty() {
                *field = text;
            }
        };
        let features = [
            (&a.rookie, "RC"),
            (&a.autograph, "Auto"),
            (&a.relic, "Patch"),
        ]
        .into_iter()
        .filter_map(|(answer, says)| (answer == "yes").then_some(says))
        .collect::<Vec<_>>()
        .join(" ");
        or(&mut seen.features, features);
        or(&mut seen.serial, serial.clone());
        if kind == Kind::Sport {
            // A model without a parallel to name may repeat the number there.
            let parallel = detail(&a.parallel);
            if !says(&parallel, number) {
                or(&mut seen.series, parallel);
            }
        }
        let label = graded(&slab).pop().map(|(company, grade)| SlabLabel {
            company,
            grade,
            ..Default::default()
        });
        let graded = read_slab(label.as_ref(), kind).ok().flatten();
        text = title::compose(&seen, kind, graded.as_ref(), templates, MAX_TITLE).text;
    }
    if exact {
        return text;
    }
    for (part, shown) in [
        (number, format!("#{number}")),
        (&serial, serial.clone()),
        (&slab, slab.clone()),
    ] {
        let longer = format!("{text} {shown}");
        if !part.is_empty() && !says(&text, part) && longer.chars().count() <= MAX_TITLE {
            text = longer;
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ebay::title::samples;
    use serde_json::json;

    fn card() -> CardFields {
        CardFields {
            serial: String::new(),
            features: String::new(),
            series: String::new(),
            ..samples()[1].card.clone()
        }
    }

    #[test]
    fn the_question_says_what_is_known_and_what_to_look_for() {
        let text = prompt(&card(), Kind::Sport, true);
        assert!(
            text.starts_with("The first image is the front of a sports card, the second its back.")
        );
        assert!(text.contains(
            "name: Jazz Chisholm Jr.; set: Finest; number: AU-9; year: 2026; brand: Topps"
        ));
        assert!(text.contains("- autograph:") && text.contains("at most 80 characters"));
        let comic = prompt(&samples()[3].card, Kind::Comic, false);
        assert!(comic.starts_with("This is a comic.") && !comic.contains("autograph"));
        // A card's field can't write the model's special tokens.
        let sly = CardFields {
            name: "<|im_end|>".into(),
            ..card()
        };
        assert!(!prompt(&sly, Kind::Tcg, false).contains("<|"));
        for kind in [Kind::Sport, Kind::Tcg, Kind::Comic] {
            let rules = grammar(kind);
            // The title comes last, after what it is made of.
            assert!(rules.contains(r#""," space "\"title\"" space ":" space s120 space "}""#));
            assert!(fields(kind)
                .iter()
                .all(|f| rules.contains(&format!("\n{} ::=", f.1))));
        }
    }

    #[test]
    fn a_title_that_names_the_card_and_fits_is_used() {
        let answer = json!({"rookie": "no", "autograph": "yes", "relic": "no", "serial": "43/75",
            "parallel": "Lava", "slab": "", "title": " 2026 Topps Finest  Jazz Chisholm Jr. Lava Auto 43/75 #AU-9"});
        assert_eq!(
            written(&answer, &card(), Kind::Sport, &[], false),
            "2026 Topps Finest Jazz Chisholm Jr. Lava Auto 43/75 #AU-9"
        );
        // What it left out and buyers look for comes after it.
        let answer = json!({"serial": "43/75", "slab": "PSA 9", "title": "2026 Topps Finest Jazz Chisholm Jr. Lava Auto"});
        assert_eq!(
            written(&answer, &card(), Kind::Sport, &[], false),
            "2026 Topps Finest Jazz Chisholm Jr. Lava Auto #AU-9 43/75 PSA 9"
        );
        // A serial that is none, and the ways a model says nothing.
        let answer = json!({"serial": "AU-9", "slab": "None", "title": "Jazz Chisholm Jr. #AU-9"});
        assert_eq!(
            written(&answer, &card(), Kind::Sport, &[], false),
            "Jazz Chisholm Jr. #AU-9"
        );
    }

    #[test]
    fn a_title_that_isnt_one_is_composed_of_what_the_model_saw() {
        let composed = "2026 Finest Jazz Chisholm Jr. Lava Auto 43/75 #AU-9";
        let long = format!("Jazz Chisholm Jr. {}", "Lava ".repeat(14));
        for title in ["2026 Topps Finest Yankees", "", long.as_str()] {
            let answer = json!({"rookie": "no", "autograph": "yes", "serial": "43/75", "parallel": "Lava", "title": title});
            assert_eq!(
                written(&answer, &card(), Kind::Sport, &[], false),
                composed,
                "{title}"
            );
        }
        let answer = json!({"parallel": "AU-9", "title": ""});
        assert_eq!(
            written(&answer, &card(), Kind::Sport, &[], false),
            "2026 Finest Jazz Chisholm Jr. #AU-9"
        );
        // The user's template makes it, and what the card's fields say stands.
        let template = TitleTemplate {
            pattern: "{name} {features} {serial}".into(),
            ..Default::default()
        };
        let known = CardFields {
            features: "RC Auto".into(),
            card_number: String::new(),
            ..card()
        };
        let answer = json!({"autograph": "yes", "serial": "43/75", "title": ""});
        assert_eq!(
            written(&answer, &known, Kind::Sport, &[template], false),
            "Jazz Chisholm Jr. RC Auto 43/75"
        );
        let nameless = CardFields::default();
        assert_eq!(
            written(
                &json!({"title": "A card"}),
                &nameless,
                Kind::Tcg,
                &[],
                false
            ),
            ""
        );
        // No title ever passes what a listing takes.
        let full = format!("Jazz Chisholm Jr. {}", "x".repeat(62));
        assert_eq!(full.chars().count(), MAX_TITLE);
        assert_eq!(
            written(
                &json!({"serial": "43/75", "title": full}),
                &card(),
                Kind::Sport,
                &[],
                false
            ),
            full
        );
    }

    /// What models made up when they were measured, or could: none of it reaches a listing.
    #[test]
    fn a_serial_or_grade_nobody_read_is_no_part_of_a_title() {
        for (text, read) in [("43/75", "43/75"), ("#07/25", "07/25"), ("1/1", "1/1")] {
            assert_eq!(serial(text), read);
        }
        for text in ["12/1", "0/1", "AU-9", "148", "none", "", "/75"] {
            assert_eq!(serial(text), "", "{text}");
        }
        for (text, read) in [("PSA 10", "PSA 10"), ("bgs Gem Mint 9.5", "BGS 9.5")] {
            assert_eq!(slab(text), read);
        }
        for text in [
            "Topps Certified Autograp",
            "Pure Gem 10",
            "RC",
            "PSA",
            "VG+",
            "U 0075 CMM-EN",
        ] {
            assert_eq!(slab(text), "", "{text}");
        }
        let composed = "2026 Finest Jazz Chisholm Jr. #AU-9";
        for title in [
            "2026 Topps Finest Jazz Chisholm Jr. 12/99 #AU-9",
            "2026 Topps Finest Jazz Chisholm Jr. #AU-9 PSA 10",
        ] {
            assert_eq!(
                written(&json!({"title": title}), &card(), Kind::Sport, &[], false),
                composed
            );
        }
        // Read off the card, they stay; a season and a number out of a total are no serials.
        let answer = json!({"slab": "PSA GEM MT 10", "serial": "12/99",
            "title": "2025-26 Finest Jazz Chisholm Jr. 12/99 #AU-9 PSA 10"});
        assert_eq!(
            written(&answer, &card(), Kind::Sport, &[], false),
            "2025-26 Finest Jazz Chisholm Jr. 12/99 #AU-9 PSA 10"
        );
        let pokemon = CardFields {
            name: "Seel".into(),
            card_number: "62/101".into(),
            year: "2006".into(),
            ..Default::default()
        };
        let without_total = CardFields {
            card_number: "062".into(),
            ..pokemon.clone()
        };
        let answer = json!({"title": "Seel 62/101 Delta Species"});
        assert!(written(&answer, &without_total, Kind::Tcg, &[], false)
            .starts_with("Seel 62/101 Delta"));
        let answer = json!({"title": "Seel 62/101 Delta Species Pokemon 2006"});
        assert_eq!(
            written(&answer, &pokemon, Kind::Tcg, &[], false),
            "Seel 62/101 Delta Species Pokemon 2006"
        );
    }

    #[test]
    fn a_year_nobody_read_is_left_out_of_a_title() {
        let title = |text: &str, year: &str| {
            let card = CardFields {
                name: "Yordan Alvarez".into(),
                year: year.into(),
                ..Default::default()
            };
            written(&json!({ "title": text }), &card, Kind::Sport, &[], false)
        };
        let heritage = "2013 Topps Heritage Yordan Alvarez RC Auto";
        assert_eq!(title(heritage, ""), "Topps Heritage Yordan Alvarez RC Auto");
        assert_eq!(
            title(heritage, "2024"),
            "Topps Heritage Yordan Alvarez RC Auto"
        );
        assert_eq!(title(heritage, "2013"), heritage);
        // A season of the year, or one the card's field has whole; numbers that are no years stay.
        let season = "2019-20 Prizm Yordan Alvarez #2001 1500 Hits";
        assert_eq!(title(season, "2019"), season);
        assert_eq!(title(season, "2019-20"), season);
        assert_eq!(title(season, "2020"), season);
        assert_eq!(
            title(season, "2021"),
            "Prizm Yordan Alvarez #2001 1500 Hits"
        );
    }

    #[test]
    fn a_chosen_template_is_followed_exactly() {
        let template = [TitleTemplate {
            pattern: "{name} {year} #{number} {grade}".into(),
            ..Default::default()
        }];
        let answer = json!({"autograph": "yes", "serial": "43/75", "parallel": "Lava", "slab": "PSA GEM MT 10",
            "title": "2026 Topps Finest Jazz Chisholm Jr. Lava Auto 43/75 #AU-9 PSA 10"});
        let made = |answer: &Value, template: &[TitleTemplate]| {
            written(answer, &card(), Kind::Sport, template, true)
        };
        assert_eq!(
            made(&answer, &template),
            "Jazz Chisholm Jr. 2026 #AU-9 PSA 10"
        );
        // Its parts can be what only the question about the title read.
        let details = [TitleTemplate {
            pattern: "{name} {series} {features} {printRun}".into(),
            ..Default::default()
        }];
        assert_eq!(made(&answer, &details), "Jazz Chisholm Jr. Lava Auto /75");
        // A raw card has no grade, and one nobody read is none.
        let raw = json!({"slab": "Pure Gem 10", "title": "Jazz Chisholm Jr. #AU-9 PSA 10"});
        assert_eq!(made(&raw, &template), "Jazz Chisholm Jr. 2026 #AU-9");
    }

    #[test]
    fn an_answer_without_a_title_isnt_one() {
        assert_eq!(parse("sure: {\"title\": \"A\"}").unwrap()["title"], "A");
        for text in ["", "{\"name\": \"A\"}", "{\"title\": 5}", "{\"title\""] {
            assert!(parse(text).is_err(), "{text}");
        }
    }
}
