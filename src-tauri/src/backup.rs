//! Everything Cardloader keeps, in one file: to move to another computer, or to keep somewhere and bring back.
//!
//! A backup is a zip: `cardloader.db` (a snapshot of the database), `settings.json` (without secrets), `data/…`
//! (the app's own files of every session: thumbnails, previews, scans a scanner made, grading overlays, crops
//! kept in the session's folder), optionally `originals/…` (the user's own pictures the cards were read from)
//! and `manifest.json`, written last.
//!
//! Bringing one back replaces everything, in two steps, so that nothing is half replaced and nothing that is
//! open is swapped: `stage` reads and checks the whole backup into `<data>/restore` while the app runs (migrating
//! an older database, moving the paths it names to this computer's folders), and `finish` puts it in place when
//! the app starts next, before the database is opened. The UI restarts the app in between.
//!
//! Not in a backup: the API token and the other secrets (they are in the OS keychain; the copies a settings file
//! may hold are taken out), downloaded models, a scanner driver's settings, and crops written to folders of the
//! user's.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::db::{self, Db};
use crate::error::{Error, Result};
use crate::settings::Settings;

/// The layout of the file. A backup with a higher one was made by a newer Cardloader.
pub const FORMAT: u32 = 1;

const MANIFEST: &str = "manifest.json";
const DATABASE: &str = "cardloader.db";
const SETTINGS: &str = "settings.json";
/// The app's own files, by their path under its data folder.
const FILES: &str = "data/";
/// The user's own pictures.
const ORIGINALS: &str = "originals/";
/// The only folder of the data folder a backup carries.
const SESSIONS: &str = "sessions";

/// A backup read and checked, waiting for the next start.
const STAGED: &str = "restore";
/// One being read: never complete, removed at the next start.
const STAGING: &str = "restore.tmp";
/// The database's snapshot while a backup is written.
const EXPORTING: &str = "backup.tmp";

/// What a backup says about itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Manifest {
    pub format: u32,
    pub app_version: String,
    /// The database's `user_version`.
    pub schema: i64,
    pub created_at: String,
    /// The app's data folder on the computer the backup was made on: the paths under it that the database
    /// names are moved to this computer's.
    pub data_dir: String,
    pub sessions: i64,
    pub cards: i64,
    /// The app's own files in it.
    pub files: usize,
    /// The user's own pictures in it: where each was, as the cards name it, and its entry.
    pub originals: BTreeMap<String, String>,
}

/// A backup, for the UI.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub path: String,
    pub created_at: String,
    pub app_version: String,
    pub sessions: i64,
    pub cards: i64,
    pub files: usize,
    pub originals: usize,
    pub bytes: u64,
}

impl BackupInfo {
    fn of(path: &Path, manifest: &Manifest) -> Self {
        BackupInfo {
            path: path.to_string_lossy().into_owned(),
            created_at: manifest.created_at.clone(),
            app_version: manifest.app_version.clone(),
            sessions: manifest.sessions,
            cards: manifest.cards,
            files: manifest.files,
            originals: manifest.originals.len(),
            bytes: fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        }
    }
}

/// How far writing or reading a backup is, in files.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

fn zip_error(e: zip::result::ZipError) -> Error {
    match e {
        zip::result::ZipError::Io(e) => Error::Io(e),
        e => Error::msg(format!("this isn't a Cardloader backup ({e})")),
    }
}

/// A path's parts, when it is `dir` or under it; `None` for a path elsewhere. A backup made on Windows names
/// its paths with either separator.
fn parts_under<'a>(path: &'a str, dir: &str) -> Option<Vec<&'a str>> {
    let windows = dir.contains('\\');
    let separators: &[char] = if windows { &['/', '\\'] } else { &['/'] };
    let dir = dir.trim_end_matches(separators);
    if dir.is_empty() {
        return None;
    }
    let rest = path.strip_prefix(dir)?;
    // "/data/app2/x" isn't under "/data/app".
    if !rest.is_empty() && !rest.starts_with(separators) {
        return None;
    }
    Some(rest.split(separators).filter(|p| !p.is_empty()).collect())
}

/// A path under the backup's data folder (`from`) as it is under this computer's (`to`).
fn relocate(path: &str, from: &str, to: &Path) -> Option<String> {
    let parts = parts_under(path, from)?;
    if parts.is_empty() || !parts.iter().all(|p| safe_part(p)) {
        return None;
    }
    let mut out = to.to_path_buf();
    out.extend(parts);
    Some(out.to_string_lossy().into_owned())
}

