use std::cell::RefCell;

use serde_json::Value;

use super::*;
use crate::model::*;

/// A computer with Cardloader on it: the app's data folder, its settings file, and a folder of the user's own
/// pictures.
struct Computer {
    root: tempfile::TempDir,
}

impl Computer {
    fn new() -> Self {
        let computer = Computer {
            root: tempfile::tempdir().unwrap(),
        };
        fs::create_dir_all(computer.data()).unwrap();
        fs::create_dir_all(computer.pictures()).unwrap();
        computer
    }

    fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }

    fn settings_file(&self) -> PathBuf {
        self.root.path().join("config").join("settings.json")
    }

    fn pictures(&self) -> PathBuf {
        self.root.path().join("pictures")
    }

    fn db(&self) -> Db {
        Db::open(&self.data().join(DATABASE)).unwrap()
    }

    /// The same database, for what `Db` has no call for.
    fn sql(&self) -> Connection {
        Connection::open(self.data().join(DATABASE)).unwrap()
    }

    /// The app starts: what `lib.rs` does before it opens the database.
    fn start(&self) -> bool {
        finish(&self.data(), &self.settings_file()).unwrap()
    }

    /// One of the app's own files.
    fn own(&self, under: &str, text: &str) -> String {
        write_file(&self.data().join(under), text)
    }

    /// One of the user's.
    fn picture(&self, name: &str, text: &str) -> String {
        write_file(&self.pictures().join(name), text)
    }

    fn settings(&self) -> Settings {
        serde_json::from_str(&fs::read_to_string(self.settings_file()).unwrap()).unwrap()
    }

    /// Nothing waits to be put in place, and nothing half read lies around.
    fn nothing_staged(&self) -> bool {
        !self.data().join(STAGED).exists() && !self.data().join(STAGING).exists()
    }
}

