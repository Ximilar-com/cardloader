//! What an LLM service is asked about a card, and what its answer makes of it: the card's identification, its grade
//! or condition, or where it is in its pictures. One question a card for each, with both sides where both count.
//!
//! A service can't be asked to correct an answer as an AI agent can (`mcp::tools`), so what isn't needed and can't
//! be read (a slab without a grade, a title that is too long) is left out, and what is needed fails the card.

use serde_json::{json, Value};

use crate::crop::Quad;
use crate::ebay::listing::{read_slab, Kind, MAX_TITLE};
use crate::ebay::title::{self, WRITING_RULES};
use crate::llm::{Picture, Question, Schema};
use crate::local::grade::{self, CardGrading, Scale, SideGrades};
use crate::model::{CardFields, GradingMode, IdMode, SlabLabel, TitleTemplate};
use crate::ximilar::recognition::{SPORTS, TCG_GAMES};

/// The long edge of the pictures sent, in pixels: to read a card's small print, to see its wear, and to find its
/// corners. Claude shrinks pictures over 1568 px, and much smaller ones for older models; corners found on a shrunk
/// picture would be off, so that one stays well under.
pub const IDENTIFY_EDGE: u32 = 1280;
pub const GRADE_EDGE: u32 = 1536;
pub const CROP_EDGE: u32 = 1024;

/// What the game field says for a game that isn't listed.
const OTHER: &str = "Other";
const SIDES: [&str; 2] = ["front", "back"];

/// What a session says about its cards, for the question that identifies them.
pub struct Known<'a> {
    pub mode: IdMode,
    /// The game or sport of every card; empty = not said.
    pub game: &'a str,
    /// Write the card's listing title too, by the user's templates when there are any.
    pub titles: Option<&'a [TitleTemplate]>,
}

/// An identification, as the session stores it.
#[derive(Debug, Clone, PartialEq)]
pub struct Identified {
    pub id_type: String,
    pub card: CardFields,
    /// high, medium or low; empty when it didn't say.
    pub certainty: String,
    pub note: String,
    /// The listing title it wrote; empty = the automatic one.
    pub title: String,
    pub slab: Option<SlabLabel>,
}

