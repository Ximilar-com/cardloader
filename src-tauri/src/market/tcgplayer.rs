//! A TCGplayer list of a session's ungraded trading cards: product line, set, name, number, TCGplayer's
//! condition and the price, with the TCGplayer product (from Ximilar's match) to find each card by.
//!
//! It is a list to enter in Seller Portal, not an "Import to Staged" file: that import matches rows by TCGplayer's
//! SKU ids (product + condition + printing + language), which only Seller Portal's own export carries. Graded
//! cards are sold as Listings with Photos and TCGplayer has no sports cards, so neither is listed.

use serde::Serialize;
use serde_json::Value;

use super::{csv_line, graded_condition, slabbed, tcgplayer_product, PricedItem, Skipped};
use crate::ebay::listing::{self, Kind, Preview};
use crate::ebay::sites::US;
use crate::model::{CardCondition, ItemDetail, ItemSummary};

pub const HEADER: &[&str] = &[
    "Product Line",
    "Set Name",
    "Product Name",
    "Number",
    "Condition",
    "Quantity",
    "TCG Marketplace Price",
    "TCGplayer Product Id",
    "Product URL",
];

/// TCGplayer's product line for a game as Ximilar's taxonomy spells it; other games keep their name.
pub fn product_line(game: &str) -> &str {
    match game {
        "Pokemon" => "Pokemon",
        "Magic The Gathering" => "Magic",
        "YuGiOh!" => "YuGiOh",
        "One Piece" => "One Piece Card Game",
        "Lorcana" => "Lorcana TCG",
        "Flesh and Blood" => "Flesh & Blood TCG",
        "Digimon" => "Digimon Card Game",
        "Star Wars Unlimited" => "Star Wars Unlimited",
        "Dragon Ball Super" => "Dragon Ball Super Fusion World",
        "Final Fantasy" => "Final Fantasy TCG",
        "Vanguard" => "Cardfight Vanguard",
        other => other,
    }
}

/// TCGplayer's name for the condition (it has no Mint: Near Mint is its best).
pub fn condition_name(condition: CardCondition) -> &'static str {
    match condition {
        CardCondition::NearMint => "Near Mint",
        CardCondition::Excellent => "Lightly Played",
        CardCondition::VeryGood => "Moderately Played",
        CardCondition::Poor => "Heavily Played",
    }
}

/// Why TCGplayer can't take the card, if it can't.
pub fn problem(item: &ItemSummary) -> Option<String> {
    if item.card.name.trim().is_empty() {
        return Some("the card isn't identified".into());
    }
    match listing::kind(item) {
        Ok(Kind::Tcg) => {}
        Ok(Kind::Sport) => return Some("TCGplayer doesn't sell sports cards".into()),
        Ok(Kind::Comic) => return Some("TCGplayer doesn't sell comics".into()),
        Err(why) => return Some(why.replace("eBay", "TCGplayer")),
    }
    slabbed(item)
        .then(|| "graded cards are sold as Listings with Photos on TCGplayer, one by one".into())
}