/// One part of a path that names a file or folder and nothing else: no way up, no drive, no separator. What a
/// backup says is never trusted to stay inside the folder it is read into.
fn safe_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && !part.contains(['/', '\\', ':', '\0'])
        && part.trim() == part
}

/// An entry's path under the folder it is read into: `sessions/<id>/thumbs/a.jpg` → that, under `dir`.
fn inside(dir: &Path, name: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = name.split('/').collect();
    if parts.is_empty() || !parts.iter().all(|p| safe_part(p)) {
        return None;
    }
    let mut out = dir.to_path_buf();
    out.extend(parts);
    Some(out)
}

/// A file's name, as a path made on any system says it.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Pictures are compressed already: storing them as they are is as small and much faster.
fn method(name: &str) -> CompressionMethod {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "heic" | "avif" => CompressionMethod::Stored,
        _ => CompressionMethod::Deflated,
    }
}

/// Every file under `dir`, with its path from there (`/` between the parts), in a fixed order.
fn files_under(dir: &Path) -> io::Result<Vec<(PathBuf, String)>> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<(PathBuf, String)>) -> io::Result<()> {
        let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type()?;
            // A link is never followed: a backup holds the app's files, not what they point at.
            if kind.is_dir() {
                walk(&entry.path(), &format!("{prefix}{name}/"), out)?;
            } else if kind.is_file() && safe_part(&name) {
                out.push((entry.path(), format!("{prefix}{name}")));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    if dir.is_dir() {
        walk(dir, "", &mut out)?;
    }
    Ok(out)
}

fn add(zip: &mut ZipWriter<File>, name: &str, from: &Path) -> Result<()> {
    let mut file = File::open(from)?;
    let options = SimpleFileOptions::default()
        .compression_method(method(name))
        // Zip's plain sizes end at 4 GB.
        .large_file(file.metadata()?.len() >= u32::MAX as u64);
    zip.start_file(name, options).map_err(zip_error)?;
    io::copy(&mut file, zip)?;
    Ok(())
}

fn add_bytes(zip: &mut ZipWriter<File>, name: &str, bytes: &[u8]) -> Result<()> {
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file(name, options).map_err(zip_error)?;
    zip.write_all(bytes)?;
    Ok(())
}

/// The settings as a backup carries them: without the secrets a settings file holds where there is no keychain.
fn without_secrets(settings: &Settings) -> Settings {
    Settings {
        fallback_token: None,
        fallback_secrets: BTreeMap::new(),
        ..settings.clone()
    }
}

/// Writes everything into one file at `to`: the database as it is now, the settings, the app's own files and,
/// with `originals`, the user's pictures the cards were read from. The file is there only once it is whole.
pub fn export(
    db: &Db,
    settings: &Settings,
    data_dir: &Path,
    to: &Path,
    originals: bool,
    progress: &dyn Fn(Progress),
) -> Result<BackupInfo> {
    let here = data_dir.to_string_lossy().into_owned();
    if parts_under(&to.to_string_lossy(), &here).is_some() {
        return Err(Error::msg(
            "save the backup outside Cardloader's own folder",
        ));
    }
    let work = data_dir.join(EXPORTING);
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work)?;
    let part = PathBuf::from(format!("{}.part", to.to_string_lossy()));
    let written = write(db, settings, data_dir, &work, &part, originals, progress);
    let _ = fs::remove_dir_all(&work);
    match written.and_then(|manifest| {
        fs::rename(&part, to)?;
        Ok(manifest)
    }) {
        Ok(manifest) => Ok(BackupInfo::of(to, &manifest)),
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

fn write(
    db: &Db,
    settings: &Settings,
    data_dir: &Path,
    work: &Path,
    part: &Path,
    originals: bool,
    progress: &dyn Fn(Progress),
) -> Result<Manifest> {
    let here = data_dir.to_string_lossy().into_owned();
    let snapshot = work.join(DATABASE);
    db.snapshot(&snapshot)?;
    let files = files_under(&data_dir.join(SESSIONS))?;

    let conn = Connection::open(&snapshot)?;
    let count = |sql: &str| -> rusqlite::Result<i64> { conn.query_row(sql, [], |r| r.get(0)) };
    let mut manifest = Manifest {
        format: FORMAT,
        app_version: env!("CARGO_PKG_VERSION").into(),
        schema: count("PRAGMA user_version")?,
        created_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        data_dir: here.clone(),
        sessions: count("SELECT COUNT(*) FROM sessions")?,
        cards: count("SELECT COUNT(*) FROM items")?,
        files: files.len(),
        originals: BTreeMap::new(),
    };
    if originals {
        // The user's own pictures: what the cards name that isn't the app's own and is still there.
        let mut stmt = conn.prepare(
            "SELECT front_path FROM items WHERE front_path != ''
             UNION SELECT back_path FROM items WHERE COALESCE(back_path, '') != ''
             ORDER BY 1",
        )?;
        let paths: Vec<String> = stmt
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for path in paths {
            if parts_under(&path, &here).is_none() && Path::new(&path).is_file() {
                let name = file_name(&path);
                let name = if safe_part(name) { name } else { "picture" };
                let entry = format!("{ORIGINALS}{:06}_{name}", manifest.originals.len() + 1);
                manifest.originals.insert(path, entry);
            }
        }
    }
    drop(conn);

    let total = files.len() + manifest.originals.len() + 3;
    let mut done = 0;
    let mut step = || {
        done += 1;
        progress(Progress { done, total });
    };
    let mut zip = ZipWriter::new(File::create(part)?);
    add(&mut zip, DATABASE, &snapshot)?;
    step();
    add_bytes(
        &mut zip,
        SETTINGS,
        &serde_json::to_vec_pretty(&without_secrets(settings))?,
    )?;
    step();
    for (path, name) in &files {
        add(&mut zip, &format!("{FILES}{SESSIONS}/{name}"), path)?;
        step();
    }
    for (path, entry) in &manifest.originals {
        add(&mut zip, entry, Path::new(path))?;
        step();
    }
    // Last: a file that was cut short has none, and isn't taken for a backup.
    add_bytes(&mut zip, MANIFEST, &serde_json::to_vec_pretty(&manifest)?)?;
    let file = zip.finish().map_err(zip_error)?;
    file.sync_all()?;
    step();
    Ok(manifest)
}

fn open(archive: &Path) -> Result<(ZipArchive<File>, Manifest)> {
    let mut zip = ZipArchive::new(File::open(archive)?).map_err(zip_error)?;
    let manifest: Manifest = {
        let mut entry = zip.by_name(MANIFEST).map_err(|_| {
            Error::msg("this isn't a Cardloader backup, or the file wasn't written to its end")
        })?;
        let mut text = String::new();
        entry.read_to_string(&mut text)?;
        serde_json::from_str(&text).map_err(|_| {
            Error::msg("this isn't a Cardloader backup: its description can't be read")
        })?
    };
    if manifest.format == 0 {
        return Err(Error::msg("this isn't a Cardloader backup"));
    }
    if manifest.format > FORMAT || manifest.schema > db::schema_version() {
        return Err(Error::msg(format!(
            "this backup was made by a newer Cardloader ({}): update this one first",
            manifest.app_version
        )));
    }
    Ok((zip, manifest))
}

/// What a backup file holds, before anything is done with it.
pub fn inspect(archive: &Path) -> Result<BackupInfo> {
    let (_, manifest) = open(archive)?;
    Ok(BackupInfo::of(archive, &manifest))
}

fn extract(zip: &mut ZipArchive<File>, name: &str, to: &Path) -> Result<()> {
    let mut entry = zip
        .by_name(name)
        .map_err(|_| Error::msg(format!("the backup is incomplete: it has no {name}")))?;
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut file = File::create(to)?;
    io::copy(&mut entry, &mut file)?;
    Ok(())
}

/// Reads a backup into `<data>/restore`, checked and ready to replace what is here: its database migrated to this
/// version, its files, the paths it names moved to this computer, and its settings with this computer's own
/// secrets. Nothing that is in use changes; `finish` puts it in place at the next start. A backup that can't be
/// read to its end leaves nothing behind.
pub fn stage(
    archive: &Path,
    data_dir: &Path,
    settings_here: &Settings,
    progress: &dyn Fn(Progress),
) -> Result<BackupInfo> {
    let (mut zip, manifest) = open(archive)?;
    let staging = data_dir.join(STAGING);
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(staging.join(SESSIONS))?;
    let staged = read(
        &mut zip,
        &manifest,
        data_dir,
        &staging,
        settings_here,
        progress,
    )
    .and_then(|()| {
        // One rename says the backup is whole.
        let ready = data_dir.join(STAGED);
        let _ = fs::remove_dir_all(&ready);
        Ok(fs::rename(&staging, &ready)?)
    });
    match staged {
        Ok(()) => Ok(BackupInfo::of(archive, &manifest)),
        Err(e) => {
            let _ = fs::remove_dir_all(&staging);
            Err(e)
        }
    }
}

fn read(
    zip: &mut ZipArchive<File>,
    manifest: &Manifest,
    data_dir: &Path,
    staging: &Path,
    settings_here: &Settings,
    progress: &dyn Fn(Progress),
) -> Result<()> {
    let database = staging.join(DATABASE);
    extract(zip, DATABASE, &database)?;
    {
        // What the file itself says counts, not what the manifest says of it.
        let broken = || Error::msg("the backup's database is damaged");
        let conn = Connection::open(&database).map_err(|_| broken())?;
        let sound: String = conn
            .query_row("PRAGMA quick_check", [], |r| r.get(0))
            .map_err(|_| broken())?;
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('sessions', 'items')",
                [],
                |r| r.get(0),
            )
            .map_err(|_| broken())?;
        if sound != "ok" || tables != 2 {
            return Err(broken());
        }
        let schema: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if schema > db::schema_version() {
            return Err(Error::msg(
                "this backup was made by a newer Cardloader: update this one first",
            ));
        }
    }
    // An older backup's database becomes this version's, here and not at the next start, where a failure would
    // leave nothing to start with.
    drop(Db::open(&database)?);

    // The app's own files.
    let names: Vec<String> = zip
        .file_names()
        .filter(|n| n.starts_with(FILES) && !n.ends_with('/'))
        .map(str::to_string)
        .collect();
    let total = names.len() + manifest.originals.len() + 2;
    let mut done = 1;
    progress(Progress { done, total });
    for name in &names {
        let under = &name[FILES.len()..];
        let to = inside(staging, under)
            .filter(|_| under.starts_with("sessions/"))
            .ok_or_else(|| Error::msg(format!("the backup names a file it may not: {name}")))?;
        extract(zip, name, &to)?;
        done += 1;
        progress(Progress { done, total });
    }

    let conn = Connection::open(&database)?;
    // The user's own pictures: one that is on this computer where the card says stays the card's; another is
    // read into the card's session folder, and the card told.
    for (was, entry) in &manifest.originals {
        done += 1;
        progress(Progress { done, total });
        if Path::new(was).is_file() {
            continue;
        }
        let session: Option<String> = conn
            .query_row(
                "SELECT session_id FROM items WHERE front_path = ?1 OR back_path = ?1 LIMIT 1",
                params![was],
                |r| r.get(0),
            )
            .ok();
        let name = entry.strip_prefix(ORIGINALS).unwrap_or_default();
        let Some(session) = session else { continue };
        if !safe_part(name) || !safe_part(&session) {
            return Err(Error::msg(format!(
                "the backup names a file it may not: {entry}"
            )));
        }
        let under = [SESSIONS, &session, "originals", name];
        let mut to = staging.to_path_buf();
        to.extend(under);
        extract(zip, entry, &to)?;
        let mut now = data_dir.to_path_buf();
        now.extend(under);
        let now = now.to_string_lossy().into_owned();
        conn.execute(
            "UPDATE items SET front_path = ?2 WHERE front_path = ?1",
            params![was, now],
        )?;
        conn.execute(
            "UPDATE items SET back_path = ?2 WHERE back_path = ?1",
            params![was, now],
        )?;
    }
    move_paths(&conn, &manifest.data_dir, data_dir)?;
    // One file, as `finish` moves one: no journal beside it.
    conn.query_row("PRAGMA journal_mode = DELETE", [], |_| Ok(()))?;
    drop(conn);

    // The settings, with the secrets this computer's settings file holds.
    let mut text = String::new();
    zip.by_name(SETTINGS)
        .map_err(|_| Error::msg("the backup is incomplete: it has no settings"))?
        .read_to_string(&mut text)?;
    let settings: Settings = serde_json::from_str(&text)
        .map_err(|_| Error::msg("the backup's settings can't be read"))?;
    let settings = Settings {
        fallback_token: settings_here.fallback_token.clone(),
        fallback_secrets: settings_here.fallback_secrets.clone(),
        ..settings
    };
    fs::write(
        staging.join(SETTINGS),
        serde_json::to_vec_pretty(&settings)?,
    )?;
    fs::write(staging.join(MANIFEST), serde_json::to_vec_pretty(manifest)?)?;
    progress(Progress { done: total, total });
    Ok(())
}

/// The paths the database names under the backup's data folder become paths under this computer's: another
/// user's folder, or another system's way of writing them.
fn move_paths(conn: &Connection, from: &str, to: &Path) -> Result<()> {
    if from == to.to_string_lossy() {
        return Ok(());
    }
    let moved = |path: &str| relocate(path, from, to);
    for column in [
        "front_path",
        "back_path",
        "thumb_path",
        "preview_path",
        "back_preview_path",
    ] {
        let rows: Vec<(i64, String)> = conn
            .prepare(&format!(
                "SELECT id, {column} FROM items WHERE COALESCE({column}, '') != ''"
            ))?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, path) in rows {
            if let Some(now) = moved(&path) {
                conn.execute(
                    &format!("UPDATE items SET {column} = ?2 WHERE id = ?1"),
                    params![id, now],
                )?;
            }
        }
    }
    // Lists of paths, as JSON.
    for column in ["grading_images", "crop_images"] {
        let rows: Vec<(i64, String)> = conn
            .prepare(&format!(
                "SELECT id, {column} FROM items WHERE COALESCE({column}, '') NOT IN ('', '[]')"
            ))?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, json) in rows {
            let Ok(paths) = serde_json::from_str::<Vec<String>>(&json) else {
                continue;
            };
            let now: Vec<String> = paths
                .iter()
                .map(|p| moved(p).unwrap_or_else(|| p.clone()))
                .collect();
            if now != paths {
                conn.execute(
                    &format!("UPDATE items SET {column} = ?2 WHERE id = ?1"),
                    params![id, serde_json::to_string(&now)?],
                )?;
            }
        }
    }
    let removed: Vec<(String, String)> = conn
        .prepare("SELECT session_id, path FROM removed_files")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (session, path) in removed {
        if let Some(now) = moved(&path) {
            conn.execute(
                "UPDATE OR REPLACE removed_files SET path = ?3 WHERE session_id = ?1 AND path = ?2",
                params![session, path, now],
            )?;
        }
    }
    Ok(())
}