fn write_file(path: &Path, text: &str) -> String {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn read_file(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn quiet(_: Progress) {}

const TOKEN: &str = "ximilar-token-of-the-first-computer";

/// What the user set on the first computer.
fn settings() -> Settings {
    Settings {
        language: "de".into(),
        setup_done: true,
        card_columns: Some(vec!["set".into(), "location".into()]),
        card_views: vec![SavedView {
            id: "v1".into(),
            name: "Box 1 for sale".into(),
            query: CardQuery {
                stock: "in_stock".into(),
                collection_id: Some(1),
                location_id: Some(1),
                ..Default::default()
            },
            layout: "listings".into(),
        }],
        fallback_token: Some(TOKEN.into()),
        fallback_secrets: BTreeMap::from([("ebay-cert-id".to_string(), "ebay-secret".to_string())]),
        ..Settings::default()
    }
}

/// A session of two cards with everything a backup has to carry: a card read from the user's folder (front and
/// back), one a scanner made (its scan is the app's own), their thumbnails and previews, grading pictures,
/// crops in the app's folder and in the user's, a deleted card's files, a box, a collection and a sale.
fn fill(computer: &Computer) -> (Session, i64, i64) {
    let db = computer.db();
    let shelf = db
        .create_group(GroupKind::Location, "Box 1", "amber")
        .unwrap();
    let for_sale = db
        .create_group(GroupKind::Collection, "For sale", "green")
        .unwrap();
    let session = db
        .create_session(&NewSession {
            name: "Saturday's scans".into(),
            source_kind: SourceKind::Folder,
            source_ref: computer.pictures().to_string_lossy().into_owned(),
            id_mode: IdMode::Tcg,
            options: SessionOptions {
                location_id: Some(shelf.id),
                collection_id: Some(for_sale.id),
                ..SessionOptions::default()
            },
        })
        .unwrap();
    let own =
        |name: &str, text: &str| computer.own(&format!("sessions/{}/{name}", session.id), text);
    let card = |front: &str, back: Option<&str>, n: u32, name: &str, price: f64| {
        let id = db
            .insert_item(
                &session.id,
                front,
                back,
                &ItemImages {
                    thumb: Some(own(&format!("thumbs/{n}_thumb.jpg"), &format!("thumb {n}"))),
                    preview: Some(own(&format!("thumbs/{n}.jpg"), &format!("preview {n}"))),
                    back_preview: back
                        .map(|_| own(&format!("thumbs/{n}_back.jpg"), "back preview")),
                    error: None,
                },
                None,
            )
            .unwrap();
        db.claim_next(&session.id).unwrap();
        let fields = CardFields {
            name: name.into(),
            set_name: "Base Set".into(),
            ..Default::default()
        };
        db.save_recognition(
            id,
            "tcg",
            &fields,
            Some("high"),
            Some(0.2),
            Some(price),
            None,
            &serde_json::json!({"records": [{"_id": "front"}]}),
            1,
            ItemStatus::Done,
        )
        .unwrap();
        id
    };
    let pikachu = card(
        &computer.picture("pikachu.jpg", "front of pikachu"),
        Some(&computer.picture("pikachu_back.jpg", "back of pikachu")),
        1,
        "Pikachu",
        4.0,
    );
    let charizard = card(
        &own("scans/scan_0001.jpg", "a scan of charizard"),
        None,
        2,
        "Charizard",
        300.0,
    );
    db.mark_sold(
        &[charizard],
        &SaleInput {
            price: Some(280.0),
            currency: "EUR".into(),
            via: "Card show".into(),
            at: Some("2026-12-01T12:00:00.000Z".into()),
            to_pick: true,
        },
    )
    .unwrap();
    let sql = computer.sql();
    let list = |paths: &[String]| serde_json::to_string(paths).unwrap();
    sql.execute(
        "UPDATE items SET grading_images = ?2 WHERE id = ?1",
        params![pikachu, list(&[own("grading/1_front.png", "corners")])],
    )
    .unwrap();
    sql.execute(
        "UPDATE items SET crop_images = ?2 WHERE id = ?1",
        params![
            charizard,
            list(&[
                own("crops/scan_0001.jpg", "the crop"),
                computer.picture("crops/charizard.jpg", "a crop in the user's folder"),
            ])
        ],
    )
    .unwrap();
    for gone in [
        own("scans/scan_0002.jpg", "a deleted card's scan"),
        computer.picture("deleted.jpg", "a deleted card"),
    ] {
        sql.execute(
            "INSERT INTO removed_files (session_id, path) VALUES (?1, ?2)",
            params![session.id, gone],
        )
        .unwrap();
    }
    (session, pikachu, charizard)
}

/// A card without what belongs to the computer it is on: its paths.
fn portable(card: &ItemDetail) -> Value {
    let mut json = serde_json::to_value(card).unwrap();
    let fields = json.as_object_mut().unwrap();
    for path in [
        "frontPath",
        "backPath",
        "thumbPath",
        "previewPath",
        "backPreviewPath",
        "gradingImages",
        "cropImages",
    ] {
        fields.remove(path);
    }
    json
}

fn backed_up(computer: &Computer, to: &Path, originals: bool) -> BackupInfo {
    export(
        &computer.db(),
        &settings(),
        &computer.data(),
        to,
        originals,
        &quiet,
    )
    .unwrap()
}

/// A backup's entries, to take apart and put together otherwise.
fn entries(archive: &Path) -> Vec<(String, Vec<u8>)> {
    let mut zip = ZipArchive::new(File::open(archive).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            (entry.name().to_string(), bytes)
        })
        .collect()
}

fn archive(to: &Path, entries: &[(String, Vec<u8>)]) {
    let mut zip = ZipWriter::new(File::create(to).unwrap());
    for (name, bytes) in entries {
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file(name.as_str(), stored).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// The backup at `from` with one entry another (or gone, or new).
fn with_entry(from: &Path, to: &Path, name: &str, bytes: Option<Vec<u8>>) {
    let mut all: Vec<_> = entries(from)
        .into_iter()
        .filter(|(n, _)| n != name)
        .collect();
    if let Some(bytes) = bytes {
        all.push((name.to_string(), bytes));
    }
    archive(to, &all);
}

fn with_manifest(from: &Path, to: &Path, change: impl FnOnce(&mut Manifest)) {
    let (_, bytes) = entries(from)
        .into_iter()
        .find(|(n, _)| n == MANIFEST)
        .unwrap();
    let mut manifest: Manifest = serde_json::from_slice(&bytes).unwrap();
    change(&mut manifest);
    with_entry(
        from,
        to,
        MANIFEST,
        Some(serde_json::to_vec(&manifest).unwrap()),
    );
}

#[test]
fn a_backup_moves_everything_to_another_computer() {
    let shelf = tempfile::tempdir().unwrap();
    let file = shelf.path().join("cardloader-backup.zip");
    let first = Computer::new();
    let (session, pikachu, charizard) = fill(&first);
    let before: Vec<Value> = [pikachu, charizard]
        .iter()
        .map(|&id| portable(&first.db().item(id).unwrap()))
        .collect();
    let steps = RefCell::new(Vec::new());
    let made = export(&first.db(), &settings(), &first.data(), &file, true, &|p| {
        steps.borrow_mut().push(p)
    })
    .unwrap();
    assert_eq!(
        (made.sessions, made.cards, made.files, made.originals),
        (1, 2, 9, 2),
        "9 of the app's own files, and the user's front and back of one card"
    );
    assert_eq!(made.bytes, fs::metadata(&file).unwrap().len());
    assert_eq!(made.app_version, env!("CARGO_PKG_VERSION"));
    let steps = steps.into_inner();
    assert!(steps.windows(2).all(|w| w[0].done < w[1].done));
    let last = steps.last().unwrap();
    assert_eq!((last.done, last.total), (14, 14));
    assert_eq!(inspect(&file).unwrap(), made);
    assert!(!first.data().join(EXPORTING).exists());
    // The first computer is gone: nothing of it can be read any more.
    drop(first);

    // The other computer has cards of its own, and its own token.
    let second = Computer::new();
    let old = second
        .db()
        .create_session(&NewSession {
            name: "What was here".into(),
            source_kind: SourceKind::Folder,
            source_ref: "/tmp/cards".into(),
            id_mode: IdMode::Auto,
            options: SessionOptions::default(),
        })
        .unwrap();
    let old_file = second.own(&format!("sessions/{}/thumbs/1_thumb.jpg", old.id), "old");
    let here = Settings {
        language: "fr".into(),
        fallback_token: Some("the-second-computers-token".into()),
        ..Settings::default()
    };
    let staged = stage(&file, &second.data(), &here, &quiet).unwrap();
    assert_eq!(staged, made);
    // Until the app starts again, what is here is as it was.
    assert_eq!(second.db().sessions().unwrap()[0].name, "What was here");
    assert_eq!(read_file(&old_file), "old");

    assert!(second.start());
    assert!(!second.start(), "once");
    assert!(second.nothing_staged());
    let db = second.db();
    let sessions = db.sessions().unwrap();
    assert_eq!(sessions.len(), 1, "what was here is replaced");
    assert_eq!(
        (&*sessions[0].id, &*sessions[0].name),
        (&*session.id, "Saturday's scans")
    );
    assert!(!Path::new(&old_file).exists());
    assert!(!second.data().join(SESSIONS).join(&old.id).exists());

    // The cards are the same cards.
    let after: Vec<Value> = [pikachu, charizard]
        .iter()
        .map(|&id| portable(&db.item(id).unwrap()))
        .collect();
    assert_eq!(after, before);
    let card = db.item(pikachu).unwrap();
    assert_eq!(
        (&*card.summary.location, &*card.summary.collection),
        ("Box 1", "For sale")
    );
    let sold = db.item(charizard).unwrap().summary.sold.unwrap();
    assert_eq!(
        (sold.price, &*sold.currency, &*sold.via),
        (Some(280.0), "EUR", "Card show")
    );
    let inventory = db.inventory().unwrap();
    assert_eq!(
        (
            &*inventory.collections[0].color,
            &*inventory.locations[0].color,
            inventory.to_pick
        ),
        ("green", "amber", 1)
    );

    // Their files are on this computer, and the cards say where.
    // Part by part: a restored path is written the way this system writes paths.
    let in_session = |under: &str| {
        let mut path = second.data().join(SESSIONS).join(&session.id);
        path.extend(under.split('/'));
        path.to_string_lossy().into_owned()
    };
    let s = &card.summary;
    assert_eq!(
        s.thumb_path.as_deref(),
        Some(&*in_session("thumbs/1_thumb.jpg"))
    );
    assert_eq!(read_file(s.thumb_path.as_deref().unwrap()), "thumb 1");
    assert_eq!(
        read_file(card.preview_path.as_deref().unwrap()),
        "preview 1"
    );
    assert_eq!(
        read_file(card.back_preview_path.as_deref().unwrap()),
        "back preview"
    );
    assert_eq!(card.grading_images, [in_session("grading/1_front.png")]);
    assert_eq!(read_file(&card.grading_images[0]), "corners");
    // The user's own pictures are not where they were: they came into the session's folder.
    assert_eq!(s.front_path, in_session("originals/000001_pikachu.jpg"));
    assert_eq!(read_file(&s.front_path), "front of pikachu");
    assert_eq!(
        s.back_path.as_deref(),
        Some(&*in_session("originals/000002_pikachu_back.jpg"))
    );
    assert_eq!(
        read_file(s.back_path.as_deref().unwrap()),
        "back of pikachu"
    );
    let scanned = db.item(charizard).unwrap();
    assert_eq!(
        scanned.summary.front_path,
        in_session("scans/scan_0001.jpg")
    );
    assert_eq!(
        read_file(&scanned.summary.front_path),
        "a scan of charizard"
    );
    // A crop in the app's folder moved with it; one in a folder of the user's is still named as it was.
    assert_eq!(scanned.crop_images[0], in_session("crops/scan_0001.jpg"));
    assert_eq!(read_file(&scanned.crop_images[0]), "the crop");
    assert!(scanned.crop_images[1].ends_with("charizard.jpg"));
    assert!(!Path::new(&scanned.crop_images[1]).exists());
    // A deleted card's files stay deleted, wherever they are now.
    let known = db.known_paths(&session.id).unwrap();
    assert!(
        known.contains(&in_session("scans/scan_0002.jpg")),
        "{known:?}"
    );
    assert!(known.iter().any(|p| p.ends_with("deleted.jpg")));

    // The settings came too, without the first computer's secrets and with this one's.
    let now = second.settings();
    assert_eq!((&*now.language, now.setup_done), ("de", true));
    assert_eq!(now.card_views, settings().card_views);
    assert_eq!(now.card_columns, settings().card_columns);
    assert_eq!(
        now.fallback_token.as_deref(),
        Some("the-second-computers-token")
    );
    assert!(now.fallback_secrets.is_empty());
}

#[test]
fn a_backup_comes_back_on_the_computer_it_was_made_on() {
    let computer = Computer::new();
    let (session, pikachu, charizard) = fill(&computer);
    let file = computer.root.path().join("backup.zip");
    let before = computer.db().item(pikachu).unwrap();
    let made = backed_up(&computer, &file, true);

    // Since then: a card deleted, a collection renamed, a thumbnail lost, another session.
    let db = computer.db();
    db.delete_items(&session.id, &[charizard]).unwrap();
    let for_sale = db
        .find_group(GroupKind::Collection, "For sale")
        .unwrap()
        .unwrap();
    db.edit_group(GroupKind::Collection, for_sale, "Sold out", "red")
        .unwrap();
    fs::remove_file(before.summary.thumb_path.as_deref().unwrap()).unwrap();
    db.create_session(&NewSession {
        name: "Later".into(),
        source_kind: SourceKind::Folder,
        source_ref: "/tmp/cards".into(),
        id_mode: IdMode::Auto,
        options: SessionOptions::default(),
    })
    .unwrap();
    drop(db);

    assert_eq!(
        stage(&file, &computer.data(), &settings(), &quiet).unwrap(),
        made
    );
    assert!(computer.start());
    let db = computer.db();
    assert_eq!(db.sessions().unwrap().len(), 1);
    assert_eq!(db.items(&session.id).unwrap().len(), 2);
    let after = db.item(pikachu).unwrap();
    // Nothing had to move: every path is the one it was, also the user's own pictures, which are still there.
    assert_eq!(
        serde_json::to_value(&after).unwrap(),
        serde_json::to_value(&before).unwrap()
    );
    assert_eq!(after.summary.collection, "For sale");
    assert_eq!(
        read_file(after.summary.thumb_path.as_deref().unwrap()),
        "thumb 1"
    );
    assert!(
        !computer
            .data()
            .join(SESSIONS)
            .join(&session.id)
            .join("originals")
            .exists(),
        "a picture that is where the card says isn't copied"
    );
    // The settings file's own secrets are this computer's, so they stay.
    assert_eq!(computer.settings().fallback_token.as_deref(), Some(TOKEN));
}

#[test]
fn the_users_pictures_are_only_in_a_backup_that_asks_for_them() {
    let first = Computer::new();
    let (_, pikachu, charizard) = fill(&first);
    let file = first.root.path().join("backup.zip");
    let made = backed_up(&first, &file, false);
    assert_eq!((made.files, made.originals), (9, 0));
    assert!(entries(&file)
        .iter()
        .all(|(name, _)| !name.starts_with(ORIGINALS)));
    let was = first.db().item(pikachu).unwrap().summary.front_path;

    let second = Computer::new();
    fs::remove_dir_all(first.pictures()).unwrap();
    stage(&file, &second.data(), &Settings::default(), &quiet).unwrap();
    assert!(second.start());
    let db = second.db();
    // The card still says where its picture was; what the app made of it is here.
    let card = db.item(pikachu).unwrap();
    assert_eq!(card.summary.front_path, was);
    assert_eq!(
        read_file(card.preview_path.as_deref().unwrap()),
        "preview 1"
    );
    // A scanner's scan is the app's own file: always in.
    assert_eq!(
        read_file(&db.item(charizard).unwrap().summary.front_path),
        "a scan of charizard"
    );
}

#[test]
fn secrets_stay_out_of_a_backup() {
    let computer = Computer::new();
    fill(&computer);
    let file = computer.root.path().join("backup.zip");
    backed_up(&computer, &file, true);
    let all = entries(&file);
    let has = |needle: &str| {
        all.iter()
            .any(|(_, bytes)| bytes.windows(needle.len()).any(|w| w == needle.as_bytes()))
    };
    assert!(
        has("Saturday's scans"),
        "the entries are read as they were written"
    );
    assert!(!has(TOKEN) && !has("ebay-secret"));
    let (_, stored) = all.iter().find(|(name, _)| name == SETTINGS).unwrap();
    let stored: Settings = serde_json::from_slice(stored).unwrap();
    assert_eq!(stored.fallback_token, None);
    assert!(stored.fallback_secrets.is_empty());
    assert_eq!(stored.language, "de");
    // The manifest is the last entry: a file cut short has none.
    assert_eq!(all.last().unwrap().0, MANIFEST);
}

/// A backup of version 0.8.12, from Windows: its database is migrated (the location, a name on the card then,
/// is a box now) and its paths become this computer's.
#[test]
fn an_older_backup_from_another_system_is_read() {
    const RELEASED: usize = 14;
    let there = r"C:\Users\demo\AppData\Roaming\com.ximilar.cardloader";
    let work = tempfile::tempdir().unwrap();
    let old = work.path().join("old.db");
    let conn = db::open_at(&old, RELEASED);
    conn.execute_batch(&format!(
        r#"INSERT INTO sessions (id, name, source_kind, source_ref, id_mode, options, status, created_at)
           VALUES ('s1', 'From the old PC', 'scanner', 'fi-8170', 'tcg', '{{"grading":"off"}}', 'done',
                '2026-01-01T00:00:00Z');
           INSERT INTO items (session_id, seq, event_id, front_path, thumb_path, preview_path, status, id_type,
                name, price, location, crop_images, created_at, updated_at)
           VALUES ('s1', 1, 'a', '{there}\sessions\s1\scans\scan_0001.jpg',
                '{there}\sessions\s1\thumbs/1_thumb.jpg', '{there}\sessions\s1\thumbs\1.jpg', 'done', 'tcg',
                'Mew', 20.0, 'Binder 2', '["{json}\\sessions\\s1\\crops\\scan_0001.jpg", "D:\\crops\\mew.jpg"]',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');"#,
        json = there.replace('\\', r"\\"),
    ))
    .unwrap();
    drop(conn);
    let manifest = Manifest {
        format: FORMAT,
        app_version: "0.8.12".into(),
        schema: RELEASED as i64,
        created_at: "2026-11-30T10:00:00Z".into(),
        data_dir: there.into(),
        sessions: 1,
        cards: 1,
        files: 2,
        originals: BTreeMap::new(),
    };
    let file = work.path().join("old.zip");
    archive(
        &file,
        &[
            (DATABASE.to_string(), fs::read(&old).unwrap()),
            // Settings of a version that knew less: what it doesn't say is this version's default.
            (SETTINGS.to_string(), br#"{"language": "ja"}"#.to_vec()),
            (
                "data/sessions/s1/scans/scan_0001.jpg".to_string(),
                b"scan".to_vec(),
            ),
            (
                "data/sessions/s1/thumbs/1_thumb.jpg".to_string(),
                b"thumb".to_vec(),
            ),
            (MANIFEST.to_string(), serde_json::to_vec(&manifest).unwrap()),
        ],
    );
    assert_eq!(inspect(&file).unwrap().app_version, "0.8.12");

    let computer = Computer::new();
    stage(&file, &computer.data(), &Settings::default(), &quiet).unwrap();
    assert!(computer.start());
    let db = computer.db();
    let card = &db.items("s1").unwrap()[0];
    assert_eq!((&*card.card.name, &*card.location), ("Mew", "Binder 2"));
    assert_eq!(db.inventory().unwrap().locations[0].name, "Binder 2");
    let here = |under: &[&str]| {
        let mut path = computer.data().join(SESSIONS).join("s1");
        path.extend(under);
        path.to_string_lossy().into_owned()
    };
    assert_eq!(card.front_path, here(&["scans", "scan_0001.jpg"]));
    assert_eq!(read_file(&card.front_path), "scan");
    assert_eq!(
        card.thumb_path.as_deref(),
        Some(&*here(&["thumbs", "1_thumb.jpg"]))
    );
    assert_eq!(read_file(card.thumb_path.as_deref().unwrap()), "thumb");
    let detail = db.item(card.id).unwrap();
    assert_eq!(
        detail.preview_path.as_deref(),
        Some(&*here(&["thumbs", "1.jpg"]))
    );
    assert_eq!(
        detail.crop_images,
        [
            here(&["crops", "scan_0001.jpg"]),
            r"D:\crops\mew.jpg".to_string()
        ],
        "a crop in a folder of the user's keeps its name"
    );
    assert_eq!(computer.settings().language, "ja");
    assert_eq!(
        computer
            .sql()
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        db::schema_version()
    );
}

#[test]
fn what_is_no_backup_changes_nothing() {
    let computer = Computer::new();
    let (session, pikachu, _) = fill(&computer);
    let good = computer.root.path().join("good.zip");
    backed_up(&computer, &good, true);
    let bad = computer.root.path().join("bad.zip");
    let outside = computer.root.path().join("evil.txt");
    // Says why a file is refused, and that the refusal left everything as it is.
    let refused = |why: &str| -> String {
        let error = stage(&bad, &computer.data(), &settings(), &quiet)
            .expect_err(why)
            .to_string();
        assert!(computer.nothing_staged(), "{why}");
        assert!(!computer.start(), "{why}");
        assert!(!outside.exists(), "{why}");
        assert_eq!(
            computer.db().item(pikachu).unwrap().summary.card.name,
            "Pikachu"
        );
        assert_eq!(computer.db().sessions().unwrap()[0].id, session.id);
        error
    };

    fs::write(&bad, "not a zip at all").unwrap();
    assert!(refused("no zip").contains("isn't a Cardloader backup"));
    assert!(inspect(&bad).is_err());

    // Cut short: half the file, and a whole zip that never got its manifest.
    let bytes = fs::read(&good).unwrap();
    fs::write(&bad, &bytes[..bytes.len() / 2]).unwrap();
    refused("half a file");
    with_entry(&good, &bad, MANIFEST, None);
    assert!(refused("no manifest").contains("wasn't written to its end"));
    with_entry(&good, &bad, MANIFEST, Some(b"{}".to_vec()));
    assert!(refused("an empty manifest").contains("isn't a Cardloader backup"));
    with_entry(&good, &bad, MANIFEST, Some(b"what".to_vec()));
    refused("a manifest that is no JSON");

    // Made by a newer version: by the file's layout, by what the manifest says of the database, and by what the
    // database says itself.
    with_manifest(&good, &bad, |m| m.format = FORMAT + 1);
    assert!(refused("a newer layout").contains("newer Cardloader"));
    assert!(inspect(&bad)
        .unwrap_err()
        .to_string()
        .contains("newer Cardloader"));
    with_manifest(&good, &bad, |m| m.schema = db::schema_version() + 1);
    assert!(refused("a newer database").contains("newer Cardloader"));
    let newer = computer.root.path().join("newer.db");
    computer.db().snapshot(&newer).unwrap();
    Connection::open(&newer)
        .unwrap()
        .execute_batch(&format!(
            "PRAGMA user_version = {}",
            db::schema_version() + 1
        ))
        .unwrap();
    with_entry(&good, &bad, DATABASE, Some(fs::read(&newer).unwrap()));
    assert!(refused("a database newer than its manifest").contains("newer Cardloader"));

    // A database that is none, or not Cardloader's.
    with_entry(
        &good,
        &bad,
        DATABASE,
        Some(b"SQLite format 3\0 and then nothing".to_vec()),
    );
    assert!(refused("a damaged database").contains("damaged"));
    with_entry(&good, &bad, DATABASE, None);
    assert!(refused("no database").contains("incomplete"));
    let other = computer.root.path().join("other.db");
    Connection::open(&other)
        .unwrap()
        .execute_batch("CREATE TABLE notes (text TEXT)")
        .unwrap();
    with_entry(&good, &bad, DATABASE, Some(fs::read(&other).unwrap()));
    assert!(refused("another program's database").contains("damaged"));
    with_entry(&good, &bad, SETTINGS, None);
    assert!(refused("no settings").contains("settings"));
    with_entry(&good, &bad, SETTINGS, Some(b"[1, 2]".to_vec()));
    assert!(refused("settings that are none").contains("settings"));

    // Files that would land outside the session folders.
    for name in [
        "data/../evil.txt",
        "data/sessions/../../evil.txt",
        "data/sessions/s/../../../evil.txt",
        "data//evil.txt",
        "data/sessions/s/C:evil.txt",
        "data/sessions\\..\\..\\evil.txt",
        "data/models/model.gguf",
        "data/cardloader.db",
    ] {
        with_entry(&good, &bad, name, Some(b"evil".to_vec()));
        assert!(refused(name).contains("may not"), "{name}");
    }
    // One of the user's pictures the manifest sends elsewhere. It is read only where the picture is missing.
    let front = computer.db().item(pikachu).unwrap().summary.front_path;
    fs::remove_file(&front).unwrap();
    with_manifest(&good, &bad, |m| {
        m.originals
            .insert(front.clone(), "originals/../../evil.txt".into());
    });
    assert!(refused("a picture's entry").contains("may not"));
    // And a session whose id is a way out of the folder.
    let sly = computer.root.path().join("sly.db");
    computer.db().snapshot(&sly).unwrap();
    Connection::open(&sly)
        .unwrap()
        .execute_batch(
            "PRAGMA foreign_keys = OFF; UPDATE sessions SET id = '../../..'; UPDATE items SET session_id = '../../..';",
        )
        .unwrap();
    with_entry(&good, &bad, DATABASE, Some(fs::read(&sly).unwrap()));
    assert!(refused("a session's id").contains("may not"));

    // The good one is still good.
    stage(&good, &computer.data(), &settings(), &quiet).unwrap();
    assert!(computer.start());
    assert_eq!(
        read_file(&computer.db().item(pikachu).unwrap().summary.front_path),
        "front of pikachu"
    );
}

#[test]
fn a_start_cut_short_goes_on_where_it_stopped() {
    let first = Computer::new();
    let (session, pikachu, _) = fill(&first);
    let file = first.root.path().join("backup.zip");
    backed_up(&first, &file, false);
    let restored = |computer: &Computer| {
        assert!(computer.nothing_staged());
        let db = computer.db();
        assert_eq!(db.sessions().unwrap().len(), 1);
        let card = db.item(pikachu).unwrap();
        assert_eq!(card.summary.card.name, "Pikachu");
        assert_eq!(
            read_file(card.summary.thumb_path.as_deref().unwrap()),
            "thumb 1"
        );
        assert_eq!(computer.settings().language, "de");
    };
    let with_cards_of_its_own = || {
        let computer = Computer::new();
        let db = computer.db();
        let old = db
            .create_session(&NewSession {
                name: "What was here".into(),
                source_kind: SourceKind::Folder,
                source_ref: "/tmp/cards".into(),
                id_mode: IdMode::Auto,
                options: SessionOptions::default(),
            })
            .unwrap();
        computer.own(&format!("sessions/{}/thumbs/1_thumb.jpg", old.id), "old");
        computer
    };

    // The app quit while a backup was being read: there is nothing to put in place, and what was read goes.
    let computer = with_cards_of_its_own();
    stage(&file, &computer.data(), &settings(), &quiet).unwrap();
    fs::rename(computer.data().join(STAGED), computer.data().join(STAGING)).unwrap();
    assert!(!computer.start());
    assert!(computer.nothing_staged());
    assert_eq!(computer.db().sessions().unwrap()[0].name, "What was here");

    // It quit after the old database went.
    let computer = with_cards_of_its_own();
    stage(&file, &computer.data(), &settings(), &quiet).unwrap();
    fs::remove_file(computer.data().join(DATABASE)).unwrap();
    assert!(computer.start());
    restored(&computer);

    // After the database came, before the files did. The old database had left a journal: it is never read
    // into the new one.
    let computer = with_cards_of_its_own();
    stage(&file, &computer.data(), &settings(), &quiet).unwrap();
    fs::write(
        computer.data().join("cardloader.db-wal"),
        "the old database's journal",
    )
    .unwrap();
    fs::remove_file(computer.data().join(DATABASE)).unwrap();
    fs::remove_file(computer.data().join("cardloader.db-wal")).unwrap();
    fs::rename(
        computer.data().join(STAGED).join(DATABASE),
        computer.data().join(DATABASE),
    )
    .unwrap();
    assert!(computer.start());
    restored(&computer);

    // After the files came too: only the settings were left.
    let computer = with_cards_of_its_own();
    stage(&file, &computer.data(), &settings(), &quiet).unwrap();
    fs::remove_file(computer.data().join(DATABASE)).unwrap();
    fs::rename(
        computer.data().join(STAGED).join(DATABASE),
        computer.data().join(DATABASE),
    )
    .unwrap();
    fs::remove_dir_all(computer.data().join(SESSIONS)).unwrap();
    fs::rename(
        computer.data().join(STAGED).join(SESSIONS),
        computer.data().join(SESSIONS),
    )
    .unwrap();
    assert!(computer.start());
    restored(&computer);

    // A journal the old database left is gone with it.
    let computer = with_cards_of_its_own();
    stage(&file, &computer.data(), &settings(), &quiet).unwrap();
    fs::write(
        computer.data().join("cardloader.db-wal"),
        "the old database's journal",
    )
    .unwrap();
    fs::write(computer.data().join("cardloader.db-shm"), "and its index").unwrap();
    assert!(computer.start());
    restored(&computer);
    assert_eq!(computer.db().sessions().unwrap()[0].id, session.id);

    // A second backup read before the app started again is the one that counts.
    let computer = with_cards_of_its_own();
    let empty = Computer::new();
    let none = empty.root.path().join("empty.zip");
    drop(empty.db());
    export(
        &empty.db(),
        &Settings::default(),
        &empty.data(),
        &none,
        false,
        &quiet,
    )
    .unwrap();
    stage(&file, &computer.data(), &settings(), &quiet).unwrap();
    stage(&none, &computer.data(), &settings(), &quiet).unwrap();
    assert!(computer.start());
    assert!(computer.db().sessions().unwrap().is_empty());
    assert!(
        fs::read_dir(computer.data().join(SESSIONS))
            .unwrap()
            .next()
            .is_none(),
        "a backup without files leaves none of the old ones"
    );
}

#[test]
fn a_backup_is_whole_or_not_there() {
    let computer = Computer::new();
    fill(&computer);
    let leftovers = |dir: &Path| -> Vec<String> {
        fs::read_dir(dir)
            .map(|d| {
                d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default()
    };
    // Nowhere to write it.
    let nowhere = computer
        .root
        .path()
        .join("no such folder")
        .join("backup.zip");
    assert!(export(
        &computer.db(),
        &settings(),
        &computer.data(),
        &nowhere,
        true,
        &quiet
    )
    .is_err());
    // Not into the app's own folder, which the next backup would carry (and a restore replace).
    for inside in [
        computer.data().join("backup.zip"),
        computer.data().join(SESSIONS).join("backup.zip"),
    ] {
        let refused = export(
            &computer.db(),
            &settings(),
            &computer.data(),
            &inside,
            true,
            &quiet,
        )
        .unwrap_err()
        .to_string();
        assert!(refused.contains("outside"), "{refused}");
        assert!(!inside.exists());
    }
    assert!(!computer.data().join(EXPORTING).exists());
    // A folder that only starts like the app's is another folder.
    let beside = PathBuf::from(format!("{}-backups", computer.data().to_string_lossy()));
    fs::create_dir_all(&beside).unwrap();
    let file = beside.join("backup.zip");
    backed_up(&computer, &file, true);
    assert_eq!(
        leftovers(&beside),
        ["backup.zip"],
        "no half-written file beside it"
    );
    // Written over an older one, it replaces it.
    let again = backed_up(&computer, &file, false);
    assert_eq!(inspect(&file).unwrap(), again);
    assert_eq!(again.originals, 0);
    // The snapshot is of the moment: what changes after isn't in it.
    computer
        .db()
        .create_group(GroupKind::Collection, "Later", "")
        .unwrap();
    let other = Computer::new();
    stage(&file, &other.data(), &Settings::default(), &quiet).unwrap();
    assert!(other.start());
    let names: Vec<String> = other
        .db()
        .inventory()
        .unwrap()
        .collections
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["For sale"]);
}

#[test]
fn paths_move_between_folders_and_systems() {
    let here = Path::new("/home/demo/.local/share/cardloader");
    let joined = |parts: &[&str]| {
        let mut path = here.to_path_buf();
        path.extend(parts);
        Some(path.to_string_lossy().into_owned())
    };
    // Another user's folder on the same kind of system.
    let mac = "/Users/demo/Library/Application Support/com.ximilar.cardloader";
    assert_eq!(
        relocate(&format!("{mac}/sessions/s1/thumbs/1_thumb.jpg"), mac, here),
        joined(&["sessions", "s1", "thumbs", "1_thumb.jpg"])
    );
    assert_eq!(
        relocate(
            &format!("{mac}/sessions/s1/a b.jpg"),
            &format!("{mac}/"),
            here
        ),
        joined(&["sessions", "s1", "a b.jpg"])
    );
    // Windows, with either separator, as the app and the user's files mix them.
    let windows = r"C:\Users\demo\AppData\Roaming\com.ximilar.cardloader";
    assert_eq!(
        relocate(
            &format!(r"{windows}\sessions\s1/thumbs\1.jpg"),
            windows,
            here
        ),
        joined(&["sessions", "s1", "thumbs", "1.jpg"])
    );
    // What isn't under the folder stays as it is: the user's files, a folder that only starts alike, the folder
    // itself, and a path that climbs out.
    for elsewhere in [
        "/Users/demo/Pictures/cards/a.jpg".to_string(),
        format!("{mac}-old/sessions/s1/a.jpg"),
        mac.to_string(),
        format!("{mac}/"),
        format!("{mac}/sessions/../../../etc/passwd"),
        String::new(),
    ] {
        assert_eq!(relocate(&elsewhere, mac, here), None, "{elsewhere}");
    }
    assert_eq!(relocate("/anything", "", here), None);
    // On a system where it is one, a backslash is a letter of a name, not a separator.
    assert_eq!(
        parts_under("/data/app/sessions/a\\b.jpg", "/data/app"),
        Some(vec!["sessions", "a\\b.jpg"])
    );
    assert_eq!(parts_under("/data/app", "/data/app"), Some(vec![]));
    assert_eq!(parts_under("/data/app2/x", "/data/app"), None);

    for (part, safe) in [
        ("1_thumb.jpg", true),
        ("a b.jpg", true),
        ("", false),
        (".", false),
        ("..", false),
        ("a/b", false),
        ("a\\b", false),
        ("C:evil", false),
        (" padded ", false),
        ("nul\0", false),
    ] {
        assert_eq!(safe_part(part), safe, "{part:?}");
    }
    let dir = Path::new("/staging");
    assert_eq!(
        inside(dir, "sessions/s1/thumbs/1.jpg"),
        Some(dir.join("sessions").join("s1").join("thumbs").join("1.jpg"))
    );
    for out in [
        "../x",
        "sessions/../x",
        "/x",
        "sessions//x",
        "",
        "sessions/",
    ] {
        assert_eq!(inside(dir, out), None, "{out:?}");
    }
    assert_eq!(file_name(r"C:\cards\pikachu.jpg"), "pikachu.jpg");
    assert_eq!(file_name("/cards/pikachu.jpg"), "pikachu.jpg");
    assert_eq!(method("a.JPG"), CompressionMethod::Stored);
    assert_eq!(method("cardloader.db"), CompressionMethod::Deflated);
}

/// What the commands do, with the app's own state: nothing while cards are read, synced or exported, and the
/// app's token neither leaves with a backup nor is lost to one.
#[tokio::test]
async fn the_app_backs_up_and_restores_only_while_it_rests() {
    use std::sync::Arc;

    use crate::commands::AppState;
    use crate::runner::tests::Recorder;
    use crate::runner::Runner;
    use crate::settings::SettingsStore;

    let computer = Computer::new();
    let (session, pikachu, _) = fill(&computer);
    let store = Arc::new(SettingsStore::for_test(
        computer.settings_file(),
        Settings {
            language: "it".into(),
            ..Settings::default()
        },
        TOKEN,
    ));
    let db = computer.db();
    let state = AppState {
        db: db.clone(),
        settings: store.clone(),
        runner: Runner::new(
            None,
            Arc::new(Recorder::default()),
            db,
            store,
            computer.data(),
        ),
    };
    let file = computer.root.path().join("backup.zip");

    // An export of the session is under way.
    state
        .runner
        .exports
        .lock()
        .unwrap()
        .insert(session.id.clone(), Default::default());
    let refused = state.export_backup(&file, true, &quiet).unwrap_err();
    assert!(refused.to_string().contains("running"), "{refused}");
    assert!(!file.exists());
    state.runner.exports.lock().unwrap().clear();

    let made = state.export_backup(&file, true, &quiet).unwrap();
    assert_eq!((made.sessions, made.cards, made.originals), (1, 2, 2));
    assert!(entries(&file)
        .iter()
        .all(|(_, bytes)| !bytes.windows(TOKEN.len()).any(|w| w == TOKEN.as_bytes())));

    state.db.delete_session(&session.id).unwrap();
    state
        .runner
        .exports
        .lock()
        .unwrap()
        .insert(session.id.clone(), Default::default());
    assert!(state.import_backup(&file, &quiet).is_err());
    assert!(computer.nothing_staged());
    state.runner.exports.lock().unwrap().clear();
    assert_eq!(state.import_backup(&file, &quiet).unwrap(), made);
    // The app goes on as it is until it starts again.
    assert!(state.db.sessions().unwrap().is_empty());

    // It quits, and starts.
    drop(state);
    assert!(computer.start());
    assert_eq!(computer.db().sessions().unwrap()[0].id, session.id);
    assert_eq!(
        computer.db().item(pikachu).unwrap().summary.card.name,
        "Pikachu"
    );
    let now = computer.settings();
    assert_eq!(now.language, "it");
    assert_eq!(now.fallback_token.as_deref(), Some(TOKEN));
}

/// A plain zip ends at 65,535 files, which is 20,000 cards' pictures: a larger backup is still written and read.
#[test]
fn a_backup_holds_more_files_than_a_plain_zip() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("many.zip");
    let many: Vec<(String, Vec<u8>)> = (0..70_000)
        .map(|n| {
            (
                format!("data/sessions/s/thumbs/{n}.jpg"),
                vec![(n % 251) as u8],
            )
        })
        .collect();
    archive(&file, &many);
    let mut zip = ZipArchive::new(File::open(&file).unwrap()).unwrap();
    assert_eq!(zip.len(), 70_000);
    let mut last = Vec::new();
    zip.by_name("data/sessions/s/thumbs/69999.jpg")
        .unwrap()
        .read_to_end(&mut last)
        .unwrap();
    assert_eq!(last, [(69_999 % 251) as u8]);
}

/// Opt-in, on real data: `CARDLOADER_DATA_COPY` is a copy of an app's data folder (`cardloader.db` taken with
/// sqlite's `.backup`, and `sessions/`; never the folder the app uses, as its database is opened and changed
/// here) and `CARDLOADER_DATA_WAS` the folder it was copied from. The copy is backed up with the user's own
/// pictures and restored into an empty folder; every card must come out the same, with every file of the app's.
/// `cargo test -p cardloader real_data_round_trip -- --ignored --nocapture`
#[test]
#[ignore]
fn real_data_round_trip() {
    let (Ok(copy), Ok(was)) = (
        std::env::var("CARDLOADER_DATA_COPY"),
        std::env::var("CARDLOADER_DATA_WAS"),
    ) else {
        return;
    };
    let copy = PathBuf::from(copy);
    // The copy's cards still name the folder they were copied from.
    move_paths(&Connection::open(copy.join(DATABASE)).unwrap(), &was, &copy).unwrap();
    let cards = |db: &Db| -> Vec<ItemDetail> {
        let mut all = Vec::new();
        for session in db.sessions().unwrap() {
            for card in db.items(&session.id).unwrap() {
                all.push(db.item(card.id).unwrap());
            }
        }
        all
    };
    // The files of the app's own that a card names, under `dir`.
    let own = |card: &ItemDetail, dir: &Path| -> Vec<String> {
        let s = &card.summary;
        [
            Some(s.front_path.clone()),
            s.back_path.clone(),
            s.thumb_path.clone(),
            card.preview_path.clone(),
            card.back_preview_path.clone(),
        ]
        .into_iter()
        .flatten()
        .chain(card.grading_images.iter().cloned())
        .chain(card.crop_images.iter().cloned())
        .filter(|p| parts_under(p, &dir.to_string_lossy()).is_some())
        .collect()
    };
    let db = Db::open(&copy.join(DATABASE)).unwrap();
    let before = cards(&db);
    let work = tempfile::tempdir().unwrap();
    let file = work.path().join("backup.zip");
    let started = std::time::Instant::now();
    let made = export(&db, &Settings::default(), &copy, &file, true, &quiet).unwrap();
    println!("written in {:.1?}: {made:?}", started.elapsed());
    drop(db);

    let there = work.path().join("data");
    fs::create_dir_all(&there).unwrap();
    let started = std::time::Instant::now();
    assert_eq!(
        stage(&file, &there, &Settings::default(), &quiet).unwrap(),
        made
    );
    assert!(finish(&there, &work.path().join("config").join("settings.json")).unwrap());
    println!("restored in {:.1?}", started.elapsed());
    let after = cards(&Db::open(&there.join(DATABASE)).unwrap());
    assert_eq!(after.len(), before.len());
    let (mut files, mut lost, mut elsewhere) = (0, 0, 0);
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(portable(a), portable(b), "card {}", a.summary.id);
        let (from, to) = (own(a, &copy), own(b, &there));
        assert_eq!(from.len(), to.len(), "card {}", a.summary.id);
        elsewhere += [Some(&a.summary.front_path), a.summary.back_path.as_ref()]
            .into_iter()
            .flatten()
            .filter(|p| !from.contains(p))
            .count();
        for (from, to) in from.iter().zip(&to) {
            match fs::read(from) {
                Ok(bytes) => {
                    assert_eq!(fs::read(to).ok(), Some(bytes), "{to}");
                    files += 1;
                }
                // A file the copy never had can't come back.
                Err(_) => lost += 1,
            }
        }
    }
    println!(
        "{} cards the same; {files} files of the app's the same, {lost} already missing in the copy; \
         {elsewhere} pictures in the user's own folders",
        after.len()
    );
}