pub fn identify<'a>(known: &Known, pictures: &'a [Picture]) -> Question<'a> {
    let what = match known.mode {
        IdMode::Tcg => "a trading card of a card game",
        IdMode::Sport => "a sports card",
        IdMode::Comics => "a comic (a comic book, magazine or manga)",
        IdMode::Slab => "a trading card, a sports card or a comic in a graded slab",
        IdMode::Auto => "a trading card of a card game, a sports card or a comic",
    };
    let sides = match pictures.len() {
        1 => "its front",
        _ => "its front, then its back",
    };
    let mut prompt = format!(
        "The pictures show {what}: {sides}. Identify it for a seller's inventory.\n\n\
         Read what is printed: the name, the number, the small print along the bottom, the set symbol, and the back \
         of a sports card, where the number, year and set are. Use what you know of the game, the sport or the \
         publisher to name the set, the year or the parallel that the number, the symbol or the design points to. \
         Leave a field empty when you can't tell: a wrong set or number is worse than none. When you can't tell which \
         card it is at all, or the picture shows none, leave name empty and say why in note."
    );
    if !known.game.is_empty() {
        prompt.push_str(&format!("\n\nThe user says it is {}.", known.game));
    }
    let comic = known.mode == IdMode::Comics;
    let mut fields = vec![
        (
            "name",
            Schema::text(if comic {
                "The title of the series, as its logo prints it, not the title of a story."
            } else {
                "The card's name as printed: the character, the card's title, or the player's full name. Of a comic, \
                 the title of the series."
            }),
        ),
        (
            "card_number",
            Schema::text(if comic {
                "The issue number, without No. or #. Not the price, the date or the barcode."
            } else {
                "The card number as printed, with its letters (RC-12, 125/197). Not a copy's serial number, nor HP or \
                 power. Of a comic, the issue number."
            }),
        ),
        (
            "set_name",
            Schema::text(if comic {
                "The publisher (Marvel, DC, Image)."
            } else {
                "The set or product (Obsidian Flames, 2023 Panini Prizm). Of a comic, the publisher."
            }),
        ),
    ];
    if !comic {
        fields.push((
            "set_code",
            Schema::text("The set's short code, if the card prints one (OBF, LOB)."),
        ));
    }
    fields.push((
        "year",
        Schema::text(
            "The year or season of release (2023, 2022-23). Of a comic, the cover date's year.",
        ),
    ));
    let games: Vec<&str> = match known.mode {
        IdMode::Tcg => TCG_GAMES.to_vec(),
        IdMode::Sport => SPORTS.to_vec(),
        IdMode::Comics => Vec::new(),
        IdMode::Auto | IdMode::Slab => {
            fields.push((
                "card_type",
                Schema::choice(
                    "A trading card of a card game, a sports card, or a comic.",
                    ["tcg", "sport", "comics"],
                ),
            ));
            TCG_GAMES.iter().chain(SPORTS).copied().collect()
        }
    };
    if !games.is_empty() {
        fields.push((
            "game",
            Schema::choice(
                "The game or sport; Other for one that isn't listed, and for a comic.",
                games.into_iter().chain([OTHER]),
            ),
        ));
    }
    fields.push((
        "variant",
        Schema::text(
            "The variant, parallel or insert, only when the picture shows it (Silver Prizm, Reverse Holo, 1st Edition).",
        ),
    ));
    if !comic {
        fields.extend([
            (
                "brand",
                Schema::text("Who made the card (Topps, Panini), of a sports card."),
            ),
            (
                "team",
                Schema::text("The player's team on the card, of a sports card."),
            ),
            (
                "serial",
                Schema::text("The copy's serial number, stamped on a numbered card (43/75)."),
            ),
        ]);
    }
    fields.extend([
        (
            "features",
            Schema::text(
                "What a seller adds to a listing title, only what the picture shows (RC, Auto, Patch). Not the grade \
                 of a slab.",
            ),
        ),
        (
            "slab",
            Schema::Object(vec![
                (
                    "company",
                    Schema::text(
                        "Only for a card in a graded slab: the company on its label (PSA, CGC, BGS).",
                    ),
                ),
                ("grade", Schema::text("The grade on the label (10, 9.5, Authentic).")),
                ("certificate", Schema::text("The certification number on the label.")),
            ]),
        ),
    ]);
    if let Some(templates) = known.titles {
        prompt.push_str("\n\n");
        prompt.push_str(WRITING_RULES);
        if !templates.is_empty() {
            let patterns: Vec<String> = templates
                .iter()
                .map(|t| {
                    let (kind, only) = (json!(t.kind), json!(t.only));
                    format!(
                        "for {} cards ({}): {}",
                        kind.as_str().unwrap_or_default(),
                        only.as_str().unwrap_or_default(),
                        title::pattern(t)
                    )
                })
                .collect();
            prompt.push_str(&format!(
                " The user's own patterns, the first that is for the card applies: its order comes before the one \
                 above, the words that aren't in {{braces}} stay, and what it leaves out of the above is added. {}",
                patterns.join("; ")
            ));
        }
        fields.push((
            "listing_title",
            Schema::text(format!(
                "The card's listing title, at most {MAX_TITLE} characters."
            )),
        ));
    }
    fields.extend([
        (
            "certainty",
            Schema::choice(
                "How sure you are that it is this card.",
                ["high", "medium", "low"],
            ),
        ),
        (
            "note",
            Schema::text("What told you, or what you couldn't read, in a few words for the user."),
        ),
    ]);
    Question {
        prompt,
        pictures,
        name: "card",
        schema: Schema::Object(fields),
    }
}

/// A text of an answer, without the ways a model says there is none.
fn said(answer: &Value, field: &str) -> String {
    let text = answer[field].as_str().unwrap_or_default();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.to_lowercase().as_str() {
        "none" | "n/a" | "unknown" | "null" | "-" => String::new(),
        _ => text,
    }
}

