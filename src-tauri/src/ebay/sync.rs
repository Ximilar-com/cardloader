//! eBay jobs of one session, run in the background (one at a time per session, see `Runner::ebay_start`):
//!
//! * **drafts**: upload each card's pictures, create (or replace) its inventory item, then create its offer —
//!   or update the offer it has, e.g. with a new price. An unpublished offer is a draft on eBay.
//! * **publish**: publish the session's drafts; each becomes a live listing, at once or at a start given, until
//!   which eBay keeps it from buyers (the offer's `listingStartDate`): scheduled.
//! * **refresh**: read the offers back: scheduled, listed, sold, or ended.
//! * **remove**: delete the offers (ending live listings) and inventory items.
//!
//! The bulk calls answer per card (HTTP 207), so one bad card doesn't stop the others: its error is kept on the
//! card. Failures every card would hit (login, network) stop the job and are kept on the session.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use super::client::EbayClient;
use super::listing::{self, CardCondition, Listing, MAX_BATCH};
use super::sites::{site_of, Site};
use crate::model::{EbayStatus, ItemDetail, ItemSummary, ListingPlan};
use crate::runner::Runner;
use crate::ximilar::http::{errors_text, ApiError, Failure};

/// Listings are read back at most this often unless asked.
const REFRESH_EVERY: TimeDelta = TimeDelta::minutes(10);

/// A listing's start is asked for at least this far ahead, so that a job of many cards gets to all of them.
const SOONEST: TimeDelta = TimeDelta::minutes(5);
/// eBay's help: a listing is scheduled "up to 3 weeks in advance". Its API documentation gives no limit.
const LATEST: TimeDelta = TimeDelta::days(21);
/// A card isn't given a start that comes sooner than this: eBay has to get the offer and publish it first.
const START_MARGIN: TimeDelta = TimeDelta::minutes(1);
/// How long after its start a scheduled listing may still not be live: eBay says they don't always start at the
/// exact time, and doesn't say how late.
const STARTS_LATE: TimeDelta = TimeDelta::hours(24);

fn time(text: &str) -> Option<DateTime<Utc>> {
    let time = DateTime::parse_from_rfc3339(text.trim()).ok()?;
    Some(time.with_timezone(&Utc))
}

/// A start as the card keeps it.
fn kept(start: DateTime<Utc>) -> String {
    start.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// When listings are to go live, as asked (RFC 3339): a time eBay can still schedule them for.
pub fn start_of(text: &str, now: DateTime<Utc>) -> Result<DateTime<Utc>, String> {
    let start = time(text)
        .ok_or("the start of a listing is written like 2026-12-18T10:00:00+01:00".to_string())?;
    if start < now + SOONEST {
        return Err("a listing's start must be at least 5 minutes from now".into());
    }
    if start > now + LATEST {
        return Err("eBay schedules a listing at most 3 weeks ahead".into());
    }
    Ok(start)
}

/// When the card's scheduled listing starts, if that is still to come.
fn start_ahead(item: &ItemSummary) -> Option<DateTime<Utc>> {
    let ebay = item.ebay.as_ref()?;
    let start = time(ebay.starts_at.as_deref()?)?;
    (ebay.status == Some(EbayStatus::Scheduled) && start > Utc::now()).then_some(start)
}

/// Where a card's listing is, from the offer eBay returned: `was` is where the card had it, `start` when it is
/// to go live, if it was given a start.
fn status_of(
    offer: &Value,
    was: Option<EbayStatus>,
    start: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> EbayStatus {
    let listing = &offer["listing"];
    let published = offer["status"].as_str() == Some("PUBLISHED");
    let state = listing["listingStatus"].as_str();
    if listing["soldQuantity"].as_i64().unwrap_or(0) > 0
        || (published && state == Some("OUT_OF_STOCK"))
    {
        return EbayStatus::Sold;
    }
    if published && matches!(state, Some("ENDED" | "EBAY_ENDED")) {
        return EbayStatus::Ended;
    }
    // eBay's documentation doesn't say what a listing reads as while it waits for its start. So until then
    // nothing but the two above changes a scheduled card, and after it only eBay calling the listing live does,
    // for as long as it may be late: a card read as ended would never be read back again.
    if let Some(start) = start {
        let waits = was == Some(EbayStatus::Scheduled);
        let live = published && state == Some("ACTIVE");
        if (published || waits) && now < start {
            return EbayStatus::Scheduled;
        }
        if waits && !live && now < start + STARTS_LATE {
            return EbayStatus::Scheduled;
        }
    }
    match (published, state) {
        (true, Some("INACTIVE" | "NOT_LISTED")) => EbayStatus::Ended,
        (true, _) => EbayStatus::Listed,
        // Withdrawn: the listing ended.
        (false, _) if matches!(was, Some(EbayStatus::Listed | EbayStatus::Scheduled)) => {
            EbayStatus::Ended
        }
        _ => EbayStatus::Draft,
    }
}

#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DraftItem {
    pub item_id: i64,
    pub price: f64,
}

pub enum Job {
    /// `condition`: the one ungraded cards are listed in; `None` = the one chosen for each card.
    Drafts {
        items: Vec<DraftItem>,
        condition: Option<CardCondition>,
    },
    /// The given cards' drafts, or all of the session's: live at once, or at `start`. With a start, cards that
    /// are named and scheduled already are moved to it.
    Publish {
        items: Option<Vec<i64>>,
        start: Option<DateTime<Utc>>,
    },
    /// The cards' listings as they read now, onto the offers they have: each at the price asked for it and in
    /// the condition chosen for it.
    Update(Vec<i64>),
    Refresh {
        force: bool,
    },
    Remove(Vec<i64>),
}

impl Job {
    fn action(&self) -> &'static str {
        match self {
            Job::Drafts { .. } => "drafts",
            Job::Publish { .. } => "publish",
            Job::Update(_) => "update",
            Job::Refresh { .. } => "refresh",
            Job::Remove(_) => "remove",
        }
    }
}