/// `grading`: the card's grading record, which names the scale of its condition.
pub fn preview(item: &ItemSummary, grading: Option<&Value>) -> Preview {
    let card = &item.card;
    let number = if card.card_number.is_empty() {
        String::new()
    } else {
        format!(" #{}", card.card_number)
    };
    Preview {
        item_id: item.id,
        seq: item.seq,
        thumb_path: item.thumb_path.clone(),
        title: format!("{}{number}", card.name),
        // TCGplayer's products have their own names: the list only says which card is meant.
        custom_title: false,
        left_out: Vec::new(),
        category: Some(
            [product_line(&card.subcategory), card.set_name.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · "),
        ),
        condition: Some(match graded_condition(item, grading) {
            Some(c) => format!("{} (from grading)", condition_name(c)),
            None => "Ungraded".into(),
        }),
        price: item
            .usd_price()
            .filter(|p| p.is_finite() && *p > 0.0)
            .map(|p| ((p * 100.0).round() / 100.0).max(0.01)),
        specifics: Vec::new(),
        site: US.id.into(),
        currency: "USD".into(),
        sku: String::new(),
        ebay: None,
        changed: false,
        ungraded: None,
        problem: problem(item),
    }
}

/// The card's row; `condition` for cards whose condition wasn't graded.
pub fn row(item: &ItemDetail, price: f64, condition: CardCondition) -> Vec<String> {
    let s = &item.summary;
    let product = tcgplayer_product(item);
    vec![
        product_line(&s.card.subcategory).to_string(),
        s.card.set_name.clone(),
        s.card.name.clone(),
        s.card.card_number.clone(),
        condition_name(graded_condition(s, item.grading.as_ref()).unwrap_or(condition)).to_string(),
        "1".into(),
        format!("{:.2}", ((price * 100.0).round() / 100.0).max(0.01)),
        product.clone().unwrap_or_default(),
        product
            .map(|id| format!("https://www.tcgplayer.com/product/{id}"))
            .unwrap_or_default(),
    ]
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Export {
    pub rows: usize,
    pub skipped: Vec<Skipped>,
}

/// The list as CSV text: the cards TCGplayer takes, in session order.
pub fn csv(cards: &[(ItemDetail, PricedItem)], condition: CardCondition) -> (String, Export) {
    let mut text = csv_line(&HEADER.iter().map(|h| h.to_string()).collect::<Vec<_>>());
    let mut export = Export {
        rows: 0,
        skipped: Vec::new(),
    };
    for (item, priced) in cards {
        let reason = problem(&item.summary).or_else(|| {
            (!(priced.price.is_finite() && priced.price > 0.0)).then(|| "no price".to_string())
        });
        match reason {
            Some(reason) => export.skipped.push(Skipped {
                seq: item.summary.seq,
                reason,
            }),
            None => {
                text.push_str(&csv_line(&row(item, priced.price, condition)));
                export.rows += 1;
            }
        }
    }
    (text, export)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market::test_item as item;
    use crate::model::SlabLabel;

    #[test]
    fn ungraded_trading_cards_become_rows() {
        let mtg = item("tcg", "Magic The Gathering");
        let mut played = item("tcg", "Pokemon");
        played.summary.condition = Some("Lightly Played".into());
        let mut slab = item("tcg", "Pokemon");
        slab.summary.slab = Some(SlabLabel {
            company: "PSA".into(),
            grade: "10".into(),
            certificate: String::new(),
        });
        let sport = item("sport", "Baseball");
        let comic = item("comics", "Comics");
        let priced = |id| PricedItem {
            item_id: id,
            price: 0.234,
        };
        let (text, export) = csv(
            &[
                (mtg, priced(1)),
                (played, priced(1)),
                (slab, priced(1)),
                (sport, priced(1)),
                (comic, priced(1)),
            ],
            CardCondition::VeryGood,
        );
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], HEADER.join(","));
        assert_eq!(
            lines[1],
            "Magic,Guilds of Ravnica,Leapfrog,42,Moderately Played,1,0.23,176868,https://www.tcgplayer.com/product/176868"
        );
        assert!(lines[2].starts_with("Pokemon,Guilds of Ravnica,Leapfrog,42,Lightly Played,"));
        assert_eq!(export.rows, 2);
        assert_eq!(export.skipped.len(), 3);
        assert!(export.skipped[0].reason.contains("Listings with Photos"));
        assert!(export.skipped[1].reason.contains("sports"));
        assert!(export.skipped[2].reason.contains("comics"));
    }

    /// Cardmarket's "Light Played" is below its "Good": a card graded so is Moderately Played. Elsewhere (Whatnot's
    /// scale, in an imported list) "Light Played" is the step below Near Mint.
    #[test]
    fn cardmarket_light_played_is_moderately_played() {
        use serde_json::{json, Value};
        let light_played = |grading: Value| {
            let mut card = item("tcg", "Pokemon");
            card.summary.condition = Some("Light Played".into());
            card.grading = Some(grading);
            card
        };
        let ximilar = light_played(
            json!({"endpoint": "condition", "response": {"records": [{"_objects": [
            {"name": "Card", "Condition": [{"label": "Light Played", "mode": "cardmarket"}]}]}]}}),
        );
        let local_condition = light_played(
            json!({"endpoint": "condition", "engine": "local/lfm2.5-vl-3b", "response": {"records": [
                {"_id": "card", "_objects": [{"Condition": [{"label": "Light Played", "mode": "Cardmarket"}]}]}]}}),
        );
        let local_grade = light_played(
            json!({"endpoint": "grade", "engine": "local/lfm2.5-vl-3b", "scale": "cardmarket", "response": {
                "records": [{"_id": "card", "grades": {"final": 4.5, "condition": "Light Played"}}]}}),
        );
        let imported = light_played(json!({"endpoint": "imported", "response": {"records": [
            {"grades": {"final": null, "condition": "Light Played"}}]}}));
        let priced = PricedItem {
            item_id: 1,
            price: 2.0,
        };
        let (text, _) = csv(
            &[
                (ximilar, priced),
                (local_condition, priced),
                (local_grade, priced),
                (imported, priced),
            ],
            CardCondition::NearMint,
        );
        let conditions: Vec<&str> = text
            .lines()
            .skip(1)
            .map(|l| l.split(',').nth(4).unwrap())
            .collect();
        assert_eq!(
            conditions,
            [
                "Moderately Played",
                "Moderately Played",
                "Moderately Played",
                "Lightly Played"
            ]
        );
    }

    /// The preview names the condition the file gets, on the scale the card was graded on.
    #[test]
    fn the_preview_and_the_file_agree_on_the_condition() {
        let mut card = item("tcg", "Pokemon");
        card.summary.condition = Some("Light Played".into());
        card.grading = Some(
            serde_json::json!({"endpoint": "condition", "response": {"records": [{"_objects": [
            {"name": "Card", "Condition": [{"label": "Light Played", "mode": "cardmarket"}]}]}]}}),
        );
        let shown = preview(&card.summary, card.grading.as_ref())
            .condition
            .unwrap();
        let priced = PricedItem {
            item_id: 1,
            price: 2.0,
        };
        let (text, _) = csv(&[(card, priced)], CardCondition::NearMint);
        let written = text.lines().nth(1).unwrap().split(',').nth(4).unwrap();
        assert_eq!(written, "Moderately Played");
        assert_eq!(shown, "Moderately Played (from grading)");
    }

    #[test]
    fn the_preview_names_the_product_line() {
        let p = preview(&item("tcg", "YuGiOh!").summary, None);
        assert_eq!(p.category.as_deref(), Some("YuGiOh · Guilds of Ravnica"));
        assert_eq!(p.price, Some(0.23));
        assert_eq!(p.problem, None);
    }
}