pub fn identified(answer: &Value, known: &Known) -> Result<Identified, String> {
    let note = said(answer, "note");
    let name = said(answer, "name");
    if name.is_empty() {
        return Err(match note.as_str() {
            "" => "couldn't identify the card".into(),
            why => why.into(),
        });
    }
    let game = said(answer, "game");
    let game = TCG_GAMES
        .iter()
        .chain(SPORTS)
        .find(|g| g.eq_ignore_ascii_case(&game))
        .copied()
        .unwrap_or(known.game);
    let card_type = said(answer, "card_type").to_lowercase();
    let id_type = match known.mode {
        IdMode::Tcg => "tcg",
        IdMode::Sport => "sport",
        IdMode::Comics => "comics",
        _ if card_type == "comics" => "comics",
        _ if SPORTS.contains(&game) || (game.is_empty() && card_type == "sport") => "sport",
        _ => "tcg",
    };
    let label = &answer["slab"];
    let slab = SlabLabel {
        company: said(label, "company"),
        grade: said(label, "grade"),
        certificate: said(label, "certificate"),
    };
    // A label that can't be read as one would keep the card from being listed at all.
    let kind = Kind::of_type(id_type).unwrap_or(Kind::Tcg);
    let slab = (!slab.company.is_empty() && matches!(read_slab(Some(&slab), kind), Ok(Some(_))))
        .then_some(slab);
    let mut card = CardFields {
        name,
        set_name: said(answer, "set_name"),
        set_code: said(answer, "set_code"),
        card_number: said(answer, "card_number")
            .trim_start_matches('#')
            .trim()
            .to_string(),
        series: said(answer, "variant"),
        year: said(answer, "year"),
        subcategory: match id_type {
            "comics" => "Comics".into(),
            _ => game.to_string(),
        },
        brand: said(answer, "brand"),
        team: said(answer, "team"),
        serial: said(answer, "serial"),
        features: said(answer, "features"),
        ..CardFields::default()
    };
    card.full_name = card.composed_full_name();
    let title = said(answer, "listing_title");
    let fits = known.titles.is_some() && title.chars().count() <= MAX_TITLE;
    let certainty = said(answer, "certainty").to_lowercase();
    Ok(Identified {
        id_type: id_type.into(),
        card,
        certainty: match certainty.as_str() {
            "high" | "medium" | "low" => certainty,
            _ => String::new(),
        },
        note,
        title: if fits { title } else { String::new() },
        slab,
    })
}

/// As an AI agent is told (`mcp::tools`), without the close-ups it can ask for: a service is asked once.
const JUDGING_RULES: &str = "Grade the card whatever its picture is: a scan or a photo, but also a digital image, a \
render, a stock picture or a screenshot, small, blurry, or in a sleeve or slab. Rate what the picture shows: look at \
every corner and along every edge, and where no wear shows, rate it as having none. The back counts as much as the \
front. Judge the card and not its picture: dust, glare, blur, scan lines and the scratches of a sleeve, toploader or \
slab aren't wear.";

/// The question about the card's sides: one picture = its front, two = its front and back.
pub fn grade<'a>(mode: GradingMode, scale: &Scale, pictures: &'a [Picture]) -> Question<'a> {
    let asked = match mode {
        GradingMode::Condition => {
            let labels: Vec<String> = scale
                .labels
                .iter()
                .map(|(label, meaning, _)| format!("{label}: {meaning}"))
                .collect();
            format!(
                "Tell the condition of each side on the {} scale. {}.",
                scale.name,
                labels.join("; ")
            )
        }
        GradingMode::Centering => grade::CENTERING_RULES.to_string(),
        _ => format!("{} {}", grade::GRADE_RULES, grade::CENTERING_RULES),
    };
    let side = |side: &str| {
        let mut fields = vec![(
            "shown",
            Schema::flag(format!(
                "False only when the picture of the {side} shows no card at all (an empty table, a blank page); any \
                 rating will do then."
            )),
        )];
        match mode {
            GradingMode::Condition => fields.push((
                "condition",
                Schema::choice("", scale.labels.iter().map(|(label, ..)| *label)),
            )),
            GradingMode::Centering => {}
            _ => fields.extend([
                ("corners", Schema::number("1 to 10")),
                ("edges", Schema::number("1 to 10")),
                ("surface", Schema::number("1 to 10")),
            ]),
        }
        if side == "front" && mode != GradingMode::Condition {
            fields.push(("centering", Schema::number("1 to 10")));
        }
        Schema::Object(fields)
    };
    let mut fields = vec![(
        "note",
        Schema::text(
            "What wear you see and where (whitening on the back's top left corner), in a few words for the user; also \
             that the picture isn't of a physical card, or what it can't show.",
        ),
    )];
    fields.extend(SIDES.into_iter().zip(pictures).map(|(s, _)| (s, side(s))));
    Question {
        prompt: format!(
            "Grade the collectible card in the pictures, side by side as they are given. {asked} {JUDGING_RULES}"
        ),
        pictures,
        name: "grade",
        schema: Schema::Object(fields),
    }
}