/// How far a session's eBay job is (the `ebay-progress` event).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EbayProgress {
    pub session_id: String,
    pub action: String,
    pub done: usize,
    pub total: usize,
    pub running: bool,
}

pub async fn run(runner: Arc<Runner>, session_id: String, job: Job, cancel: CancellationToken) {
    let _ = runner.db.set_ebay_error(&session_id, None);
    runner.emit_session(&session_id);
    let action = job.action();
    let result = match runner.ebay.client(&runner.settings).await {
        Ok(client) => {
            let mut work = Work {
                runner: runner.clone(),
                session_id: session_id.clone(),
                client,
                cancel,
                progress: EbayProgress {
                    session_id: session_id.clone(),
                    action: action.into(),
                    running: true,
                    ..Default::default()
                },
            };
            match job {
                Job::Drafts { items, condition } => work.send(items, condition, true).await,
                Job::Publish { items, start } => work.publish(items, start).await,
                Job::Update(items) => work.update(items).await,
                Job::Refresh { force } => work.refresh(force).await,
                Job::Remove(items) => work.remove(items).await,
            }
        }
        Err(e) => Err(e),
    };
    match result {
        Ok(()) | Err(ApiError::Cancelled) => {}
        Err(e) => {
            tracing::warn!("eBay {action} of session {session_id} stopped: {e}");
            let _ = runner.db.set_ebay_error(&session_id, Some(&e.to_string()));
        }
    }
    runner.emit_session(&session_id);
}

/// Failures no other card would get past.
fn fatal(e: &ApiError) -> bool {
    matches!(e.failure(), Failure::Auth | Failure::Retry) || matches!(e, ApiError::Cancelled)
}

/// A bulk response entry's failure, if it failed.
fn entry_error(entry: &Value) -> Option<String> {
    let status = entry["statusCode"].as_u64().unwrap_or(200);
    let errors = errors_text(&entry["errors"]);
    if (200..300).contains(&status) && errors.is_none() {
        None
    } else {
        Some(errors.unwrap_or_else(|| format!("HTTP {status}")))
    }
}

/// A bulk response's entries by `key` (`sku`, `offerId`). An entry that doesn't say whose it is (a refusal may
/// not) is the one in its place of those `asked` for, when eBay answered for each.
fn by_key(resp: &Value, key: &str, asked: &[String]) -> HashMap<String, Value> {
    let entries = resp["responses"].as_array().map_or(&[][..], Vec::as_slice);
    let in_place = entries.len() == asked.len();
    entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let whose = match e[key].as_str() {
                Some(k) => k.to_string(),
                None if in_place => asked[i].clone(),
                None => return None,
            };
            Some((whose, e.clone()))
        })
        .collect()
}

/// The offer eBay says the SKU already has ("Offer entity already exists", 25002).
fn existing_offer(entry: &Value) -> Option<String> {
    entry["errors"]
        .as_array()?
        .iter()
        .filter_map(|e| e["parameters"].as_array())
        .flatten()
        .find(|p| p["name"] == "offerId")?["value"]
        .as_str()
        .map(str::to_string)
}

struct Ready {
    item: ItemDetail,
    listing: Listing,
    sku: String,
    price: f64,
    /// The condition it is listed in, if it is ungraded.
    condition: CardCondition,
    /// The listing's fingerprint (`listing::fingerprint`), kept once eBay has taken it.
    sent: String,
    images: Vec<String>,
}

struct Work {
    runner: Arc<Runner>,
    session_id: String,
    client: EbayClient,
    cancel: CancellationToken,
    progress: EbayProgress,
}

impl Work {
    fn item_error(&self, id: i64, error: &str) {
        let _ = self.runner.db.set_ebay_item_error(id, Some(error));
        self.runner.emit_item(id);
    }