/// Tries again for a moment: when the app restarts itself, the one that is closing may still hold the file.
fn patiently(mut f: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let mut tries = 0;
    loop {
        match f() {
            Err(e) if e.kind() != io::ErrorKind::NotFound && tries < 10 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            done => return done,
        }
    }
}

/// When the app starts, before the database is opened: a backup that `stage` read replaces what is here (the
/// database, every session's files, the settings). Each step can be done again, so a start that was cut short
/// goes on where it stopped. Says whether there was one.
pub fn finish(data_dir: &Path, settings_path: &Path) -> Result<bool> {
    let _ = fs::remove_dir_all(data_dir.join(STAGING));
    let _ = fs::remove_dir_all(data_dir.join(EXPORTING));
    let staged = data_dir.join(STAGED);
    if !staged.is_dir() {
        return Ok(false);
    }
    let database = staged.join(DATABASE);
    if database.is_file() {
        let here = data_dir.join(DATABASE);
        // The journal of the database that goes must never be read into the one that comes.
        for old in ["cardloader.db-wal", "cardloader.db-shm", DATABASE] {
            patiently(|| fs::remove_file(data_dir.join(old)))?;
        }
        fs::rename(&database, &here)?;
    }
    let sessions = staged.join(SESSIONS);
    if sessions.is_dir() {
        let here = data_dir.join(SESSIONS);
        patiently(|| fs::remove_dir_all(&here))?;
        fs::rename(&sessions, &here)?;
    }
    let settings = staged.join(SETTINGS);
    if settings.is_file() {
        if let Some(dir) = settings_path.parent() {
            fs::create_dir_all(dir)?;
        }
        // The settings may be on another disk than the data: copied, not moved.
        fs::copy(&settings, settings_path)?;
        fs::remove_file(&settings)?;
    }
    fs::remove_dir_all(&staged)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