/// What the ratings make of the card, with the note. `sides`: how many were shown.
pub fn graded(
    answer: &Value,
    mode: GradingMode,
    scale: &Scale,
    sides: usize,
) -> Result<(CardGrading, String), String> {
    let note = said(answer, "note");
    let mut judged = Vec::new();
    let mut no_back = false;
    for side in SIDES.into_iter().take(sides) {
        if answer[side]["shown"] == false {
            if side == "front" {
                return Err(no_card(&note));
            }
            no_back = true;
            continue;
        }
        let given: SideGrades = serde_json::from_value(answer[side].clone())
            .map_err(|_| format!("no ratings of the {side}"))?;
        judged.push(grade::side_judged(side, &given, mode, scale)?);
    }
    let mut grading = grade::judge(mode, scale, judged)?;
    if no_back {
        grading.raw["noBack"] = Value::String(note.clone());
    }
    Ok((grading, note))
}

fn no_card(note: &str) -> String {
    match note {
        "" => "the picture shows no card".into(),
        why => format!("the picture shows no card: {why}"),
    }
}

const CORNERS: [&str; 4] = ["top_left", "top_right", "bottom_right", "bottom_left"];

pub fn crop(pictures: &[Picture]) -> Question<'_> {
    let point = |means: &str| {
        Schema::Object(vec![
            (
                "x",
                Schema::number(format!("{means}, pixels from the left")),
            ),
            ("y", Schema::number("pixels from the top")),
        ])
    };
    let side = || {
        let mut fields = vec![(
            "shown",
            Schema::flag(
                "False only when this picture shows no card to cut out; any corners will do then.",
            ),
        )];
        let means = [
            "its top left",
            "its top right",
            "its bottom right",
            "its bottom left",
        ];
        fields.extend(CORNERS.into_iter().zip(means).map(|(c, m)| (c, point(m))));
        Schema::Object(fields)
    };
    let mut fields = vec![(
        "note",
        Schema::text("How the card lies in its pictures, in a few words for the user."),
    )];
    fields.extend(SIDES.into_iter().zip(pictures).map(|(s, _)| (s, side())));
    Question {
        prompt: "Find the collectible card in each picture, to cut it out: its four corners in pixels of that picture, \
                 whose width and height are given with it (0, 0 is its top left). Name them as the card is read \
                 upright: top_left is the card's own top left corner, also when it lies sideways or upside down. Put \
                 them where the card's outer edges meet (of a rounded corner, where the straight edges would), not \
                 inside its border, and not on the sleeve, holder or slab around it. A card that fills the picture has \
                 its corners at the picture's."
            .into(),
        pictures,
        name: "corners",
        schema: Schema::Object(fields),
    }
}

/// Where each side is in its picture, or why it can't be cut out, with the note. Corners named in an order that
/// would cut the card mirrored or folded are taken as the card lies in the picture instead.
#[allow(clippy::type_complexity)]
pub fn corners(
    answer: &Value,
    pictures: &[Picture],
) -> (Vec<(&'static str, Result<Quad, String>)>, String) {
    let note = said(answer, "note");
    let sides = SIDES
        .into_iter()
        .zip(pictures)
        .map(|(side, picture)| {
            let given = &answer[side];
            if given["shown"] == false {
                return (side, Err(no_card(&note)));
            }
            let (w, h) = (f64::from(picture.size.0), f64::from(picture.size.1));
            let mut points = [[0.0; 2]; 4];
            for (point, name) in points.iter_mut().zip(CORNERS) {
                match (given[name]["x"].as_f64(), given[name]["y"].as_f64()) {
                    (Some(x), Some(y)) => *point = [x, y],
                    _ => return (side, Err(format!("no {} corner", name.replace('_', " ")))),
                }
            }
            let quad = Quad::from_pixels((w, h), points)
                .or_else(|_| Quad::in_picture_order(points.map(|[x, y]| [x / w, y / h])));
            (side, quad)
        })
        .collect();
    (sides, note)
}