    fn advance(&mut self, by: usize) {
        self.progress.done = (self.progress.done + by).min(self.progress.total);
        self.runner.ebay_progress(&self.progress);
    }

    fn start(&mut self, total: usize) {
        self.progress.total = total;
        self.runner.ebay_progress(&self.progress);
    }

    /// The session's cards: those asked for, else every card.
    fn items(&self, ids: Option<&[i64]>) -> Vec<ItemDetail> {
        let summaries = self.runner.db.items(&self.session_id).unwrap_or_default();
        summaries
            .into_iter()
            .filter(|i| ids.is_none_or(|ids| ids.contains(&i.id)))
            .filter_map(|i| self.runner.db.item(i.id).ok())
            .collect()
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, ApiError> {
        self.client.call(method, path, body, &self.cancel).await
    }

    /// Sends eBay the cards' listings at the given prices: an inventory item each, and an offer made or
    /// updated. `condition`: the one ungraded cards are listed in; `None` = each card's own. `counted`: the
    /// cards are the job's progress (not when they are only brought up to date before something else).
    async fn send(
        &mut self,
        items: Vec<DraftItem>,
        condition: Option<CardCondition>,
        counted: bool,
    ) -> Result<(), ApiError> {
        let cfg = self.runner.settings.get().ebay;
        let site = site_of(&cfg.marketplace);
        let prices: HashMap<i64, f64> = items.iter().map(|d| (d.item_id, d.price)).collect();
        let ids: Vec<i64> = items.iter().map(|d| d.item_id).collect();
        let cards = self.items(Some(&ids));
        if counted {
            self.start(cards.len());
        }
        for chunk in cards.chunks(MAX_BATCH) {
            let mut ready = Vec::new();
            for item in chunk {
                if self.cancel.is_cancelled() {
                    return Err(ApiError::Cancelled);
                }
                let price = prices[&item.summary.id];
                if let Some(r) = self.prepare(item, price, &cfg, condition).await? {
                    ready.push(r);
                }
            }
            let entries: Vec<Value> = ready
                .iter()
                .map(|r| {
                    listing::inventory_item(
                        &r.item.summary,
                        &r.listing,
                        &r.sku,
                        &cfg,
                        site,
                        r.condition,
                        &r.images,
                    )
                })
                .collect();
            let stored = self
                .bulk(
                    "sell/inventory/v1/bulk_create_or_replace_inventory_item",
                    json!({"requests": entries}),
                    &ready,
                    "sku",
                    |r| r.sku.clone(),
                )
                .await?;
            let ready: Vec<Ready> = ready
                .into_iter()
                .filter(|r| {
                    let error = stored.get(&r.sku).cloned().flatten();
                    if let Some(e) = &error {
                        self.item_error(r.item.summary.id, e);
                    }
                    stored.contains_key(&r.sku) && error.is_none()
                })
                .collect();
            self.offers(ready, &cfg).await?;
            if counted {
                self.advance(chunk.len());
            }
            self.runner.emit_session(&self.session_id);
        }
        Ok(())
    }

    /// Brings the listings the cards have on eBay up to date: each as it reads now, at the price asked for it.
    async fn update(&mut self, ids: Vec<i64>) -> Result<(), ApiError> {
        let site = site_of(&self.runner.settings.get().ebay.marketplace);
        let items = self
            .items(Some(&ids))
            .iter()
            .filter(|i| on_ebay(&i.summary) && i.ebay_offer_id.is_some())
            .map(|i| DraftItem {
                item_id: i.summary.id,
                // None is refused as a card without a price, as in the dialog.
                price: listing::asking(&i.summary, site).unwrap_or(0.0),
            })
            .collect();
        self.send(items, None, true).await
    }

    /// The card's SKU and pictures, or `None` when it can't be listed on the site sold on (the reason is kept
    /// on the card). `condition`: see `send`.
    async fn prepare(
        &self,
        item: &ItemDetail,
        price: f64,
        cfg: &crate::settings::EbaySettings,
        condition: Option<CardCondition>,
    ) -> Result<Option<Ready>, ApiError> {
        let site = site_of(&cfg.marketplace);
        let id = item.summary.id;
        let status = item.summary.ebay.as_ref().and_then(|e| e.status);
        // An offer belongs to its site: eBay neither moves one nor offers a SKU on two.
        let elsewhere = item
            .summary
            .ebay
            .as_ref()
            .filter(|e| item.ebay_offer_id.is_some() && e.marketplace != site.id);
        if let Some(e) = elsewhere {
            let on = site_of(&e.marketplace).site;
            self.item_error(
                id,
                &format!(
                    "this card is on {on}: remove it there first to list it on {}",
                    site.site
                ),
            );
            return Ok(None);
        }
        if status == Some(EbayStatus::Sold) {
            self.item_error(id, "this card was sold on eBay");
            return Ok(None);
        }
        if item.summary.sold.is_some() {
            self.item_error(id, "this card is marked sold");
            return Ok(None);
        }
        if !(price.is_finite() && price > 0.0) {
            self.item_error(id, "the card needs a price");
            return Ok(None);
        }
        let titles = self.runner.titles(&self.session_id);
        let listing = match listing::plan(&item.summary, &titles) {
            Ok(l) => l,
            Err(why) => {
                self.item_error(id, &why);
                return Ok(None);
            }
        };
        let template = listing::description_template(&item.summary, cfg);
        let described = listing::described(&item.summary, &listing, site.words, template);
        if described.chars().count() > listing::MAX_DESCRIPTION {
            self.item_error(
                id,
                "the description is longer than eBay takes (4000 characters with its markup)",
            );
            return Ok(None);
        }
        let sku = listing::sku_of(item, &self.session_id, site);
        if item.ebay_sku.as_deref() != Some(sku.as_str()) {
            // A label of the seller's, new to this card: eBay would take it for the item it has under that
            // label, and the card's listing would replace another one.
            if sku == item.summary.listing_plan.sku {
                let path = format!("sell/inventory/v1/inventory_item/{sku}");
                match self.call(Method::GET, &path, None).await {
                    Err(e) if e.status() == Some(404) => {}
                    Err(e) if fatal(&e) => return Err(e),
                    Err(e) => {
                        self.item_error(id, &e.to_string());
                        return Ok(None);
                    }
                    Ok(_) => {
                        self.item_error(
                            id,
                            &format!(
                                "eBay already has an item with the label {sku}: give this card another"
                            ),
                        );
                        return Ok(None);
                    }
                }
            }
            let _ = self.runner.db.set_ebay_sku(id, &sku);
        }
        let images = if item.ebay_images.is_empty() {
            match self.upload_images(item).await {
                Ok(urls) => {
                    let _ = self.runner.db.set_ebay_images(id, &urls);
                    urls
                }
                Err(e) if fatal(&e) => return Err(e),
                Err(e) => {
                    self.item_error(id, &format!("pictures not uploaded: {e}"));
                    return Ok(None);
                }
            }
        } else {
            item.ebay_images.clone()
        };
        let price = (price * 100.0).round() / 100.0;
        let condition = condition.unwrap_or_else(|| listing::condition_of(&item.summary));
        let sent = listing::fingerprint(&item.summary, &listing, cfg, site, condition, price);
        Ok(Some(Ready {
            item: item.clone(),
            listing,
            sku,
            price,
            condition,
            sent,
            images,
        }))
    }

    /// The front, and the back when there is one.
    async fn upload_images(&self, item: &ItemDetail) -> Result<Vec<String>, ApiError> {
        let mut urls = Vec::new();
        for side in crate::market::pictures(item) {
            let jpeg = crate::market::read_picture(side).await?;
            urls.push(self.client.upload_image(jpeg, &self.cancel).await?);
        }
        Ok(urls)
    }

    /// A bulk call; per card (by `key`): `None` = stored, else the error. A failure of the whole call fails
    /// every card, unless no card would get past it.
    async fn bulk<T>(
        &self,
        path: &str,
        body: Value,
        cards: &[T],
        key: &str,
        key_of: impl Fn(&T) -> String,
    ) -> Result<HashMap<String, Option<String>>, ApiError> {
        if cards.is_empty() {
            return Ok(HashMap::new());
        }
        let asked: Vec<String> = cards.iter().map(&key_of).collect();
        match self.client.call_bulk(path, &body, &self.cancel).await {
            Ok(resp) => Ok(by_key(&resp, key, &asked)
                .into_iter()
                .map(|(k, entry)| (k, entry_error(&entry)))
                .collect()),
            Err(e) if fatal(&e) => Err(e),
            Err(e) => Ok(asked
                .into_iter()
                .map(|k| (k, Some(e.to_string())))
                .collect()),
        }
    }

    /// Updates the offers cards have; creates the others'.
    async fn offers(
        &self,
        ready: Vec<Ready>,
        cfg: &crate::settings::EbaySettings,
    ) -> Result<(), ApiError> {
        let site = site_of(&cfg.marketplace);
        let mut new = Vec::new();
        for r in ready {
            match r.item.ebay_offer_id.clone() {
                Some(offer_id) => {
                    if !self.update_offer(&r, &offer_id, cfg).await? {
                        new.push(r);
                    }
                }
                None => new.push(r),
            }
        }
        if new.is_empty() {
            return Ok(());
        }
        let offers: Vec<Value> = new
            .iter()
            .map(|r| listing::offer(&r.item.summary, &r.listing, &r.sku, cfg, site, r.price))
            .collect();
        let resp = match self
            .client
            .call_bulk(
                "sell/inventory/v1/bulk_create_offer",
                &json!({"requests": offers}),
                &self.cancel,
            )
            .await
        {
            Ok(resp) => resp,
            Err(e) if fatal(&e) => return Err(e),
            Err(e) => {
                for r in &new {
                    self.item_error(r.item.summary.id, &e.to_string());
                }
                return Ok(());
            }
        };
        let skus: Vec<String> = new.iter().map(|r| r.sku.clone()).collect();
        let entries = by_key(&resp, "sku", &skus);
        for r in &new {
            let id = r.item.summary.id;
            let Some(entry) = entries.get(&r.sku) else {
                self.item_error(id, "eBay didn't answer for this card");
                continue;
            };
            match (entry_error(entry), entry["offerId"].as_str()) {
                (None, Some(offer_id)) => self.offered(r, offer_id, site),
                (error, _) => match existing_offer(entry) {
                    Some(offer_id) => {
                        self.update_offer(r, &offer_id, cfg).await?;
                    }
                    None => {
                        self.item_error(id, &error.unwrap_or_else(|| "no offer was created".into()))
                    }
                },
            }
        }
        Ok(())
    }

    /// eBay has the card's listing as `r` says, under this offer: what it was sent is kept, the price asked
    /// is the offer's now, and an ungraded card keeps the condition it was listed in.
    fn offered(&self, r: &Ready, offer_id: &str, site: &Site) {
        let id = r.item.summary.id;
        let db = &self.runner.db;
        let _ = db.set_ebay_offer(id, offer_id, r.price, site);
        let mut plan = r.item.summary.listing_plan.clone();
        plan.price = None;
        plan.currency.clear();
        if r.listing.graded.is_none() {
            plan.condition = r.condition.as_str().into();
        }
        let _ = db.set_ebay_plan(id, &plan, Some(&r.sent));
        self.runner.emit_item(id);
    }

    /// Replaces an offer with the card's current one. `false`: eBay no longer has it.
    async fn update_offer(
        &self,
        r: &Ready,
        offer_id: &str,
        cfg: &crate::settings::EbaySettings,
    ) -> Result<bool, ApiError> {
        let id = r.item.summary.id;
        let site = site_of(&cfg.marketplace);
        let mut body = listing::offer(&r.item.summary, &r.listing, &r.sku, cfg, site, r.price);
        // The update replaces the offer: a scheduled listing is given its start again.
        if let Some(start) = start_ahead(&r.item.summary) {
            body["listingStartDate"] = json!(listing::start_date(start));
        }
        match self
            .call(
                Method::PUT,
                &format!("sell/inventory/v1/offer/{offer_id}"),
                Some(&body),
            )
            .await
        {
            Ok(_) => {
                self.offered(r, offer_id, site);
                Ok(true)
            }
            Err(e) if e.status() == Some(404) => Ok(false),
            Err(e) if fatal(&e) => Err(e),
            Err(e) => {
                self.item_error(id, &e.to_string());
                Ok(true)
            }
        }
    }

    /// Sets when the offer's listing starts (`None`: when it is published), on eBay and on the card. `false`:
    /// it wasn't set, and why is on the card.
    async fn set_start(
        &self,
        id: i64,
        offer_id: &str,
        start: Option<DateTime<Utc>>,
    ) -> Result<bool, ApiError> {
        if start.is_some_and(|s| s <= Utc::now() + START_MARGIN) {
            self.item_error(
                id,
                "the start time came before this card's turn: publish it again with a later one",
            );
            return Ok(false);
        }
        let path = format!("sell/inventory/v1/offer/{offer_id}");
        let changed = async {
            let offer = self.call(Method::GET, &path, None).await?;
            let update = listing::starting_at(offer, start);
            self.call(Method::PUT, &path, Some(&update)).await
        };
        match changed.await {
            Ok(_) => {
                let start = start.map(kept);
                let _ = self.runner.db.set_ebay_start(id, start.as_deref());
                Ok(true)
            }
            Err(e) if fatal(&e) => Err(e),
            Err(e) => {
                self.item_error(id, &e.to_string());
                Ok(false)
            }
        }
    }

    async fn publish(
        &mut self,
        ids: Option<Vec<i64>>,
        start: Option<DateTime<Utc>>,
    ) -> Result<(), ApiError> {
        // A listing changed here since it was prepared goes to eBay as it reads now before it goes live; one
        // eBay doesn't take so stays unpublished, with why.
        let cfg = self.runner.settings.get().ebay;
        let titles = self.runner.titles(&self.session_id);
        let stale: Vec<DraftItem> = self
            .items(ids.as_deref())
            .iter()
            .filter(|i| i.summary.ebay.as_ref().and_then(|e| e.status) == Some(EbayStatus::Draft))
            .filter(|i| listing::changed(&i.summary, &titles, &cfg))
            .map(|i| DraftItem {
                item_id: i.summary.id,
                price: listing::asking(&i.summary, site_of(&cfg.marketplace)).unwrap_or(0.0),
            })
            .collect();
        let updated: Vec<i64> = stale.iter().map(|d| d.item_id).collect();
        if !stale.is_empty() {
            self.send(stale, None, false).await?;
        }
        let cards: Vec<ItemDetail> = self
            .items(ids.as_deref())
            .into_iter()
            .filter(|i| {
                let refused = i.summary.ebay.as_ref().is_some_and(|e| e.error.is_some());
                !(refused && updated.contains(&i.summary.id))
            })
            .collect();
        // A card's offer, and whether it carries a start (of an earlier try at scheduling it).
        let offers = |status: EbayStatus| -> Vec<(i64, String, bool)> {
            cards
                .iter()
                .filter(|i| i.summary.ebay.as_ref().and_then(|e| e.status) == Some(status))
                .filter_map(|i| {
                    let starts = i.summary.ebay.as_ref()?.starts_at.is_some();
                    Some((i.summary.id, i.ebay_offer_id.clone()?, starts))
                })
                .collect()
        };
        let drafts = offers(EbayStatus::Draft);
        // Only cards asked for by name are moved: publishing a session's listings leaves its scheduled ones.
        let moved = match (start, &ids) {
            (Some(_), Some(_)) => offers(EbayStatus::Scheduled),
            _ => Vec::new(),
        };
        self.start(drafts.len() + moved.len());
        for (id, offer, _) in &moved {
            if self.set_start(*id, offer, start).await? {
                let _ = self.runner.db.set_ebay_item_error(*id, None);
                self.runner.emit_item(*id);
            }
            self.advance(1);
        }
        for all in drafts.chunks(MAX_BATCH) {
            // The start goes onto each offer before it is published, and an older one comes off.
            let mut chunk = Vec::new();
            for (id, offer, starts) in all {
                if (start.is_none() && !starts) || self.set_start(*id, offer, start).await? {
                    chunk.push((*id, offer.clone()));
                }
            }
            if chunk.is_empty() {
                self.advance(all.len());
                continue;
            }
            let chunk = &chunk[..];
            let requests: Vec<Value> = chunk
                .iter()
                .map(|(_, offer)| json!({"offerId": offer}))
                .collect();
            let entries: HashMap<String, Value> = match self
                .client
                .call_bulk(
                    "sell/inventory/v1/bulk_publish_offer",
                    &json!({"requests": requests}),
                    &self.cancel,
                )
                .await
            {
                Ok(resp) => {
                    let offers: Vec<String> = chunk.iter().map(|(_, o)| o.clone()).collect();
                    by_key(&resp, "offerId", &offers)
                }
                Err(e) if fatal(&e) => return Err(e),
                Err(e) => {
                    for (id, _) in chunk {
                        self.item_error(*id, &e.to_string());
                    }
                    self.advance(all.len());
                    continue;
                }
            };
            for (id, offer) in chunk {
                let Some(entry) = entries.get(offer) else {
                    self.item_error(*id, "eBay didn't answer for this card");
                    continue;
                };
                match entry_error(entry) {
                    None => {
                        let status = match start {
                            Some(_) => EbayStatus::Scheduled,
                            None => EbayStatus::Listed,
                        };
                        let _ = self.runner.db.set_ebay_status(
                            *id,
                            status,
                            entry["listingId"].as_str(),
                        );
                        self.runner.emit_item(*id);
                    }
                    Some(e) => self.item_error(*id, &e),
                }
            }
            self.advance(all.len());
            self.runner.emit_session(&self.session_id);
        }
        Ok(())
    }

    async fn refresh(&mut self, force: bool) -> Result<(), ApiError> {
        let session = self
            .runner
            .db
            .session(&self.session_id)
            .map_err(|e| ApiError::Decode(e.to_string()))?;
        let recent = session
            .ebay_checked_at
            .as_deref()
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
            .is_some_and(|t| chrono::Utc::now().signed_duration_since(t) < REFRESH_EVERY);
        if recent && !force {
            return Ok(());
        }
        let tracked: Vec<ItemDetail> = self
            .items(None)
            .into_iter()
            .filter(|i| {
                i.ebay_offer_id.is_some()
                    && matches!(
                        i.summary.ebay.as_ref().and_then(|e| e.status),
                        Some(EbayStatus::Draft | EbayStatus::Scheduled | EbayStatus::Listed)
                    )
            })
            .collect();
        self.start(tracked.len());
        for item in tracked {
            let id = item.summary.id;
            let offer_id = item.ebay_offer_id.clone().unwrap_or_default();
            let was = item.summary.ebay.as_ref().and_then(|e| e.status);
            match self
                .call(
                    Method::GET,
                    &format!("sell/inventory/v1/offer/{offer_id}"),
                    None,
                )
                .await
            {
                Ok(offer) => {
                    // The start eBay has of the offer, else the one it was last given here.
                    let theirs = offer["listingStartDate"].as_str().and_then(time);
                    let ours = item
                        .summary
                        .ebay
                        .as_ref()
                        .and_then(|e| e.starts_at.as_deref());
                    let start = theirs.or_else(|| ours.and_then(time));
                    let status = status_of(&offer, was, start, Utc::now());
                    let listing_id = offer["listing"]["listingId"].as_str();
                    let _ = self.runner.db.set_ebay_status(id, status, listing_id);
                    if let Some(theirs) = theirs {
                        if matches!(status, EbayStatus::Draft | EbayStatus::Scheduled) {
                            let _ = self.runner.db.set_ebay_start(id, Some(&kept(theirs)));
                        }
                    }
                }
                Err(e) if e.status() == Some(404) => {
                    let _ = self.runner.db.clear_ebay(id);
                    let _ = self
                        .runner
                        .db
                        .set_ebay_item_error(id, Some("the offer was deleted on eBay"));
                }
                Err(e) if fatal(&e) => return Err(e),
                Err(e) => {
                    let _ = self.runner.db.set_ebay_item_error(id, Some(&e.to_string()));
                }
            }
            self.runner.emit_item(id);
            self.advance(1);
        }
        let _ = self.runner.db.set_ebay_checked(&self.session_id);
        Ok(())
    }

    async fn remove(&mut self, ids: Vec<i64>) -> Result<(), ApiError> {
        let cards = self.items(Some(&ids));
        self.start(cards.len());
        for item in cards {
            let id = item.summary.id;
            if item.summary.ebay.as_ref().and_then(|e| e.status) == Some(EbayStatus::Sold) {
                self.item_error(id, "a sold card stays on eBay");
                self.advance(1);
                continue;
            }
            let mut deletes = Vec::new();
            deletes.extend(
                item.ebay_offer_id
                    .map(|o| format!("sell/inventory/v1/offer/{o}")),
            );
            deletes.extend(
                item.ebay_sku
                    .map(|s| format!("sell/inventory/v1/inventory_item/{s}")),
            );
            let mut error = None;
            for path in deletes {
                match self.call(Method::DELETE, &path, None).await {
                    Ok(_) => {}
                    Err(e) if e.status() == Some(404) => {}
                    Err(e) if fatal(&e) => return Err(e),
                    Err(e) => {
                        error = Some(e.to_string());
                        break;
                    }
                }
            }
            match error {
                Some(e) => self.item_error(id, &e),
                None => {
                    self.forget(&item.summary);
                    self.runner.emit_item(id);
                }
            }
            self.advance(1);
        }
        self.runner.emit_session(&self.session_id);
        Ok(())
    }

    /// The card is no longer on eBay. The price it was offered at stays the one asked for it, so preparing it
    /// again starts where it was.
    fn forget(&self, item: &ItemSummary) {
        let db = &self.runner.db;
        let offered = item
            .ebay
            .as_ref()
            .and_then(|e| Some((e.price?, &e.currency)));
        if let (None, Some((price, currency))) = (item.listing_plan.price, offered) {
            let plan = ListingPlan {
                price: Some(price),
                currency: currency.clone(),
                ..item.listing_plan.clone()
            };
            let _ = db.set_ebay_plan(item.id, &plan, None);
        }
        let _ = db.clear_ebay(item.id);
    }
}

/// The card has a listing on eBay: unpublished, waiting for its start, or live.
fn on_ebay(item: &ItemSummary) -> bool {
    matches!(
        item.ebay.as_ref().and_then(|e| e.status),
        Some(EbayStatus::Draft | EbayStatus::Scheduled | EbayStatus::Listed)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_entries_report_their_own_errors() {
        assert_eq!(entry_error(&json!({"statusCode": 200, "sku": "a"})), None);
        assert_eq!(
            entry_error(
                &json!({"statusCode": 400, "errors": [{"errorId": 25005, "message": "Invalid category."}]})
            ),
            Some("Invalid category. (25005)".into())
        );
        assert_eq!(
            entry_error(&json!({"statusCode": 500})),
            Some("HTTP 500".into())
        );
        let exists = json!({"statusCode": 400, "errors": [{"errorId": 25002, "message": "Offer entity already exists",
            "parameters": [{"name": "offerId", "value": "9"}]}]});
        assert_eq!(existing_offer(&exists).as_deref(), Some("9"));
    }

    #[test]
    fn a_scheduled_listing_waits_for_its_start() {
        let now = time("2026-12-15T10:00:00Z").unwrap();
        let at = |text: &str| time(text);
        let offer = |status: &str, state: Option<&str>| {
            let mut offer = json!({"status": status});
            if let Some(state) = state {
                offer["listing"] = json!({"listingId": "1100", "listingStatus": state});
            }
            offer
        };
        let scheduled = Some(EbayStatus::Scheduled);
        let tomorrow = at("2026-12-16T10:00:00Z");
        // Until its start, whatever eBay calls a listing that waits.
        for state in [Some("ACTIVE"), Some("NOT_LISTED"), Some("INACTIVE"), None] {
            assert_eq!(
                status_of(&offer("PUBLISHED", state), scheduled, tomorrow, now),
                EbayStatus::Scheduled,
                "{state:?}"
            );
        }
        assert_eq!(
            status_of(&offer("UNPUBLISHED", None), scheduled, tomorrow, now),
            EbayStatus::Scheduled
        );
        // Ended and sold are said outright.
        assert_eq!(
            status_of(&offer("PUBLISHED", Some("ENDED")), scheduled, tomorrow, now),
            EbayStatus::Ended
        );
        let mut sold = offer("PUBLISHED", Some("ACTIVE"));
        sold["listing"]["soldQuantity"] = json!(1);
        assert_eq!(status_of(&sold, scheduled, tomorrow, now), EbayStatus::Sold);
        // The start came: live once eBay says so, and a day is given to one that starts late.
        let an_hour_ago = at("2026-12-15T09:00:00Z");
        assert_eq!(
            status_of(
                &offer("PUBLISHED", Some("ACTIVE")),
                scheduled,
                an_hour_ago,
                now
            ),
            EbayStatus::Listed
        );
        assert_eq!(
            status_of(
                &offer("PUBLISHED", Some("NOT_LISTED")),
                scheduled,
                an_hour_ago,
                now
            ),
            EbayStatus::Scheduled
        );
        let two_days_ago = at("2026-12-13T10:00:00Z");
        assert_eq!(
            status_of(
                &offer("PUBLISHED", Some("NOT_LISTED")),
                scheduled,
                two_days_ago,
                now
            ),
            EbayStatus::Ended
        );
        assert_eq!(
            status_of(&offer("UNPUBLISHED", None), scheduled, two_days_ago, now),
            EbayStatus::Ended,
            "withdrawn"
        );
        // A card the app took for a draft, published with a start to come (the answer got lost).
        let draft = Some(EbayStatus::Draft);
        assert_eq!(
            status_of(&offer("PUBLISHED", Some("ACTIVE")), draft, tomorrow, now),
            EbayStatus::Scheduled
        );
        // A draft whose offer kept the start of a try that eBay refused is still a draft.
        assert_eq!(
            status_of(&offer("UNPUBLISHED", None), draft, tomorrow, now),
            EbayStatus::Draft
        );
        // Without a start, as before; a listing that went live late isn't taken back for ending in its first day.
        let listed = Some(EbayStatus::Listed);
        assert_eq!(
            status_of(&offer("PUBLISHED", Some("ACTIVE")), draft, None, now),
            EbayStatus::Listed
        );
        assert_eq!(
            status_of(
                &offer("PUBLISHED", Some("INACTIVE")),
                listed,
                an_hour_ago,
                now
            ),
            EbayStatus::Ended
        );
        assert_eq!(
            status_of(&offer("UNPUBLISHED", None), listed, None, now),
            EbayStatus::Ended
        );
        assert_eq!(
            status_of(&offer("UNPUBLISHED", None), draft, None, now),
            EbayStatus::Draft
        );
    }

    #[test]
    fn a_start_is_a_time_ebay_can_schedule() {
        let now = time("2026-12-15T10:00:00Z").unwrap();
        // Read with its offset, kept in UTC.
        assert_eq!(
            start_of("2026-12-18T10:00:00+01:00", now).map(kept),
            Ok("2026-12-18T09:00:00.000Z".into())
        );
        assert_eq!(
            start_of(" 2026-12-15T10:05:00Z ", now).map(listing::start_date),
            Ok("2026-12-15T10:05:00Z".into())
        );
        assert!(start_of("2026-12-15T10:04:59Z", now).is_err(), "too soon");
        assert!(start_of("2026-12-14T10:00:00Z", now).is_err(), "past");
        assert!(start_of("2027-01-05T10:00:00Z", now).is_ok(), "3 weeks");
        assert!(start_of("2027-01-05T10:00:01Z", now).is_err(), "too far");
        assert!(start_of("2026-12-18 10:00", now).is_err(), "no offset");
        assert!(start_of("tomorrow", now).is_err());
    }

    #[test]
    fn an_entry_without_its_key_is_the_one_asked_for_in_its_place() {
        let asked = ["7".to_string(), "8".to_string()];
        let refused = json!({"responses": [
            {"statusCode": 400, "errors": [{"errorId": 25002, "message": "Herstellungsjahr enthält einen ungültigen Wert."}]},
            {"statusCode": 200, "offerId": "8", "listingId": "1100"},
        ]});
        let entries = by_key(&refused, "offerId", &asked);
        assert_eq!(
            entry_error(&entries["7"]).as_deref(),
            Some("Herstellungsjahr enthält einen ungültigen Wert. (25002)")
        );
        assert_eq!(entry_error(&entries["8"]), None);
        // Fewer answers than cards: nothing says whose the nameless one is.
        let short = json!({"responses": [{"statusCode": 400}]});
        assert!(by_key(&short, "offerId", &asked).is_empty());
        assert!(by_key(&json!({}), "offerId", &asked).is_empty());
    }
}
