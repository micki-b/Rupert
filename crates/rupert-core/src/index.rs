//! The local search index: one SQLite database per machine, in the app's
//! data folder. It is a cache — delete it and it is rebuilt from the files.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::file_kind::FileKind;
use crate::find::{FindQuery, excerpt};
use crate::folder_info::FolderInfo;
use crate::listing::CloudState;
use crate::meaning::{self, Vectors};
use crate::meta::{DocMeta, Storage};

/// Bump to throw away and rebuild every user's index on schema changes
/// (or add a step to `upgrade` when the tables can stay).
const SCHEMA_VERSION: i32 = 12;

/// Private-use characters marking highlighted words in search snippets, so
/// the UI can split on them without parsing HTML.
pub const HIGHLIGHT_START: char = '\u{E000}';
pub const HIGHLIGHT_END: char = '\u{E001}';
/// Search results' excerpts come from this much of each document's text.
const EXCERPT_FROM: usize = 100_000;

// MARK: - Types

/// What the indexer knows about one document.
#[derive(Debug, Clone, PartialEq)]
pub struct DocRow {
    pub source_id: String,
    pub rel_path: String,
    pub name: String,
    pub kind: FileKind,
    pub size: u64,
    pub modified_ms: Option<i64>,
    pub cloud: CloudState,
    pub meta: DocMeta,
    pub storage: Storage,
    pub text_state: TextState,
    /// Modification time of the file's sidecar, if it has one.
    pub sidecar_ms: Option<i64>,
    /// A viewer (the phone): modification time of the document's catalog
    /// entry when it was read, so a newer one (text or vectors another
    /// computer added later) is read again (#176). `None` elsewhere.
    pub catalog_ms: Option<i64>,
    /// A protected PDF (#183), whether or not its password is known.
    pub protected: bool,
    /// Protected with the library's password.
    pub library: bool,
}

/// Where the indexed body text came from, or why there is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TextState {
    /// Extracted from the local file.
    Extracted,
    /// Copied from the shared catalog (the file is online-only, or this
    /// machine can't read its text).
    Catalog,
    /// From the file's sidecar (e.g. ScanSnap Home's OCR text).
    Sidecar,
    /// The file has no text (e.g. a scan without OCR).
    Empty,
    /// Online-only and not in the catalog yet.
    CloudOnly,
    /// Format without text support (yet).
    Unsupported,
    /// A protected PDF (#183) whose password isn't known, or that isn't on
    /// this computer.
    Locked,
    /// Extraction failed.
    Failed,
}

impl TextState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Extracted => "extracted",
            Self::Catalog => "catalog",
            Self::Sidecar => "sidecar",
            Self::Empty => "empty",
            Self::CloudOnly => "cloudOnly",
            Self::Unsupported => "unsupported",
            Self::Locked => "locked",
            Self::Failed => "failed",
        }
    }
    fn parse(s: &str) -> Self {
        match s {
            "extracted" => Self::Extracted,
            "catalog" => Self::Catalog,
            "sidecar" => Self::Sidecar,
            "empty" => Self::Empty,
            "cloudOnly" => Self::CloudOnly,
            "unsupported" => Self::Unsupported,
            "locked" => Self::Locked,
            _ => Self::Failed,
        }
    }
}

/// Size, modification time and download state as last indexed (plus the
/// sidecar's modification time); used to decide whether a file needs
/// re-indexing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub size: u64,
    pub modified_ms: Option<i64>,
    pub cloud: CloudState,
    pub text_state: TextState,
    pub sidecar_ms: Option<i64>,
    /// See [`DocRow::catalog_ms`].
    pub catalog_ms: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    pub text: String,
    pub source_id: Option<String>,
    /// Documents with these tags (ignoring case), as `tag_mode` says.
    pub tags: Vec<String>,
    pub tag_mode: TagMode,
    pub favorites_only: bool,
    pub limit: usize,
    /// Only documents dated from / to these days (`YYYY-MM-DD`, inclusive):
    /// the date on the paper, or the file's date where there's none (#103).
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    /// Only these kinds ("pdf", "image", "office", "text", "email").
    pub kinds: Vec<String>,
    /// Only in this folder of `source_id` and its subfolders ("" is the
    /// whole source).
    pub folder: Option<String>,
    /// Newest first, by that same date, instead of by relevance.
    pub by_date: bool,
    /// Only documents from one of these senders (ignoring case; #108).
    pub senders: Vec<String>,
    /// Only documents due from / to these days (`YYYY-MM-DD`, inclusive;
    /// #108). Documents without a due date are left out then.
    pub due_from: Option<String>,
    pub due_to: Option<String>,
    /// No excerpts: for adding up amounts, where only the details matter.
    pub skip_excerpts: bool,
}

/// The amounts of some documents added up, for one currency (#108).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Total {
    /// None for amounts without a currency.
    pub currency: Option<String>,
    /// Like the documents' amounts: "1240.50".
    pub amount: String,
    /// How many documents had an amount in this currency.
    pub count: usize,
}

/// A document's date for filtering and sorting: the date on the paper, or
/// the file's (local) date where there's none.
const DOC_DATE: &str =
    "COALESCE(d.document_date, date(d.mtime_ms / 1000, 'unixepoch', 'localtime'))";

/// How several selected tags combine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TagMode {
    /// At least one of the tags.
    #[default]
    Any,
    /// Every one of the tags.
    All,
}

/// A row of Library health (#113): documents that could be better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HealthRow {
    /// PDFs and pictures on this computer with no text.
    NoText,
    /// Online-only, and their text isn't known.
    OnlineUnknown,
    NoDate,
    NoTags,
    /// Names like "Scan 2026-11-12 08.31.pdf" or "IMG_2034.jpg".
    ScannerNames,
    /// Protected PDFs whose password Rupert doesn't know (#183).
    Locked,
    /// Rupert couldn't read them (damaged).
    Unreadable,
    /// PDFs in a folder kept encrypted that aren't encrypted with the
    /// library's password (#183): they arrived outside Rupert, are
    /// online-only, or couldn't be encrypted (signed).
    NotEncrypted,
}

/// How many documents each health row has.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthCounts {
    pub no_text: usize,
    pub online_unknown: usize,
    pub no_date: usize,
    pub no_tags: usize,
    pub scanner_names: usize,
    pub locked: usize,
    pub unreadable: usize,
    pub not_encrypted: usize,
}

/// A page of tags for the tag filter, and how many matched in all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagList {
    pub tags: Vec<TagCount>,
    pub matching: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub source_id: String,
    pub rel_path: String,
    pub name: String,
    pub kind: FileKind,
    pub size: u64,
    pub modified_ms: Option<i64>,
    pub cloud: CloudState,
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub document_date: Option<String>,
    pub favorite: bool,
    /// Body excerpt with matches wrapped in HIGHLIGHT_START/END.
    pub snippet: Option<String>,
    /// Who it's from, its amount and currency, and when it's due (#108).
    pub sender: Option<String>,
    pub amount: Option<String>,
    pub currency: Option<String>,
    pub due_date: Option<String>,
    /// When it was marked done (#109), so a due date isn't shown as overdue.
    pub done: Option<String>,
    /// A protected PDF (#183).
    pub protected: bool,
    /// Protected with the library's password: never sent as it is.
    pub library: bool,
}

/// A text still without vectors (#114), from [`Index::meaning_wanted`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeaningWanted {
    pub text_hash: String,
    /// What to embed: [`meaning::input`].
    pub input: String,
    /// One document with this text, for the progress shown.
    pub source_id: String,
    pub rel_path: String,
}

/// A filed document like a new scan (#112), from [`Index::similar_docs`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimilarDoc {
    pub source_id: String,
    pub dir: String,
    pub name: String,
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub sender: Option<String>,
}

/// Everything the index knows about one document.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocInfo {
    #[serde(flatten)]
    pub hit: Hit,
    pub notes: Option<String>,
    pub text_state: TextState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagCount {
    pub tag: String,
    pub count: u32,
}

/// Indexed details shown in the file list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderMeta {
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub document_date: Option<String>,
    pub sender: Option<String>,
    pub amount: Option<String>,
    pub currency: Option<String>,
    pub due_date: Option<String>,
    pub done: Option<String>,
    /// A protected PDF (#183).
    pub protected: bool,
    /// Protected with the library's password: never sent as it is.
    pub library: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStats {
    pub documents: u32,
    pub with_text: u32,
    pub without_text: u32,
    pub cloud_only_unindexed: u32,
    pub favorites: u32,
}

// MARK: - Index

pub struct Index {
    conn: Connection,
}

impl Index {
    /// Opens (creating if needed) the index at `path`. An index from an
    /// older schema is discarded and rebuilt.
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path).map_err(db)?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(db)?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(db)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(db)?;
        let version: i32 = conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(db)?;
        if version != SCHEMA_VERSION && !upgrade(&conn, version)? {
            conn.execute_batch(
                "DROP TABLE IF EXISTS docs; DROP TABLE IF EXISTS fts; DROP TABLE IF EXISTS folders;",
            )
                .map_err(db)?;
            conn.execute_batch(SCHEMA).map_err(db)?;
            conn.pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(db)?;
        }
        Ok(Self { conn })
    }

    #[cfg(test)]
    fn open_at_version(path: &Path, version: i32) -> Result<Self> {
        let idx = Self::open(path)?;
        idx.conn
            .pragma_update(None, "user_version", version)
            .map_err(db)?;
        Ok(idx)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(db)?;
        conn.execute_batch(SCHEMA).map_err(db)?;
        Ok(Self { conn })
    }

    // MARK: Writing

    /// Inserts or replaces a document and its searchable text.
    pub fn upsert(&self, row: &DocRow, body: Option<&str>) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(db)?;
        let old: Option<i64> = tx
            .query_row(
                "SELECT id FROM docs WHERE source_id = ?1 AND rel_path = ?2",
                params![row.source_id, row.rel_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        if let Some(id) = old {
            tx.execute("DELETE FROM fts WHERE rowid = ?1", [id])
                .map_err(db)?;
            tx.execute("DELETE FROM docs WHERE id = ?1", [id])
                .map_err(db)?;
        }
        let dir = row.rel_path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        let tags = serde_json::to_string(&row.meta.tags)?;
        let text_hash =
            meaning::input(row.meta.title.as_deref(), body).map(|i| meaning::text_hash(&i));
        tx.execute(
            "INSERT INTO docs (source_id, rel_path, dir, name, kind, size, mtime_ms, cloud,
                doc_id, title, tags, notes, document_date, favorite, storage, text_state,
                sidecar_ms, sender, amount, currency, due_date, remind, done, snoozed, text_hash,
                catalog_ms, protected)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)",
            params![
                row.source_id,
                row.rel_path,
                dir,
                row.name,
                kind_str(row.kind),
                row.size as i64,
                row.modified_ms,
                (row.cloud == CloudState::CloudOnly) as i64,
                row.meta.id,
                row.meta.title,
                tags,
                row.meta.notes,
                row.meta.document_date,
                row.meta.favorite as i64,
                storage_str(row.storage),
                row.text_state.as_str(),
                row.sidecar_ms,
                row.meta.sender,
                row.meta.amount,
                row.meta.currency,
                row.meta.due_date,
                row.meta.remind,
                row.meta.done,
                row.meta.snoozed,
                text_hash,
                row.catalog_ms,
                // 0: not protected, 1: protected, 2: with the library's password.
                if row.library { 2 } else { row.protected as i64 },
            ],
        )
        .map_err(db)?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO fts (rowid, name, title, tags, notes, body) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                searchable_name(&row.name),
                row.meta.title,
                // The sender is searched with the tags (#108): no column of
                // its own, so the full-text table didn't need rebuilding.
                row.meta
                    .tags
                    .iter()
                    .chain(row.meta.sender.as_ref())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" "),
                row.meta.notes,
                body
            ],
        )
        .map_err(db)?;
        tx.commit().map_err(db)
    }

    pub fn remove(&self, source_id: &str, rel_path: &str) -> Result<()> {
        self.conn
            .execute(
                "DELETE FROM fts WHERE rowid IN
                   (SELECT id FROM docs WHERE source_id = ?1 AND rel_path = ?2)",
                params![source_id, rel_path],
            )
            .map_err(db)?;
        self.conn
            .execute(
                "DELETE FROM docs WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path],
            )
            .map_err(db)?;
        Ok(())
    }

    pub fn remove_source(&self, source_id: &str) -> Result<()> {
        self.conn
            .execute(
                "DELETE FROM fts WHERE rowid IN (SELECT id FROM docs WHERE source_id = ?1)",
                [source_id],
            )
            .map_err(db)?;
        self.conn
            .execute("DELETE FROM docs WHERE source_id = ?1", [source_id])
            .map_err(db)?;
        self.conn
            .execute("DELETE FROM folders WHERE source_id = ?1", [source_id])
            .map_err(db)?;
        Ok(())
    }

    /// Removes every source not in `keep` (e.g. sources deleted while the
    /// app was closed).
    pub fn retain_sources(&self, keep: &[&str]) -> Result<()> {
        let existing: Vec<String> = {
            let mut stmt = self
                .conn
                .prepare("SELECT source_id FROM docs UNION SELECT source_id FROM folders")
                .map_err(db)?;
            stmt.query_map([], |r| r.get(0))
                .map_err(db)?
                .collect::<std::result::Result<_, _>>()
                .map_err(db)?
        };
        for id in existing.iter().filter(|id| !keep.contains(&id.as_str())) {
            self.remove_source(id)?;
        }
        Ok(())
    }

    // MARK: Reading

    /// Index stamps for every document at or below `rel_dir` (`""` = whole
    /// source), keyed by relative path.
    pub fn stamps_under(
        &self,
        source_id: &str,
        rel_dir: &str,
    ) -> Result<std::collections::HashMap<String, Stamp>> {
        let (lo, hi) = prefix_range(rel_dir);
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path, size, mtime_ms, cloud, text_state, sidecar_ms, catalog_ms FROM docs
                 WHERE source_id = ?1 AND rel_path >= ?2 AND rel_path < ?3",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, lo, hi], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    Stamp {
                        size: r.get::<_, i64>(1)? as u64,
                        modified_ms: r.get(2)?,
                        cloud: if r.get::<_, i64>(3)? != 0 {
                            CloudState::CloudOnly
                        } else {
                            CloudState::Local
                        },
                        text_state: TextState::parse(&r.get::<_, String>(4)?),
                        sidecar_ms: r.get(5)?,
                        catalog_ms: r.get(6)?,
                    },
                ))
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    pub fn search(&self, q: &SearchQuery) -> Result<Vec<Hit>> {
        let fts = fts_query(&q.text);
        let limit = if q.limit == 0 { 200 } else { q.limit } as i64;
        // The documents' conditions, then their order (`sql` from here on
        // is the WHERE clause's rest and the ORDER BY).
        let mut sql = String::new();
        if q.source_id.is_some() {
            sql.push_str(" AND d.source_id = :source");
        }
        let (tags_json, tag_count) = tag_set(&q.tags);
        if tag_count > 0 {
            sql.push_str(&tag_condition(q.tag_mode));
        }
        if q.favorites_only {
            sql.push_str(" AND d.favorite = 1");
        }
        if q.date_from.is_some() {
            sql.push_str(&format!(" AND {DOC_DATE} >= :from"));
        }
        if q.date_to.is_some() {
            sql.push_str(&format!(" AND {DOC_DATE} <= :to"));
        }
        let senders_json = serde_json::to_string(
            &q.senders
                .iter()
                .map(|s| s.to_lowercase())
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".into());
        if !q.senders.is_empty() {
            sql.push_str(" AND lower(d.sender) IN (SELECT value FROM json_each(:senders))");
        }
        if q.due_from.is_some() {
            sql.push_str(" AND d.due_date >= :due_from");
        }
        if q.due_to.is_some() {
            sql.push_str(" AND d.due_date <= :due_to");
        }
        let kinds_json = serde_json::to_string(&q.kinds).unwrap_or_else(|_| "[]".into());
        if !q.kinds.is_empty() {
            sql.push_str(" AND d.kind IN (SELECT value FROM json_each(:kinds))");
        }
        // The folder and everything below it ("" is the whole source).
        let folder = q
            .folder
            .as_deref()
            .map(|f| f.trim_matches('/').to_string())
            .filter(|f| !f.is_empty() && q.source_id.is_some());
        let below = folder.as_ref().map(|f| format!("{f}/"));
        if folder.is_some() {
            sql.push_str(" AND (d.dir = :dir OR substr(d.dir, 1, length(:below)) = :below)");
        }
        if q.by_date {
            sql.push_str(&format!(
                " ORDER BY {DOC_DATE} IS NULL, {DOC_DATE} DESC, d.name COLLATE NOCASE"
            ));
        } else if fts.is_some() {
            // Weights: name, title, tags, notes, body.
            sql.push_str(" ORDER BY bm25(fts, 8.0, 10.0, 6.0, 3.0, 1.0)");
        } else {
            sql.push_str(
                " ORDER BY d.document_date IS NULL, d.document_date DESC, d.name COLLATE NOCASE",
            );
        }
        const COLUMNS: &str = "d.source_id, d.rel_path, d.name, d.kind, d.size, d.mtime_ms, \
                               d.cloud, d.title, d.tags, d.document_date, d.favorite";
        let body = if q.skip_excerpts {
            "NULL".to_string()
        } else {
            format!("substr(fts.body, 1, {EXCERPT_FROM})")
        };
        let sql = if fts.is_some() {
            // The text (its start) only for the documents shown, for their
            // excerpts (see below).
            format!(
                "SELECT {COLUMNS}, {body}, {DETAILS}
                 FROM fts JOIN docs d ON d.id = fts.rowid WHERE fts MATCH :q AND d.id IN (
                     SELECT d.id FROM fts JOIN docs d ON d.id = fts.rowid
                     WHERE fts MATCH :q{sql} LIMIT :limit
                 ){order}",
                order = &sql[sql.find(" ORDER BY").unwrap_or(sql.len())..],
            )
        } else {
            format!("SELECT {COLUMNS}, NULL, {DETAILS} FROM docs d WHERE 1{sql} LIMIT :limit")
        };

        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![(":limit", &limit)];
        if let Some(f) = &fts {
            named.push((":q", f));
        }
        if let Some(s) = &q.source_id {
            named.push((":source", s));
        }
        if tag_count > 0 {
            named.push((":tags", &tags_json));
            if q.tag_mode == TagMode::All {
                named.push((":ntags", &tag_count));
            }
        }
        if let Some(f) = &q.date_from {
            named.push((":from", f));
        }
        if let Some(t) = &q.date_to {
            named.push((":to", t));
        }
        if !q.kinds.is_empty() {
            named.push((":kinds", &kinds_json));
        }
        if !q.senders.is_empty() {
            named.push((":senders", &senders_json));
        }
        if let Some(f) = &q.due_from {
            named.push((":due_from", f));
        }
        if let Some(t) = &q.due_to {
            named.push((":due_to", t));
        }
        if let (Some(f), Some(b)) = (&folder, &below) {
            named.push((":dir", f));
            named.push((":below", b));
        }
        let rows = stmt.query_map(named.as_slice(), hit).map_err(db)?;
        let mut hits: Vec<Hit> = rows.collect::<std::result::Result<_, _>>().map_err(db)?;
        // Excerpts made here, not by SQLite's `snippet()`: that reads each
        // document's whole text to choose one, and over long documents a
        // one-letter search took seconds (long enough to hold up the window).
        if fts.is_some() && !q.skip_excerpts {
            let words = FindQuery::words(&q.text);
            for h in &mut hits {
                h.snippet = h
                    .snippet
                    .take()
                    .and_then(|body| excerpt(&body, &words, 14, (HIGHLIGHT_START, HIGHLIGHT_END)));
            }
        }
        Ok(hits)
    }

    /// The amounts of the documents `q` finds, added up per currency
    /// (#108): every match, not just a page of them. Most-used currency
    /// first.
    pub fn totals(&self, q: &SearchQuery) -> Result<Vec<Total>> {
        let q = SearchQuery {
            limit: 1_000_000,
            skip_excerpts: true,
            by_date: false,
            ..q.clone()
        };
        Ok(add_up(
            self.search(&q)?
                .iter()
                .map(|h| (h.amount.as_deref(), h.currency.as_deref())),
        ))
    }

    // MARK: Search by meaning

    /// Documents whose text has no vectors from `model` yet, one per text:
    /// (text hash, what to embed, source id, relative path).
    pub fn meaning_wanted(&self, model: &str, limit: usize) -> Result<Vec<MeaningWanted>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT d.text_hash, d.title, f.body, d.source_id, d.rel_path
                 FROM docs d JOIN fts f ON f.rowid = d.id
                 WHERE d.text_hash IS NOT NULL AND NOT EXISTS (
                     SELECT 1 FROM meaning m WHERE m.model = ?1 AND m.text_hash = d.text_hash
                 )
                 GROUP BY d.text_hash LIMIT ?2",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![model, limit as i64], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let (text_hash, title, body, source_id, rel_path) = row.map_err(db)?;
            if let Some(input) = meaning::input(title.as_deref(), body.as_deref()) {
                out.push(MeaningWanted {
                    text_hash,
                    input,
                    source_id,
                    rel_path,
                });
            }
        }
        Ok(out)
    }

    /// Texts with vectors from `model`, and texts in all.
    pub fn meaning_progress(&self, model: &str) -> Result<(usize, usize)> {
        self.conn
            .query_row(
                "SELECT
                    (SELECT COUNT(DISTINCT d.text_hash) FROM docs d JOIN meaning m
                        ON m.model = ?1 AND m.text_hash = d.text_hash),
                    (SELECT COUNT(DISTINCT text_hash) FROM docs WHERE text_hash IS NOT NULL)",
                [model],
                |r| Ok((r.get::<_, i64>(0)? as usize, r.get::<_, i64>(1)? as usize)),
            )
            .map_err(db)
    }

    pub fn put_meaning(&self, model: &str, text_hash: &str, vectors: &Vectors) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO meaning (model, text_hash, vectors, hub)
                 VALUES (?1, ?2, ?3, ?4)",
                params![model, text_hash, vectors.as_bytes(), vectors.hub() as f64],
            )
            .map(|_| ())
            .map_err(db)
    }

    pub fn meaning_of(&self, model: &str, text_hash: &str) -> Result<Option<Vectors>> {
        let bytes: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT vectors FROM meaning WHERE model = ?1 AND text_hash = ?2",
                params![model, text_hash],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        Ok(bytes.and_then(Vectors::from_bytes))
    }

    /// The documents with this text.
    pub fn docs_with_text(&self, text_hash: &str) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT source_id, rel_path FROM docs WHERE text_hash = ?1")
            .map_err(db)?;
        let rows = stmt
            .query_map([text_hash], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// A document's text hash, if it has text.
    pub fn text_hash(&self, source_id: &str, rel_path: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT text_hash FROM docs WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)
            .map(Option::flatten)
    }

    /// Forgets vectors of texts no document has any more (and of other
    /// models).
    pub fn prune_meaning(&self, model: &str) -> Result<usize> {
        self.conn
            .execute(
                "DELETE FROM meaning WHERE model != ?1 OR text_hash NOT IN
                    (SELECT text_hash FROM docs WHERE text_hash IS NOT NULL)",
                [model],
            )
            .map_err(db)
    }

    /// Documents close in meaning to a search (#114) that its words didn't
    /// find (`exclude`), among those its filters allow, closest first.
    pub fn related(
        &self,
        q: &SearchQuery,
        model: &str,
        query: &[f32],
        exclude: &std::collections::HashSet<(String, String)>,
        limit: usize,
    ) -> Result<Vec<Hit>> {
        // Everything the filters allow (the words play no part).
        let allowed = self.search(&SearchQuery {
            text: String::new(),
            limit: 1_000_000,
            skip_excerpts: true,
            by_date: false,
            ..q.clone()
        })?;
        // Vectors and hub (meaning::Vectors::hub) by text.
        let mut vectors: std::collections::HashMap<String, (Vectors, f32)> = Default::default();
        {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT m.text_hash, m.vectors, m.hub FROM meaning m WHERE m.model = ?1
                     AND m.text_hash IN (SELECT text_hash FROM docs WHERE text_hash IS NOT NULL)",
                )
                .map_err(db)?;
            let rows = stmt
                .query_map([model], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Vec<u8>>(1)?,
                        r.get::<_, f64>(2)?,
                    ))
                })
                .map_err(db)?;
            for row in rows {
                let (hash, bytes, hub) = row.map_err(db)?;
                if let Some(v) = Vectors::from_bytes(bytes) {
                    vectors.insert(hash, (v, hub as f32));
                }
            }
        }
        let hashes = self.text_hashes()?;
        // Every allowed document with vectors is scored, less how close it
        // is to anything at all; the ones the words found are left out of
        // what's shown.
        let scored: Vec<(Hit, f32)> = allowed
            .into_iter()
            .filter_map(|h| {
                let hash = hashes.get(&(h.source_id.clone(), h.rel_path.clone()))?;
                let (v, hub) = vectors.get(hash)?;
                Some((h, v.score(query) - hub))
            })
            .collect();
        Ok(meaning::pick(scored, limit + exclude.len())
            .into_iter()
            .map(|(h, _)| h)
            .filter(|h| !exclude.contains(&(h.source_id.clone(), h.rel_path.clone())))
            .take(limit)
            .collect())
    }

    /// Every document's text hash, by source and path.
    fn text_hashes(&self) -> Result<std::collections::HashMap<(String, String), String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT source_id, rel_path, text_hash FROM docs WHERE text_hash IS NOT NULL")
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Every document with a due date (#109: Coming up, notifications).
    pub fn dated(&self) -> Result<Vec<crate::reminders::Dated>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT source_id, rel_path, name, title, sender, amount, currency, due_date,
                        remind, done, snoozed, kind, size, mtime_ms, cloud
                 FROM docs WHERE due_date IS NOT NULL AND due_date != ''",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(crate::reminders::Dated {
                    source_id: r.get(0)?,
                    rel_path: r.get(1)?,
                    name: r.get(2)?,
                    title: r.get(3)?,
                    sender: r.get(4)?,
                    amount: r.get(5)?,
                    currency: r.get(6)?,
                    due_date: r.get(7)?,
                    remind: r.get(8)?,
                    done: r.get(9)?,
                    snoozed: r.get(10)?,
                    kind: parse_kind(&r.get::<_, String>(11)?),
                    size: r.get::<_, i64>(12)? as u64,
                    modified_ms: r.get(13)?,
                    cloud: if r.get::<_, i64>(14)? != 0 {
                        CloudState::CloudOnly
                    } else {
                        CloudState::Local
                    },
                })
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Records done and "remind me later" right away (#109), so Coming up
    /// changes before the indexer has read the changed file again.
    pub fn set_doc_reminder(
        &self,
        source_id: &str,
        rel_path: &str,
        done: Option<&str>,
        snoozed: Option<&str>,
    ) -> Result<()> {
        self.conn
            .execute(
                "UPDATE docs SET done = ?3, snoozed = ?4 WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path, done, snoozed],
            )
            .map(|_| ())
            .map_err(db)
    }

    /// Senders for the From filter (#108): those matching `filter` (any
    /// part of the name, ignoring case), most documents first, at most
    /// `limit`.
    pub fn senders(&self, filter: &str, limit: usize) -> Result<Vec<TagCount>> {
        let like = format!("%{}%", filter.trim().to_lowercase().replace(['%', '_'], ""));
        let mut stmt = self
            .conn
            .prepare(
                "SELECT sender, COUNT(*) AS n FROM docs
                 WHERE sender IS NOT NULL AND lower(sender) LIKE ?1
                 GROUP BY lower(sender) ORDER BY n DESC, sender COLLATE NOCASE LIMIT ?2",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![like, limit.max(1) as i64], |r| {
                Ok(TagCount {
                    tag: r.get(0)?,
                    count: r.get(1)?,
                })
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// The documents directly in `dir` of a source that match `text` (every
    /// word, the last as a prefix, in the name, title, tags, notes or text),
    /// as relative paths. For the inbox's search field (#59).
    pub fn matching_in_folder(
        &self,
        source_id: &str,
        dir: &str,
        text: &str,
    ) -> Result<Vec<String>> {
        let Some(q) = fts_query(text) else {
            return Ok(Vec::new());
        };
        let dir = dir.trim_matches('/');
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let mut stmt = self
            .conn
            .prepare(
                "SELECT d.rel_path FROM fts JOIN docs d ON d.id = fts.rowid
                 WHERE fts MATCH :q AND d.source_id = :source
                   AND substr(d.rel_path, 1, length(:prefix)) = :prefix
                   AND instr(substr(d.rel_path, length(:prefix) + 1), '/') = 0",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(
                rusqlite::named_params! {":q": q, ":source": source_id, ":prefix": prefix},
                |r| r.get(0),
            )
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Documents whose title or file name have a word starting with each
    /// word of `text`, best first. For quick open (#105), which goes by
    /// name, not by what's written inside.
    pub fn quick_find(&self, text: &str, limit: usize) -> Result<Vec<Hit>> {
        let words: Vec<String> = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{w}\"*"))
            .collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let q = format!("{{name title}} : ({})", words.join(" "));
        let mut stmt = self
            .conn
            .prepare(
                "SELECT d.source_id, d.rel_path, d.name, d.kind, d.size, d.mtime_ms, d.cloud,
                        d.title, d.tags, d.document_date, d.favorite, NULL,
                        d.sender, d.amount, d.currency, d.due_date, d.done, d.protected
                 FROM fts JOIN docs d ON d.id = fts.rowid WHERE fts MATCH :q
                 ORDER BY bm25(fts, 8.0, 10.0, 0.0, 0.0, 0.0), d.name COLLATE NOCASE
                 LIMIT :limit",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(
                rusqlite::named_params! {":q": q, ":limit": limit.max(1) as i64},
                hit,
            )
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    // MARK: Library health (#113) and duplicates (#111)

    /// The documents a Library health row stands for, in one source or
    /// all, every one (no limit), by name.
    pub fn health_hits(&self, row: HealthRow, source_id: Option<&str>) -> Result<Vec<Hit>> {
        let cond = match row {
            HealthRow::NoText => {
                "d.text_state = 'empty' AND d.cloud = 0 AND d.kind IN ('pdf', 'image')"
            }
            HealthRow::OnlineUnknown => "d.text_state = 'cloudOnly'",
            HealthRow::NoDate => "d.document_date IS NULL",
            HealthRow::NoTags => "d.tags = '[]'",
            HealthRow::ScannerNames => "1",
            HealthRow::Locked => "d.text_state = 'locked' AND d.cloud = 0",
            HealthRow::Unreadable => "d.text_state = 'failed'",
            // A PDF with a password of its own is protected already.
            HealthRow::NotEncrypted => {
                "d.kind = 'pdf' AND d.protected = 0 AND EXISTS (
                    SELECT 1 FROM folders f WHERE f.encrypted = 1 AND f.source_id = d.source_id
                    AND (f.rel_path = ''
                         OR substr(d.rel_path, 1, length(f.rel_path) + 1) = f.rel_path || '/'))"
            }
        };
        let sql = format!(
            "SELECT d.source_id, d.rel_path, d.name, d.kind, d.size, d.mtime_ms, d.cloud,
                    d.title, d.tags, d.document_date, d.favorite, NULL, {DETAILS}
             FROM docs d WHERE {cond} AND (?1 IS NULL OR d.source_id = ?1)
             ORDER BY d.name COLLATE NOCASE"
        );
        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let hits = stmt
            .query_map(params![source_id], hit)
            .map_err(db)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db)?;
        Ok(match row {
            HealthRow::ScannerNames => hits
                .into_iter()
                .filter(|h| crate::health::scanner_name(&h.name))
                .collect(),
            _ => hits,
        })
    }

    /// How many documents each Library health row has.
    pub fn health_counts(&self, source_id: Option<&str>) -> Result<HealthCounts> {
        let count = |row| self.health_hits(row, source_id).map(|h| h.len());
        Ok(HealthCounts {
            no_text: count(HealthRow::NoText)?,
            online_unknown: count(HealthRow::OnlineUnknown)?,
            no_date: count(HealthRow::NoDate)?,
            no_tags: count(HealthRow::NoTags)?,
            scanner_names: count(HealthRow::ScannerNames)?,
            locked: count(HealthRow::Locked)?,
            unreadable: count(HealthRow::Unreadable)?,
            not_encrypted: count(HealthRow::NotEncrypted)?,
        })
    }

    /// Documents that share their size with another one (the only ones that
    /// can be exact copies), grouped by size; with `only_pdfs` (#221) only
    /// PDFs, sharing their size with another PDF.
    pub fn same_size_groups(
        &self,
        source_id: Option<&str>,
        only_pdfs: bool,
    ) -> Result<Vec<Vec<Hit>>> {
        let sql = format!(
            "SELECT d.source_id, d.rel_path, d.name, d.kind, d.size, d.mtime_ms, d.cloud,
                    d.title, d.tags, d.document_date, d.favorite, NULL, {DETAILS}
             FROM docs d
             WHERE d.size > 0 AND (?1 IS NULL OR d.source_id = ?1)
               AND (?2 = 0 OR d.kind = 'pdf') AND d.size IN (
                 SELECT size FROM docs WHERE size > 0 AND (?1 IS NULL OR source_id = ?1)
                   AND (?2 = 0 OR kind = 'pdf')
                 GROUP BY size HAVING COUNT(*) > 1)
             ORDER BY d.size, d.rel_path"
        );
        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let hits = stmt
            .query_map(params![source_id, only_pdfs], hit)
            .map_err(db)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db)?;
        let mut groups: Vec<Vec<Hit>> = Vec::new();
        for h in hits {
            match groups.last_mut() {
                Some(g) if g[0].size == h.size => g.push(h),
                _ => groups.push(vec![h]),
            }
        }
        Ok(groups)
    }

    /// Calls `f` with each document that has known text, and the text;
    /// with `only_pdfs`, each PDF.
    pub fn for_each_text(
        &self,
        source_id: Option<&str>,
        only_pdfs: bool,
        mut f: impl FnMut(Hit, &str),
    ) -> Result<()> {
        let sql = format!(
            "SELECT d.source_id, d.rel_path, d.name, d.kind, d.size, d.mtime_ms, d.cloud,
                    d.title, d.tags, d.document_date, d.favorite, NULL, {DETAILS}, f.body
             FROM docs d JOIN fts f ON f.rowid = d.id
             WHERE f.body IS NOT NULL AND (?1 IS NULL OR d.source_id = ?1)
               AND (?2 = 0 OR d.kind = 'pdf')"
        );
        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let mut rows = stmt.query(params![source_id, only_pdfs]).map_err(db)?;
        while let Some(r) = rows.next().map_err(db)? {
            let h = hit(r).map_err(db)?;
            let body: String = r.get(18).map_err(db)?;
            f(h, &body);
        }
        Ok(())
    }

    /// A folder as the index knows it: its subfolder names (only those
    /// holding documents) and the documents directly in it. For sources
    /// the phone reads through a web API, where nothing is on disk.
    pub fn list_folder(&self, source_id: &str, rel_dir: &str) -> Result<(Vec<String>, Vec<Hit>)> {
        let rel_dir = rel_dir.trim_matches('/');
        let mut stmt = self
            .conn
            .prepare(
                "SELECT source_id, rel_path, name, kind, size, mtime_ms, cloud,
                        title, tags, document_date, favorite, NULL,
                        sender, amount, currency, due_date, done, protected
                 FROM docs WHERE source_id = ?1 AND dir = ?2 ORDER BY name COLLATE NOCASE",
            )
            .map_err(db)?;
        let docs = stmt
            .query_map(params![source_id, rel_dir], hit)
            .map_err(db)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db)?;

        let (lo, hi) = prefix_range(rel_dir);
        let mut stmt = self
            .conn
            .prepare(
                "SELECT DISTINCT dir FROM docs WHERE source_id = ?1 AND dir >= ?2 AND dir < ?3",
            )
            .map_err(db)?;
        let dirs = stmt
            .query_map(params![source_id, lo, hi], |r| r.get::<_, String>(0))
            .map_err(db)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db)?;
        let prefix = if rel_dir.is_empty() {
            String::new()
        } else {
            format!("{rel_dir}/")
        };
        let mut subfolders: Vec<String> = dirs
            .iter()
            .filter_map(|d| d.strip_prefix(&prefix))
            .filter(|rest| !rest.is_empty())
            .map(|rest| rest.split('/').next().unwrap_or(rest).to_string())
            .collect();
        subfolders.sort_by_key(|n| n.to_lowercase());
        subfolders.dedup();
        Ok((subfolders, docs))
    }

    /// One document's indexed details, if it's in the index.
    pub fn document(&self, source_id: &str, rel_path: &str) -> Result<Option<DocInfo>> {
        self.conn
            .query_row(
                "SELECT name, kind, size, mtime_ms, cloud, title, tags, document_date, favorite,
                        notes, text_state, sender, amount, currency, due_date, done, protected
                 FROM docs WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path],
                |r| {
                    let tags: String = r.get(6)?;
                    Ok(DocInfo {
                        hit: Hit {
                            source_id: source_id.into(),
                            rel_path: rel_path.into(),
                            name: r.get(0)?,
                            kind: parse_kind(&r.get::<_, String>(1)?),
                            size: r.get::<_, i64>(2)? as u64,
                            modified_ms: r.get(3)?,
                            cloud: if r.get::<_, i64>(4)? != 0 {
                                CloudState::CloudOnly
                            } else {
                                CloudState::Local
                            },
                            title: r.get(5)?,
                            tags: tags_from_json(&tags),
                            document_date: r.get(7)?,
                            favorite: r.get::<_, i64>(8)? != 0,
                            snippet: None,
                            sender: r.get(11)?,
                            amount: r.get(12)?,
                            currency: r.get(13)?,
                            due_date: r.get(14)?,
                            done: r.get(15)?,
                            protected: r.get::<_, i64>(16)? != 0,
                            library: r.get::<_, i64>(16)? == 2,
                        },
                        notes: r.get(9)?,
                        text_state: TextState::parse(&r.get::<_, String>(10)?),
                    })
                },
            )
            .optional()
            .map_err(db)
    }

    /// Tags for the tag filter: those matching `filter` (tags starting with
    /// it first, then a word in them starting with it, then containing it;
    /// more-used first), leaving out the selected ones. With `All` and a
    /// selection, the counts are of documents that also have every
    /// selected tag, and tags no such document has are left out.
    pub fn tag_suggestions(
        &self,
        filter: &str,
        selected: &[String],
        mode: TagMode,
        limit: usize,
    ) -> Result<TagList> {
        let (tags_json, tag_count) = tag_set(selected);
        let narrowed = mode == TagMode::All && tag_count > 0;
        let mut sql = String::from(
            "SELECT MIN(t.value), COUNT(DISTINCT d.id) FROM docs d, json_each(d.tags) t WHERE 1",
        );
        if narrowed {
            sql.push_str(&tag_condition(TagMode::All));
        }
        sql.push_str(" GROUP BY lower(t.value)");
        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = Vec::new();
        if narrowed {
            named.push((":tags", &tags_json));
            named.push((":ntags", &tag_count));
        }
        let all = stmt
            .query_map(named.as_slice(), |r| {
                Ok(TagCount {
                    tag: r.get(0)?,
                    count: r.get(1)?,
                })
            })
            .map_err(db)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db)?;

        let chosen: Vec<String> = selected.iter().map(|t| t.to_lowercase()).collect();
        let needle = filter.trim().to_lowercase();
        let mut ranked: Vec<(u8, TagCount)> = all
            .into_iter()
            .filter(|t| !chosen.contains(&t.tag.to_lowercase()))
            .filter_map(|t| tag_rank(&t.tag, &needle).map(|rank| (rank, t)))
            .collect();
        ranked.sort_by(|(ra, a), (rb, b)| {
            ra.cmp(rb)
                .then(b.count.cmp(&a.count))
                .then_with(|| a.tag.to_lowercase().cmp(&b.tag.to_lowercase()))
        });
        Ok(TagList {
            matching: ranked.len(),
            tags: ranked.into_iter().take(limit).map(|(_, t)| t).collect(),
        })
    }

    // MARK: Folders

    /// Records a folder's details (`None` or empty: forget them).
    pub fn set_folder(
        &self,
        source_id: &str,
        rel_path: &str,
        info: Option<&FolderInfo>,
    ) -> Result<()> {
        let rel_path = rel_path.trim_matches('/');
        match info.filter(|i| !i.is_empty()) {
            Some(i) => self.conn.execute(
                "INSERT INTO folders (source_id, rel_path, favorite, encrypted)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (source_id, rel_path) DO UPDATE SET favorite = excluded.favorite,
                    encrypted = excluded.encrypted",
                params![source_id, rel_path, i.favorite, i.encrypted],
            ),
            None => self.conn.execute(
                "DELETE FROM folders WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path],
            ),
        }
        .map_err(db)?;
        Ok(())
    }

    /// Folders with details at or below `rel_dir`.
    pub fn folders_under(&self, source_id: &str, rel_dir: &str) -> Result<Vec<String>> {
        let rel_dir = rel_dir.trim_matches('/');
        let (lo, hi) = prefix_range(rel_dir);
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path FROM folders WHERE source_id = ?1
                 AND (rel_path = ?2 OR (rel_path >= ?3 AND rel_path < ?4))",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, rel_dir, lo, hi], |r| r.get(0))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Replaces what is known about the folders at or below `rel_dir` with
    /// `found` (after a complete pass over them). Whether anything changed.
    pub fn replace_folders_under(
        &self,
        source_id: &str,
        rel_dir: &str,
        found: &[(String, FolderInfo)],
    ) -> Result<bool> {
        let before = self.folder_infos_under(source_id, rel_dir)?;
        let mut changed = before.len() != found.len();
        for (rel, _) in &before {
            if !found.iter().any(|(r, _)| r == rel) {
                self.set_folder(source_id, rel, None)?;
                changed = true;
            }
        }
        for (rel, info) in found {
            let now = (info.favorite, info.encrypted);
            changed |= !before.iter().any(|(r, was)| r == rel && *was == now);
            self.set_folder(source_id, rel, Some(info))?;
        }
        Ok(changed)
    }

    /// The folders at or below `rel_dir` with their (favorite, encrypted).
    fn folder_infos_under(
        &self,
        source_id: &str,
        rel_dir: &str,
    ) -> Result<Vec<(String, (bool, bool))>> {
        let rel_dir = rel_dir.trim_matches('/');
        let (lo, hi) = prefix_range(rel_dir);
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path, favorite, encrypted FROM folders WHERE source_id = ?1
                 AND (rel_path = ?2 OR (rel_path >= ?3 AND rel_path < ?4))",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, rel_dir, lo, hi], |r| {
                Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Every folder kept encrypted (#183): source id and relative path.
    pub fn encrypted_folders(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT source_id, rel_path FROM folders WHERE encrypted = 1
                 ORDER BY source_id, rel_path COLLATE NOCASE",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Every document at or below `rel_dir`, by path.
    pub fn hits_under(&self, source_id: &str, rel_dir: &str) -> Result<Vec<Hit>> {
        let (lo, hi) = prefix_range(rel_dir);
        let sql = format!(
            "SELECT d.source_id, d.rel_path, d.name, d.kind, d.size, d.mtime_ms, d.cloud,
                    d.title, d.tags, d.document_date, d.favorite, NULL, {DETAILS}
             FROM docs d WHERE d.source_id = ?1 AND d.rel_path >= ?2 AND d.rel_path < ?3
             ORDER BY d.rel_path"
        );
        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, lo, hi], hit)
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Every favorite folder: source id and relative path, by path.
    pub fn favorite_folders(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT source_id, rel_path FROM folders WHERE favorite = 1
                 ORDER BY source_id, rel_path COLLATE NOCASE",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Every document with any of `tags` (ignoring case): source id,
    /// relative path and whether it is online-only.
    pub fn documents_with_tags(
        &self,
        tags: &[String],
    ) -> Result<Vec<(String, String, CloudState)>> {
        let (tags_json, n) = tag_set(tags);
        if n == 0 {
            return Ok(Vec::new());
        }
        let sql = format!(
            "SELECT d.source_id, d.rel_path, d.cloud FROM docs d WHERE 1{} ORDER BY d.source_id, d.rel_path",
            tag_condition(TagMode::Any)
        );
        let mut stmt = self.conn.prepare(&sql).map_err(db)?;
        let rows = stmt
            .query_map(rusqlite::named_params! { ":tags": tags_json }, |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    if r.get::<_, i64>(2)? != 0 {
                        CloudState::CloudOnly
                    } else {
                        CloudState::Local
                    },
                ))
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// A document's indexed body text (from the file, the catalog or its
    /// sidecar), if any. Never reads the file itself.
    pub fn document_text(&self, source_id: &str, rel_path: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT f.body FROM fts f JOIN docs d ON d.id = f.rowid
                 WHERE d.source_id = ?1 AND d.rel_path = ?2",
                params![source_id, rel_path],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()
            .map(Option::flatten)
            .map_err(db)
    }

    /// A document's details as indexed (for online-only files, where the
    /// file itself can't be read without downloading it).
    pub fn doc_meta(&self, source_id: &str, rel_path: &str) -> Result<Option<DocMeta>> {
        self.conn
            .query_row(
                "SELECT doc_id, title, tags, notes, document_date, favorite,
                        sender, amount, currency, due_date, remind, done, snoozed FROM docs
                 WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path],
                |r| {
                    let tags: String = r.get(2)?;
                    Ok(DocMeta {
                        id: r.get(0)?,
                        title: r.get(1)?,
                        tags: tags_from_json(&tags),
                        notes: r.get(3)?,
                        document_date: r.get(4)?,
                        favorite: r.get::<_, i64>(5)? != 0,
                        sender: r.get(6)?,
                        amount: r.get(7)?,
                        currency: r.get(8)?,
                        due_date: r.get(9)?,
                        remind: r.get(10)?,
                        done: r.get(11)?,
                        snoozed: r.get(12)?,
                    })
                },
            )
            .optional()
            .map_err(db)
    }

    /// Records a document's new star right away, so lists show it before the
    /// indexer has read the changed file again.
    pub fn set_doc_favorite(&self, source_id: &str, rel_path: &str, favorite: bool) -> Result<()> {
        self.conn
            .execute(
                "UPDATE docs SET favorite = ?3 WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path, favorite as i64],
            )
            .map(|_| ())
            .map_err(db)
    }

    pub fn tags(&self) -> Result<Vec<TagCount>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT value, COUNT(*) FROM docs, json_each(docs.tags)
                 GROUP BY value COLLATE NOCASE ORDER BY value COLLATE NOCASE",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(TagCount {
                    tag: r.get(0)?,
                    count: r.get(1)?,
                })
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    pub fn stats(&self) -> Result<IndexStats> {
        self.conn
            .query_row(
                "SELECT COUNT(*),
                        SUM(text_state IN ('extracted', 'catalog', 'sidecar')),
                        SUM(text_state IN ('empty', 'unsupported', 'failed')),
                        SUM(text_state = 'cloudOnly'),
                        SUM(favorite)
                 FROM docs",
                [],
                |r| {
                    Ok(IndexStats {
                        documents: r.get(0)?,
                        with_text: r.get::<_, Option<u32>>(1)?.unwrap_or(0),
                        without_text: r.get::<_, Option<u32>>(2)?.unwrap_or(0),
                        cloud_only_unindexed: r.get::<_, Option<u32>>(3)?.unwrap_or(0),
                        favorites: r.get::<_, Option<u32>>(4)?.unwrap_or(0),
                    })
                },
            )
            .map_err(db)
    }

    /// Folders that hold documents similar to `text` (sharing its most
    /// telling words), best first, as (source id, folder, matching
    /// documents). Folders under `exclude` (source id, folder) are skipped,
    /// e.g. the inbox itself.
    pub fn similar_folders(
        &self,
        text: &str,
        exclude: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String, usize)>> {
        let words = telling_words(text, 40);
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let query = words
            .iter()
            .map(|w| format!("\"{w}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        let mut stmt = self
            .conn
            .prepare(
                "SELECT d.source_id, d.dir FROM fts JOIN docs d ON d.id = fts.rowid
                 WHERE fts MATCH ?1 ORDER BY bm25(fts, 8.0, 10.0, 6.0, 3.0, 1.0) LIMIT 60",
            )
            .map_err(db)?;
        let rows: Vec<(String, String)> = stmt
            .query_map([query], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?
            .collect::<std::result::Result<_, _>>()
            .map_err(db)?;
        let mut counts: Vec<(String, String, usize)> = Vec::new();
        for (source, dir) in rows {
            if let Some((xs, xd)) = exclude
                && source == xs
                && (dir == xd || dir.starts_with(&format!("{xd}/")) || xd.is_empty())
            {
                continue;
            }
            match counts
                .iter_mut()
                .find(|(s, d, _)| *s == source && *d == dir)
            {
                Some(entry) => entry.2 += 1,
                None => counts.push((source, dir, 1)),
            }
        }
        // Stable sort keeps rank order among equal counts.
        counts.sort_by_key(|a| std::cmp::Reverse(a.2));
        counts.truncate(limit);
        Ok(counts)
    }

    /// The filed documents most like `text` (#112), best first: how the
    /// person titled, tagged and filed them is what inbox suggestions learn
    /// from. Leaves out `exclude` (the inbox folder and below).
    pub fn similar_docs(
        &self,
        text: &str,
        exclude: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<SimilarDoc>> {
        let words = telling_words(text, 40);
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let query = words
            .iter()
            .map(|w| format!("\"{w}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        let mut stmt = self
            .conn
            .prepare(
                "SELECT d.source_id, d.dir, d.name, d.title, d.tags, d.sender
                 FROM fts JOIN docs d ON d.id = fts.rowid
                 WHERE fts MATCH ?1 ORDER BY bm25(fts, 8.0, 10.0, 6.0, 3.0, 1.0) LIMIT 60",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([query], |r| {
                let tags: String = r.get(4)?;
                Ok(SimilarDoc {
                    source_id: r.get(0)?,
                    dir: r.get(1)?,
                    name: r.get(2)?,
                    title: r.get(3)?,
                    tags: tags_from_json(&tags),
                    sender: r.get(5)?,
                })
            })
            .map_err(db)?;
        let mut out = Vec::new();
        for row in rows {
            let doc = row.map_err(db)?;
            if let Some((xs, xd)) = exclude
                && doc.source_id == xs
                && (xd.is_empty() || doc.dir == xd || doc.dir.starts_with(&format!("{xd}/")))
            {
                continue;
            }
            out.push(doc);
            if out.len() >= limit {
                break;
            }
        }
        Ok(out)
    }

    /// Every folder that holds documents, and the folders above them, as
    /// (source id, folder), sorted.
    pub fn folders(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT source_id, dir FROM docs")
            .map_err(db)?;
        let rows: Vec<(String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?
            .collect::<std::result::Result<_, _>>()
            .map_err(db)?;
        let mut all = std::collections::BTreeSet::new();
        for (source, dir) in rows {
            let mut d = dir.as_str();
            loop {
                all.insert((source.clone(), d.to_string()));
                match d.rsplit_once('/') {
                    Some((parent, _)) => d = parent,
                    None if !d.is_empty() => d = "",
                    None => break,
                }
            }
        }
        Ok(all.into_iter().collect())
    }

    /// Tags by how often they're used, most used first.
    pub fn top_tags(&self, limit: usize) -> Result<Vec<String>> {
        let mut tags = self.tags()?;
        tags.sort_by_key(|a| std::cmp::Reverse(a.count));
        Ok(tags.into_iter().take(limit).map(|t| t.tag).collect())
    }

    /// Documents of exactly `size` bytes, as (source id, relative path).
    /// Used to find files that were moved or renamed outside Rupert.
    pub fn find_by_size(&self, size: u64) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT source_id, rel_path FROM docs WHERE size = ?1")
            .map_err(db)?;
        let rows = stmt
            .query_map([size as i64], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Online-only documents of a source whose text is still unknown and
    /// could be read if downloaded (PDFs and plain text, up to `max_size`).
    pub fn download_candidates(&self, source_id: &str, max_size: u64) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path FROM docs
                 WHERE source_id = ?1 AND cloud = 1 AND text_state = 'cloudOnly'
                   AND kind IN ('pdf', 'text') AND size <= ?2
                 ORDER BY rel_path",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, max_size as i64], |r| r.get(0))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// From here on this connection shows no protected PDFs (#183): none of
    /// its queries find them. For the assistant with a cloud model; only
    /// [`Self::protected_docs`] still names them.
    pub fn hide_protected(&self) -> Result<()> {
        // A temporary view comes before the table of the same name.
        self.conn
            .execute_batch(
                "CREATE TEMP VIEW IF NOT EXISTS docs AS
                 SELECT * FROM main.docs WHERE protected = 0;",
            )
            .map_err(db)
    }

    /// The protected PDFs on this computer whose password isn't known
    /// (#183): source id and relative path.
    pub fn locked_docs(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT source_id, rel_path FROM docs
                 WHERE text_state = 'locked' AND cloud = 0 ORDER BY source_id, rel_path",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// The online-only ones with the library's password whose catalog entry
    /// couldn't be opened (yet): source id and relative path.
    pub fn locked_online_docs(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT source_id, rel_path FROM docs
                 WHERE text_state = 'locked' AND cloud = 1 AND protected = 2
                 ORDER BY source_id, rel_path",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Every protected PDF (#183): source id and relative path.
    pub fn protected_docs(&self) -> Result<std::collections::HashSet<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT source_id, rel_path FROM main.docs WHERE protected != 0")
            .map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// The online-only PDFs of a source up to `max_size`, whatever is known
    /// of their text: candidates for downloading to make a kept picture.
    pub fn online_pdfs(&self, source_id: &str, max_size: u64) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path FROM docs
                 WHERE source_id = ?1 AND cloud = 1 AND kind = 'pdf' AND size <= ?2
                 ORDER BY rel_path",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, max_size as i64], |r| r.get(0))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// The PDFs of a source that are on this computer (not online-only),
    /// for making their kept pictures.
    pub fn local_pdfs(&self, source_id: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path FROM docs
                 WHERE source_id = ?1 AND cloud = 0 AND kind = 'pdf'
                 ORDER BY rel_path",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id], |r| r.get(0))
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }

    /// Where a document's indexed text came from, if it is indexed.
    pub fn text_state(&self, source_id: &str, rel_path: &str) -> Result<Option<TextState>> {
        self.conn
            .query_row(
                "SELECT text_state FROM docs WHERE source_id = ?1 AND rel_path = ?2",
                params![source_id, rel_path],
                |r| Ok(TextState::parse(&r.get::<_, String>(0)?)),
            )
            .optional()
            .map_err(db)
    }

    /// Indexed metadata for the files directly in a folder, for showing
    /// titles and tags in the file list.
    pub fn folder_meta(
        &self,
        source_id: &str,
        rel_dir: &str,
    ) -> Result<std::collections::HashMap<String, FolderMeta>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT rel_path, title, tags, favorite, document_date,
                        sender, amount, currency, due_date, done, protected FROM docs
                 WHERE source_id = ?1 AND dir = ?2",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![source_id, rel_dir.trim_matches('/')], |r| {
                let tags: String = r.get(2)?;
                Ok((
                    r.get::<_, String>(0)?,
                    FolderMeta {
                        title: r.get(1)?,
                        tags: tags_from_json(&tags),
                        favorite: r.get::<_, i64>(3)? != 0,
                        document_date: r.get(4)?,
                        sender: r.get(5)?,
                        amount: r.get(6)?,
                        currency: r.get(7)?,
                        due_date: r.get(8)?,
                        done: r.get(9)?,
                        protected: r.get::<_, i64>(10)? != 0,
                        library: r.get::<_, i64>(10)? == 2,
                    },
                ))
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<_, _>>().map_err(db)
    }
}

/// Brings an index at `version` up to date without throwing it away, when
/// the tables haven't changed. `false` if it has to be rebuilt.
fn upgrade(conn: &Connection, version: i32) -> Result<bool> {
    match version {
        // 4 → 5: text extraction no longer cuts off pages shown turned
        // (`/Rotate`). 5 → 6: extracted text keeps page breaks (#106).
        // Marking every local PDF as changed makes the next pass read them
        // again (and refresh their catalog entries); search keeps working
        // meanwhile. Online-only PDFs can't be read; theirs stays as the
        // catalog has it.
        // 6 → 7: who it's from, amount and due date (#108). No document has
        // them yet, so empty columns are all it takes. 7 → 8: how early to
        // remind, done and "remind me later" (#109), the same way.
        // 8 → 9: search by meaning (#114): the text's hash, worked out
        // here from the text already indexed, and a table of vectors.
        // 9 → 10: when the phone last read each catalog entry (#176); empty
        // until then, so it reads each entry once more.
        // 10 → 11: protected PDFs (#183): read the PDFs whose text couldn't
        // be read once more, to tell which of them only need a password.
        // 11 → 12: folders kept encrypted (#183); the next full pass, at the
        // start, finds them.
        4..=11 => {
            if version < 6 {
                conn.execute(
                    "UPDATE docs SET mtime_ms = -1 WHERE kind = 'pdf' AND cloud = 0",
                    [],
                )
                .map_err(db)?;
            }
            let have: Vec<String> = conn
                .prepare("SELECT name FROM pragma_table_info('docs')")
                .and_then(|mut st| {
                    st.query_map([], |r| r.get::<_, String>(0))?
                        .collect::<std::result::Result<_, _>>()
                })
                .map_err(db)?;
            for col in [
                "sender",
                "amount",
                "currency",
                "due_date",
                "remind",
                "done",
                "snoozed",
                "text_hash",
            ] {
                if !have.iter().any(|c| c == col) {
                    conn.execute_batch(&format!("ALTER TABLE docs ADD COLUMN {col} TEXT;"))
                        .map_err(db)?;
                }
            }
            if !have.iter().any(|c| c == "text_hash") {
                fill_text_hashes(conn)?;
            }
            if !have.iter().any(|c| c == "catalog_ms") {
                conn.execute_batch("ALTER TABLE docs ADD COLUMN catalog_ms INTEGER;")
                    .map_err(db)?;
            }
            if !have.iter().any(|c| c == "protected") {
                conn.execute_batch(
                    "ALTER TABLE docs ADD COLUMN protected INTEGER NOT NULL DEFAULT 0;
                     UPDATE docs SET mtime_ms = -1 WHERE kind = 'pdf' AND cloud = 0
                        AND text_state IN ('failed', 'sidecar', 'catalog');",
                )
                .map_err(db)?;
            }
            let folder_cols: Vec<String> = conn
                .prepare("SELECT name FROM pragma_table_info('folders')")
                .and_then(|mut st| {
                    st.query_map([], |r| r.get::<_, String>(0))?
                        .collect::<std::result::Result<_, _>>()
                })
                .map_err(db)?;
            if !folder_cols.is_empty() && !folder_cols.iter().any(|c| c == "encrypted") {
                conn.execute_batch(
                    "ALTER TABLE folders ADD COLUMN encrypted INTEGER NOT NULL DEFAULT 0;",
                )
                .map_err(db)?;
            }
            conn.execute_batch(SCHEMA).map_err(db)?;
            conn.pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(db)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Works out every document's text hash from its indexed title and text
/// (upgrading to schema 9).
fn fill_text_hashes(conn: &Connection) -> Result<()> {
    let rows: Vec<(i64, Option<String>, Option<String>)> = conn
        .prepare("SELECT d.id, d.title, f.body FROM docs d JOIN fts f ON f.rowid = d.id")
        .and_then(|mut st| {
            st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<std::result::Result<_, _>>()
        })
        .map_err(db)?;
    let tx = conn.unchecked_transaction().map_err(db)?;
    for (id, title, body) in rows {
        if let Some(input) = meaning::input(title.as_deref(), body.as_deref()) {
            tx.execute(
                "UPDATE docs SET text_hash = ?2 WHERE id = ?1",
                params![id, meaning::text_hash(&input)],
            )
            .map_err(db)?;
        }
    }
    tx.commit().map_err(db)
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS docs (
    id INTEGER PRIMARY KEY,
    source_id TEXT NOT NULL,
    rel_path TEXT NOT NULL,
    dir TEXT NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    size INTEGER NOT NULL,
    mtime_ms INTEGER,
    cloud INTEGER NOT NULL,
    doc_id TEXT,
    title TEXT,
    tags TEXT NOT NULL DEFAULT '[]',
    notes TEXT,
    document_date TEXT,
    favorite INTEGER NOT NULL DEFAULT 0,
    storage TEXT NOT NULL,
    text_state TEXT NOT NULL,
    sidecar_ms INTEGER,
    catalog_ms INTEGER,
    sender TEXT,
    amount TEXT,
    currency TEXT,
    due_date TEXT,
    remind TEXT,
    done TEXT,
    snoozed TEXT,
    -- meaning::text_hash of its title and text, if it has text (#114).
    text_hash TEXT,
    protected INTEGER NOT NULL DEFAULT 0,
    UNIQUE (source_id, rel_path)
);
CREATE INDEX IF NOT EXISTS docs_dir ON docs (source_id, dir);
CREATE TABLE IF NOT EXISTS folders (
    source_id TEXT NOT NULL,
    rel_path TEXT NOT NULL,
    favorite INTEGER NOT NULL DEFAULT 0,
    encrypted INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (source_id, rel_path)
);
CREATE INDEX IF NOT EXISTS docs_size ON docs (size);
CREATE INDEX IF NOT EXISTS docs_text_hash ON docs (text_hash);
-- Search by meaning (#114): vectors by the text they were made from, so
-- moved, renamed and duplicate documents share them.
CREATE TABLE IF NOT EXISTS meaning (
    model TEXT NOT NULL,
    text_hash TEXT NOT NULL,
    vectors BLOB NOT NULL,
    -- meaning::Vectors::hub: how close the text is to anything at all.
    hub REAL NOT NULL,
    PRIMARY KEY (model, text_hash)
);
CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5 (
    name, title, tags, notes, body,
    tokenize = 'unicode61 remove_diacritics 2',
    prefix = '2 3'
);
";

// MARK: - Helpers

fn db(e: rusqlite::Error) -> Error {
    Error::Index(e.to_string())
}

/// `[lo, hi)` covering every path at or below `dir`.
fn prefix_range(dir: &str) -> (String, String) {
    let dir = dir.trim_matches('/');
    if dir.is_empty() {
        (String::new(), "\u{10FFFF}".into())
    } else {
        // '/' + 1 == '0', so "a/" ≤ x < "a0" is everything inside "a/".
        (format!("{dir}/"), format!("{dir}0"))
    }
}

/// Splits file names on separators so "2025-10-30_Invoice.pdf" matches
/// "invoice" and "2025".
fn searchable_name(name: &str) -> String {
    name.replace(['_', '-', '.', '(', ')', '[', ']'], " ")
}

/// Turns what the user typed into an FTS5 query: every word must match, the
/// last one as a prefix (search-as-you-type). `None` for an empty query.
/// The words of `text` most likely to identify what it's about: longer
/// words that aren't numbers or common filler, most frequent first.
fn telling_words(text: &str, n: usize) -> Vec<String> {
    const STOP: &[&str] = &[
        "this",
        "that",
        "with",
        "from",
        "your",
        "have",
        "will",
        "they",
        "their",
        "there",
        "which",
        "were",
        "been",
        "what",
        "when",
        "where",
        "would",
        "could",
        "should",
        "about",
        "these",
        "those",
        "other",
        "into",
        "than",
        "then",
        "them",
        "page",
        "date",
        "please",
        "thank",
        "dear",
        "sincerely",
        "regards",
        "total",
        "amount",
        "number",
        "phone",
        "email",
        "only",
        "also",
        "more",
        "such",
        "each",
        "upon",
        "must",
        "does",
        "Sehr",
        "geehrte",
        "nicht",
        "eine",
        "einen",
        "einer",
        "oder",
        "sind",
        "wird",
        "werden",
        "para",
        "como",
        "esta",
        "este",
        "pero",
        "sobre",
    ];
    let mut counts: Vec<(String, usize)> = Vec::new();
    for raw in text.split(|c: char| !c.is_alphanumeric()) {
        let w = raw.to_lowercase();
        if w.chars().count() < 4
            || w.chars().any(|c| c.is_ascii_digit())
            || STOP.iter().any(|s| s.eq_ignore_ascii_case(&w))
        {
            continue;
        }
        match counts.iter_mut().find(|(x, _)| *x == w) {
            Some(e) => e.1 += 1,
            None => counts.push((w, 1)),
        }
        if counts.len() > 2000 {
            break;
        }
    }
    counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    counts.into_iter().take(n).map(|(w, _)| w).collect()
}

pub fn fts_query(text: &str) -> Option<String> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\""))
        .collect();
    if words.is_empty() {
        return None;
    }
    let mut q = words.join(" ");
    q.push('*');
    Some(q)
}

fn kind_str(k: FileKind) -> &'static str {
    match k {
        FileKind::Pdf => "pdf",
        FileKind::Image => "image",
        FileKind::Office => "office",
        FileKind::Text => "text",
        FileKind::Email => "email",
        FileKind::Other => "other",
    }
}

fn parse_kind(s: &str) -> FileKind {
    match s {
        "pdf" => FileKind::Pdf,
        "image" => FileKind::Image,
        "office" => FileKind::Office,
        "text" => FileKind::Text,
        "email" => FileKind::Email,
        _ => FileKind::Other,
    }
}

/// Selected tags as a JSON array for SQL (lowercased, without repeats),
/// and how many there are.
fn tag_set(tags: &[String]) -> (String, i64) {
    let mut set: Vec<String> = tags
        .iter()
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    set.sort();
    set.dedup();
    let n = set.len() as i64;
    (
        serde_json::to_string(&set).unwrap_or_else(|_| "[]".into()),
        n,
    )
}

/// SQL limiting `d` to documents with the tags in `:tags` (`:ntags` of them).
fn tag_condition(mode: TagMode) -> String {
    let matching =
        "FROM json_each(d.tags) WHERE lower(value) IN (SELECT value FROM json_each(:tags))";
    match mode {
        TagMode::Any => format!(" AND EXISTS (SELECT 1 {matching})"),
        TagMode::All => format!(" AND (SELECT COUNT(DISTINCT lower(value)) {matching}) = :ntags"),
    }
}

/// How well a tag matches the filter text (lower is better), or `None`.
fn tag_rank(tag: &str, needle: &str) -> Option<u8> {
    if needle.is_empty() {
        return Some(0);
    }
    let tag = tag.to_lowercase();
    if tag.starts_with(needle) {
        Some(0)
    } else if tag
        .match_indices(needle)
        .any(|(i, _)| tag[..i].ends_with(|c: char| !c.is_alphanumeric()))
    {
        Some(1)
    } else if tag.contains(needle) {
        Some(2)
    } else {
        None
    }
}

/// A document's tags as the index keeps them (JSON), each once: an entry
/// written before tags were made unique on reading may hold one twice.
fn tags_from_json(json: &str) -> Vec<String> {
    crate::meta::unique_tags(serde_json::from_str::<Vec<String>>(json).unwrap_or_default())
}

/// The details from #108, after a search-style row's snippet.
const DETAILS: &str = "d.sender, d.amount, d.currency, d.due_date, d.done, d.protected";

/// A search-style row: source_id, rel_path, name, kind, size, mtime_ms,
/// cloud, title, tags, document_date, favorite, snippet, then sender,
/// amount, currency, due_date, done, protected.
fn hit(r: &rusqlite::Row) -> rusqlite::Result<Hit> {
    let tags: String = r.get(8)?;
    Ok(Hit {
        source_id: r.get(0)?,
        rel_path: r.get(1)?,
        name: r.get(2)?,
        kind: parse_kind(&r.get::<_, String>(3)?),
        size: r.get::<_, i64>(4)? as u64,
        modified_ms: r.get(5)?,
        cloud: if r.get::<_, i64>(6)? != 0 {
            CloudState::CloudOnly
        } else {
            CloudState::Local
        },
        title: r.get(7)?,
        tags: tags_from_json(&tags),
        document_date: r.get(9)?,
        favorite: r.get::<_, i64>(10)? != 0,
        snippet: r.get(11)?,
        sender: r.get(12)?,
        amount: r.get(13)?,
        currency: r.get(14)?,
        due_date: r.get(15)?,
        done: r.get(16)?,
        protected: r.get::<_, i64>(17)? != 0,
        library: r.get::<_, i64>(17)? == 2,
    })
}

/// Adds up amounts ("1240.50") per currency, exactly (in cents; Rupert
/// keeps at most two decimals). Amounts that don't read as one are skipped.
pub fn add_up<'a>(
    amounts: impl IntoIterator<Item = (Option<&'a str>, Option<&'a str>)>,
) -> Vec<Total> {
    let mut sums: Vec<(Option<String>, i128, usize)> = Vec::new();
    for (amount, currency) in amounts {
        let Some(cents) = amount.and_then(cents) else {
            continue;
        };
        let currency = currency.map(str::to_string);
        match sums.iter_mut().find(|(c, _, _)| *c == currency) {
            Some(e) => {
                e.1 += cents;
                e.2 += 1;
            }
            None => sums.push((currency, cents, 1)),
        }
    }
    sums.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    sums.into_iter()
        .map(|(currency, cents, count)| Total {
            currency,
            amount: format!(
                "{}{}.{:02}",
                if cents < 0 { "-" } else { "" },
                cents.abs() / 100,
                cents.abs() % 100
            ),
            count,
        })
        .collect()
}

/// "1240.5" → 124050 cents.
fn cents(amount: &str) -> Option<i128> {
    let (neg, digits) = match amount.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, amount),
    };
    let (int, dec) = digits.split_once('.').unwrap_or((digits, ""));
    if int.is_empty()
        || dec.len() > 2
        || !(int.chars().chain(dec.chars()).all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let value = int.parse::<i128>().ok()? * 100 + format!("{dec:0<2}").parse::<i128>().ok()?;
    Some(if neg { -value } else { value })
}

fn storage_str(s: Storage) -> &'static str {
    match s {
        Storage::Embedded => "embedded",
        Storage::Sidecar => "sidecar",
        Storage::None => "none",
    }
}

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    fn row(path: &str, title: Option<&str>, tags: &[&str], favorite: bool) -> DocRow {
        DocRow {
            source_id: "s".into(),
            rel_path: path.into(),
            name: path.rsplit('/').next().unwrap().into(),
            kind: FileKind::Pdf,
            size: 10,
            modified_ms: Some(1),
            cloud: CloudState::Local,
            meta: DocMeta {
                title: title.map(Into::into),
                tags: tags.iter().map(|t| t.to_string()).collect(),
                favorite,
                ..Default::default()
            },
            storage: Storage::Embedded,
            text_state: TextState::Extracted,
            sidecar_ms: None,
            catalog_ms: None,
            protected: false,
            library: false,
        }
    }

    #[test]
    fn sender_amount_and_due_date_filter_search_and_add_up() {
        let idx = Index::open_in_memory().unwrap();
        let bill = |path: &str,
                    sender: &str,
                    amount: Option<&str>,
                    cur: Option<&str>,
                    due: Option<&str>| {
            let mut r = row(path, None, &[], false);
            r.meta.sender = Some(sender.into());
            r.meta.amount = amount.map(Into::into);
            r.meta.currency = cur.map(Into::into);
            r.meta.due_date = due.map(Into::into);
            r
        };
        for r in [
            bill(
                "a.pdf",
                "City Electric",
                Some("120.50"),
                Some("EUR"),
                Some("2026-12-01"),
            ),
            bill(
                "b.pdf",
                "city electric",
                Some("79.5"),
                Some("EUR"),
                Some("2026-11-01"),
            ),
            bill("c.pdf", "Allianz", Some("1200"), Some("USD"), None),
            bill("d.pdf", "Allianz", None, None, Some("2027-01-15")),
        ] {
            idx.upsert(&r, Some("text")).unwrap();
        }
        let q = |senders: &[&str], from: Option<&str>| SearchQuery {
            senders: senders.iter().map(|s| s.to_string()).collect(),
            due_from: from.map(Into::into),
            ..Default::default()
        };
        let hits = idx.search(&q(&["CITY ELECTRIC"], None)).unwrap();
        let mut found = names(&hits);
        found.sort();
        assert_eq!(found, ["a.pdf", "b.pdf"]);
        let hits = idx.search(&q(&[], Some("2026-11-15"))).unwrap();
        let mut due = names(&hits);
        due.sort();
        assert_eq!(due, ["a.pdf", "d.pdf"]);
        // The sender is found by text too, and the hit carries the details.
        let hits = idx.search(&query("allianz")).unwrap();
        assert_eq!(hits.len(), 2);
        assert!(
            hits.iter().any(
                |h| h.amount.as_deref() == Some("1200") && h.currency.as_deref() == Some("USD")
            )
        );
        // Totals per currency, exactly.
        let totals = idx.totals(&SearchQuery::default()).unwrap();
        assert_eq!(
            totals,
            [
                Total {
                    currency: Some("EUR".into()),
                    amount: "200.00".into(),
                    count: 2
                },
                Total {
                    currency: Some("USD".into()),
                    amount: "1200.00".into(),
                    count: 1
                },
            ]
        );
        let senders = idx.senders("", 10).unwrap();
        assert_eq!(senders.iter().map(|s| s.count).collect::<Vec<_>>(), [2, 2]);
        assert_eq!(idx.senders("alli", 10).unwrap()[0].tag, "Allianz");
        assert_eq!(
            add_up([
                (Some("-1.5"), None),
                (Some("0.25"), None),
                (Some("x"), None)
            ])[0]
                .amount,
            "-1.25"
        );
    }

    fn names(hits: &[Hit]) -> Vec<&str> {
        hits.iter().map(|h| h.rel_path.as_str()).collect()
    }

    fn query(text: &str) -> SearchQuery {
        SearchQuery {
            text: text.into(),
            ..Default::default()
        }
    }

    #[test]
    fn lists_a_folder_from_the_index() {
        let idx = Index::open_in_memory().unwrap();
        for p in [
            "Boat/Engine/a.pdf",
            "Boat/Engine/Oil/b.pdf",
            "Boat/c.pdf",
            "Boats/d.pdf",
            "e.pdf",
        ] {
            idx.upsert(&row(p, None, &[], false), None).unwrap();
        }
        let (dirs, docs) = idx.list_folder("s", "").unwrap();
        assert_eq!(dirs, ["Boat", "Boats"]);
        assert_eq!(names(&docs), ["e.pdf"]);
        let (dirs, docs) = idx.list_folder("s", "Boat").unwrap();
        assert_eq!(dirs, ["Engine"]);
        assert_eq!(names(&docs), ["Boat/c.pdf"]);
        let (dirs, _) = idx.list_folder("s", "Boat/Engine").unwrap();
        assert_eq!(dirs, ["Oil"]);
    }

    #[test]
    fn encrypted_folders_list_their_unprotected_pdfs() {
        let idx = Index::open_in_memory().unwrap();
        idx.upsert(&row("Taxes/2025/w2.pdf", None, &[], false), None)
            .unwrap();
        let mut locked = row("Taxes/lease.pdf", None, &[], false);
        locked.protected = true;
        locked.library = true;
        idx.upsert(&locked, None).unwrap();
        let mut note = row("Taxes/note.txt", None, &[], false);
        note.kind = FileKind::Text;
        idx.upsert(&note, None).unwrap();
        idx.upsert(&row("Taxesx/other.pdf", None, &[], false), None)
            .unwrap();
        idx.upsert(&row("top.pdf", None, &[], false), None).unwrap();
        let names = |hits: Vec<Hit>| hits.into_iter().map(|h| h.rel_path).collect::<Vec<_>>();
        assert!(
            idx.health_hits(HealthRow::NotEncrypted, None)
                .unwrap()
                .is_empty()
        );

        // Only the flag changed: a pass reports it.
        let fav = FolderInfo {
            favorite: true,
            ..Default::default()
        };
        assert!(
            idx.replace_folders_under("s", "", &[("Taxes".into(), fav.clone())])
                .unwrap()
        );
        let kept = FolderInfo {
            favorite: true,
            encrypted: true,
        };
        assert!(
            idx.replace_folders_under("s", "", &[("Taxes".into(), kept.clone())])
                .unwrap()
        );
        assert!(
            !idx.replace_folders_under("s", "", &[("Taxes".into(), kept)])
                .unwrap()
        );

        assert_eq!(
            idx.encrypted_folders().unwrap(),
            [("s".into(), "Taxes".into())]
        );
        assert_eq!(
            names(idx.health_hits(HealthRow::NotEncrypted, None).unwrap()),
            ["Taxes/2025/w2.pdf"]
        );
        assert_eq!(idx.health_counts(Some("s")).unwrap().not_encrypted, 1);
        assert_eq!(
            names(idx.hits_under("s", "Taxes").unwrap()),
            ["Taxes/2025/w2.pdf", "Taxes/lease.pdf", "Taxes/note.txt"]
        );

        // The whole source.
        let root = FolderInfo {
            encrypted: true,
            ..Default::default()
        };
        idx.set_folder("s", "", Some(&root)).unwrap();
        assert_eq!(idx.health_counts(None).unwrap().not_encrypted, 3);
    }

    #[test]
    fn upgrading_from_11_keeps_folders_and_adds_encryption() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("index.sqlite");
        {
            let idx = Index::open(&path).unwrap();
            let fav = FolderInfo {
                favorite: true,
                ..Default::default()
            };
            idx.set_folder("s", "Boat", Some(&fav)).unwrap();
            idx.conn
                .execute_batch(
                    "ALTER TABLE folders DROP COLUMN encrypted; PRAGMA user_version = 11;",
                )
                .unwrap();
        }
        let idx = Index::open(&path).unwrap();
        assert_eq!(
            idx.favorite_folders().unwrap(),
            [("s".into(), "Boat".into())]
        );
        let kept = FolderInfo {
            favorite: true,
            encrypted: true,
        };
        idx.set_folder("s", "Boat", Some(&kept)).unwrap();
        assert_eq!(
            idx.encrypted_folders().unwrap(),
            [("s".into(), "Boat".into())]
        );
    }

    #[test]
    fn favorite_folders_are_recorded_and_replaced() {
        let idx = Index::open_in_memory().unwrap();
        let fav = FolderInfo {
            favorite: true,
            ..Default::default()
        };
        idx.set_folder("s", "Boat", Some(&fav)).unwrap();
        idx.set_folder("s", "Boat/Engine", Some(&fav)).unwrap();
        idx.set_folder("s", "Taxes", Some(&fav)).unwrap();
        idx.set_folder("t", "", Some(&fav)).unwrap();
        assert_eq!(idx.favorite_folders().unwrap().len(), 4);
        assert_eq!(idx.folders_under("s", "Boat").unwrap().len(), 2);

        // A pass over Boat that only found Boat itself drops Engine.
        assert!(
            idx.replace_folders_under("s", "Boat", &[("Boat".into(), fav.clone())])
                .unwrap()
        );
        assert!(
            !idx.replace_folders_under("s", "Boat", &[("Boat".into(), fav.clone())])
                .unwrap()
        );
        idx.set_folder("s", "Taxes", None).unwrap();
        assert_eq!(
            idx.favorite_folders().unwrap(),
            [("s".into(), "Boat".into()), ("t".into(), "".into())]
        );
        idx.retain_sources(&["s"]).unwrap();
        assert_eq!(idx.favorite_folders().unwrap().len(), 1);
    }

    #[test]
    fn quick_find_goes_by_title_and_name_only() {
        let idx = Index::open_in_memory().unwrap();
        idx.upsert(
            &row(
                "Home/lease.pdf",
                Some("Apartment lease"),
                &["Insurance"],
                false,
            ),
            Some("The insurance of the boat"),
        )
        .unwrap();
        idx.upsert(&row("Boat/insurance 2025.pdf", None, &[], false), None)
            .unwrap();
        idx.upsert(
            &row("Boat/engine.pdf", Some("Engine manual"), &[], false),
            None,
        )
        .unwrap();
        // The text and the tags don't count; the last word is a prefix.
        assert_eq!(
            names(&idx.quick_find("insur", 10).unwrap()),
            ["Boat/insurance 2025.pdf"]
        );
        assert_eq!(
            names(&idx.quick_find("apart lea", 10).unwrap()),
            ["Home/lease.pdf"]
        );
        assert_eq!(
            names(&idx.quick_find("man", 10).unwrap()),
            ["Boat/engine.pdf"]
        );
        assert!(idx.quick_find("  ", 10).unwrap().is_empty());
        assert!(idx.quick_find("boat", 10).unwrap().is_empty());
    }

    #[test]
    fn looks_up_one_document() {
        let idx = Index::open_in_memory().unwrap();
        let mut r = row("Home/lease.pdf", Some("Apartment lease"), &["Legal"], true);
        r.meta.notes = Some("Renew in March".into());
        idx.upsert(&r, Some("The tenant agrees")).unwrap();
        let doc = idx.document("s", "Home/lease.pdf").unwrap().unwrap();
        assert_eq!(doc.hit.title.as_deref(), Some("Apartment lease"));
        assert_eq!(doc.hit.tags, ["Legal"]);
        assert!(doc.hit.favorite);
        assert_eq!(doc.notes.as_deref(), Some("Renew in March"));
        assert_eq!(doc.text_state, TextState::Extracted);
        assert!(idx.document("s", "Home/other.pdf").unwrap().is_none());
    }

    #[test]
    fn searches_body_names_titles_and_tags() {
        let idx = Index::open_in_memory().unwrap();
        idx.upsert(
            &row("Boat/2025-02_Invoice_4179.pdf", None, &[], false),
            Some("Replace Yanmar injectors and compression test"),
        )
        .unwrap();
        idx.upsert(
            &row("Home/lease.pdf", Some("Apartment lease"), &["Legal"], true),
            Some("The tenant agrees"),
        )
        .unwrap();

        assert_eq!(
            names(&idx.search(&query("yanmar")).unwrap()),
            ["Boat/2025-02_Invoice_4179.pdf"]
        );
        assert_eq!(
            names(&idx.search(&query("injec")).unwrap()).len(),
            1,
            "prefix match"
        );
        assert_eq!(
            names(&idx.search(&query("invoice 4179")).unwrap()).len(),
            1,
            "name words"
        );
        assert_eq!(
            names(&idx.search(&query("apartment")).unwrap()),
            ["Home/lease.pdf"]
        );
        assert_eq!(
            names(&idx.search(&query("legal")).unwrap()),
            ["Home/lease.pdf"]
        );
        assert!(
            idx.search(&query("yanmar lease")).unwrap().is_empty(),
            "all words must match"
        );

        let hit = &idx.search(&query("compression")).unwrap()[0];
        let snippet = hit.snippet.as_deref().unwrap();
        assert!(
            snippet.contains(&format!("{HIGHLIGHT_START}compression{HIGHLIGHT_END}")),
            "{snippet}"
        );
    }

    #[test]
    fn ignores_accents_and_punctuation_in_queries() {
        let idx = Index::open_in_memory().unwrap();
        idx.upsert(&row("a.pdf", Some("Électricité"), &[], false), None)
            .unwrap();
        assert_eq!(idx.search(&query("electricite")).unwrap().len(), 1);
        assert_eq!(idx.search(&query("\"elec*\" (")).unwrap().len(), 1);
        // FTS syntax in user input is treated as plain words, never an error.
        for odd in ["NEAR(", "a OR", "\"", "*", "title:x", "-y"] {
            assert!(idx.search(&query(odd)).is_ok(), "{odd}");
        }
    }

    #[test]
    fn filters_and_tags() {
        let idx = Index::open_in_memory().unwrap();
        idx.upsert(&row("a.pdf", None, &["Tax", "2025"], true), None)
            .unwrap();
        idx.upsert(&row("b.pdf", None, &["tax"], false), None)
            .unwrap();
        idx.upsert(&row("c.pdf", None, &[], false), None).unwrap();

        let by_tag = idx
            .search(&SearchQuery {
                tags: vec!["TAX".into()],
                ..Default::default()
            })
            .unwrap();
        assert_eq!(by_tag.len(), 2);
        let favs = idx
            .search(&SearchQuery {
                favorites_only: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(names(&favs), ["a.pdf"]);
        let tags = idx.tags().unwrap();
        assert_eq!(
            tags.iter()
                .map(|t| (t.tag.to_lowercase(), t.count))
                .collect::<Vec<_>>(),
            [("2025".into(), 1), ("tax".into(), 2)]
        );
    }

    #[test]
    fn filters_by_date_kind_and_folder() {
        let idx = Index::open_in_memory().unwrap();
        let put = |path: &str, kind: FileKind, date: Option<&str>, mtime_ms: i64| {
            let mut r = row(path, None, &[], false);
            r.kind = kind;
            r.modified_ms = Some(mtime_ms);
            r.meta.document_date = date.map(Into::into);
            idx.upsert(&r, None).unwrap();
        };
        // 2024-06-15 and 2025-03-01 as file dates (noon UTC, the same day everywhere near it).
        let june_2024 = 1_718_452_800_000;
        let march_2025 = 1_740_830_400_000;
        put(
            "Taxes/2024 return.pdf",
            FileKind::Pdf,
            Some("2024-04-10"),
            march_2025,
        );
        put("Taxes/2025/receipt.jpg", FileKind::Image, None, march_2025);
        put(
            "Taxes/notes.txt",
            FileKind::Text,
            Some("2025-01-05"),
            june_2024,
        );
        put("Home/deed.pdf", FileKind::Pdf, None, june_2024);
        let found = |q: SearchQuery| {
            let mut n: Vec<String> = idx
                .search(&q)
                .unwrap()
                .into_iter()
                .map(|h| h.rel_path)
                .collect();
            n.sort();
            n
        };
        // The paper's date counts first: the 2024 return is 2024 though its file is from 2025.
        let year_2025 = SearchQuery {
            date_from: Some("2025-01-01".into()),
            date_to: Some("2025-12-31".into()),
            ..Default::default()
        };
        assert_eq!(
            found(year_2025.clone()),
            ["Taxes/2025/receipt.jpg", "Taxes/notes.txt"]
        );
        let pdfs = SearchQuery {
            kinds: vec!["pdf".into()],
            ..Default::default()
        };
        assert_eq!(found(pdfs), ["Home/deed.pdf", "Taxes/2024 return.pdf"]);
        let in_taxes = SearchQuery {
            source_id: Some("s".into()),
            folder: Some("Taxes".into()),
            ..Default::default()
        };
        assert_eq!(
            found(in_taxes.clone()).len(),
            3,
            "the folder and its subfolders"
        );
        let in_sub = SearchQuery {
            folder: Some("Taxes/2025".into()),
            ..in_taxes
        };
        assert_eq!(found(in_sub), ["Taxes/2025/receipt.jpg"]);
        let newest_first: Vec<String> = idx
            .search(&SearchQuery {
                by_date: true,
                ..Default::default()
            })
            .unwrap()
            .into_iter()
            .map(|h| h.rel_path)
            .collect();
        assert_eq!(
            newest_first,
            [
                "Taxes/2025/receipt.jpg",
                "Taxes/notes.txt",
                "Home/deed.pdf",
                "Taxes/2024 return.pdf"
            ]
        );
    }

    fn tagged(idx: &Index, tags: &[&str], mode: TagMode) -> Vec<String> {
        let mut found: Vec<String> = idx
            .search(&SearchQuery {
                tags: tags.iter().map(|t| t.to_string()).collect(),
                tag_mode: mode,
                ..Default::default()
            })
            .unwrap()
            .into_iter()
            .map(|h| h.rel_path)
            .collect();
        found.sort();
        found
    }

    fn library() -> Index {
        let idx = Index::open_in_memory().unwrap();
        for (p, tags) in [
            ("hull.pdf", &["Boat", "Insurance"][..]),
            ("engine.pdf", &["boat", "Receipts"][..]),
            ("home.pdf", &["Home Insurance"][..]),
            ("car.pdf", &["Insurance", "Car"][..]),
            ("w2.pdf", &["Taxes"][..]),
        ] {
            idx.upsert(&row(p, None, tags, false), None).unwrap();
        }
        idx
    }

    #[test]
    fn several_tags_any_or_all() {
        let idx = library();
        assert_eq!(
            tagged(&idx, &["boat", "insurance"], TagMode::Any),
            ["car.pdf", "engine.pdf", "hull.pdf"]
        );
        assert_eq!(
            tagged(&idx, &["BOAT", "Insurance"], TagMode::All),
            ["hull.pdf"]
        );
        assert_eq!(
            tagged(&idx, &["Boat", "boat"], TagMode::All).len(),
            2,
            "repeats count once"
        );
        assert!(tagged(&idx, &["Boat", "Taxes"], TagMode::All).is_empty());
    }

    #[test]
    fn tag_suggestions_rank_limit_and_narrow() {
        let idx = library();
        let names = |l: &TagList| l.tags.iter().map(|t| t.tag.clone()).collect::<Vec<_>>();

        // No filter: most used first, limited, total reported.
        let all = idx.tag_suggestions("", &[], TagMode::Any, 3).unwrap();
        assert_eq!(all.matching, 6);
        assert_eq!(all.tags[0].count, 2); // Boat or Insurance
        assert_eq!(all.tags.len(), 3);

        // Prefix before word start before substring.
        let ins = idx.tag_suggestions("ins", &[], TagMode::Any, 10).unwrap();
        assert_eq!(names(&ins), ["Insurance", "Home Insurance"]);
        let sur = idx.tag_suggestions("sur", &[], TagMode::Any, 10).unwrap();
        assert_eq!(sur.matching, 2);

        // Selected tags are left out; Any keeps plain counts.
        let any = idx
            .tag_suggestions("", &["boat".into()], TagMode::Any, 10)
            .unwrap();
        assert!(!names(&any).iter().any(|t| t.eq_ignore_ascii_case("boat")));
        assert_eq!(any.matching, 5);

        // All: only tags that occur together with the selection, counted so.
        let narrowed = idx
            .tag_suggestions("", &["Boat".into()], TagMode::All, 10)
            .unwrap();
        let mut got: Vec<(String, u32)> = narrowed
            .tags
            .iter()
            .map(|t| (t.tag.clone(), t.count))
            .collect();
        got.sort();
        assert_eq!(got, [("Insurance".into(), 1), ("Receipts".into(), 1)]);
    }

    #[test]
    fn upsert_replaces_and_remove_deletes() {
        let idx = Index::open_in_memory().unwrap();
        idx.upsert(&row("a.pdf", None, &[], false), Some("old words"))
            .unwrap();
        idx.upsert(&row("a.pdf", None, &[], false), Some("new words"))
            .unwrap();
        assert!(idx.search(&query("old")).unwrap().is_empty());
        assert_eq!(idx.search(&query("new")).unwrap().len(), 1);
        assert_eq!(idx.stats().unwrap().documents, 1);
        idx.remove("s", "a.pdf").unwrap();
        assert!(idx.search(&query("new")).unwrap().is_empty());
    }

    #[test]
    fn stamps_under_a_folder() {
        let idx = Index::open_in_memory().unwrap();
        for p in ["Tax/a.pdf", "Tax/2025/b.pdf", "Taxes/c.pdf", "d.pdf"] {
            idx.upsert(&row(p, None, &[], false), None).unwrap();
        }
        let mut under: Vec<_> = idx.stamps_under("s", "Tax").unwrap().into_keys().collect();
        under.sort();
        assert_eq!(under, ["Tax/2025/b.pdf", "Tax/a.pdf"]);
        assert_eq!(idx.stamps_under("s", "").unwrap().len(), 4);
    }

    /// The inbox's search: documents directly in one folder, by their text.
    #[test]
    fn matches_documents_in_one_folder() {
        let idx = Index::open_in_memory().unwrap();
        for (path, text) in [
            (
                "Inbox/scan 1.pdf",
                "Pipeline Plumbing invoice, water heater valve",
            ),
            ("Inbox/scan 2.pdf", "Electric bill for March"),
            ("Inbox/Old/scan 3.pdf", "Pipeline Plumbing again"),
            ("Receipts/plumber.pdf", "Pipeline Plumbing invoice"),
        ] {
            idx.upsert(&row(path, None, &[], false), Some(text))
                .unwrap();
        }
        let found = |dir: &str, q: &str| idx.matching_in_folder("s", dir, q).unwrap();
        assert_eq!(found("Inbox", "pipeline plu"), ["Inbox/scan 1.pdf"]);
        assert_eq!(found("/Inbox/", "march"), ["Inbox/scan 2.pdf"]);
        assert_eq!(found("Inbox", "scan 2"), ["Inbox/scan 2.pdf"]);
        assert!(found("Inbox", "  ").is_empty());
        assert!(
            idx.matching_in_folder("other", "Inbox", "pipeline")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn fts_query_quotes_words() {
        assert_eq!(fts_query("  "), None);
        assert_eq!(
            fts_query("PG&E bill").as_deref(),
            Some("\"PG\" \"E\" \"bill\"*")
        );
    }

    #[test]
    fn upgrading_from_4_or_5_rereads_local_pdfs_only() {
        for from in [4, 5] {
            upgrade_from(from);
        }
    }

    fn upgrade_from(from: i32) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("index.sqlite");
        {
            let idx = Index::open_at_version(&path, from).unwrap();
            idx.upsert(&row("local.pdf", Some("Kept"), &[], false), Some("text"))
                .unwrap();
            let mut online = row("online.pdf", None, &[], false);
            online.cloud = CloudState::CloudOnly;
            idx.upsert(&online, None).unwrap();
            let mut note = row("note.txt", None, &[], false);
            note.kind = FileKind::Text;
            idx.upsert(&note, Some("hi")).unwrap();
        }
        let idx = Index::open(&path).unwrap();
        let version: i32 = idx
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let stamps = idx.stamps_under("s", "").unwrap();
        assert_eq!(stamps["local.pdf"].modified_ms, Some(-1));
        assert_eq!(stamps["online.pdf"].modified_ms, Some(1));
        assert_eq!(stamps["note.txt"].modified_ms, Some(1));
        // Nothing else is lost meanwhile.
        assert_eq!(idx.stats().unwrap().documents, 3);
    }

    #[test]
    fn upgrading_from_8_works_out_text_hashes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("index.sqlite");
        {
            let idx = Index::open(&path).unwrap();
            idx.upsert(
                &row("bill.pdf", Some("Water bill"), &[], false),
                Some("Amount due"),
            )
            .unwrap();
            idx.upsert(&row("photo.jpg", None, &[], false), None)
                .unwrap();
            // As schema 8 had it.
            idx.conn
                .execute_batch(
                    "DROP INDEX docs_text_hash; ALTER TABLE docs DROP COLUMN text_hash;
                     DROP TABLE meaning; PRAGMA user_version = 8;",
                )
                .unwrap();
        }
        let idx = Index::open(&path).unwrap();
        assert_eq!(idx.stats().unwrap().documents, 2);
        let wanted = idx.meaning_wanted(meaning::MODEL.id, 10).unwrap();
        assert_eq!(wanted.len(), 1);
        assert_eq!(wanted[0].input, "Water bill\nAmount due");
        assert_eq!(
            idx.text_hash("s", "bill.pdf").unwrap(),
            Some(meaning::text_hash("Water bill\nAmount due"))
        );
        assert_eq!(idx.meaning_progress(meaning::MODEL.id).unwrap(), (0, 1));
    }

    #[test]
    fn reopening_with_new_schema_rebuilds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("index.sqlite");
        {
            let idx = Index::open(&path).unwrap();
            idx.upsert(&row("a.pdf", None, &[], false), None).unwrap();
            idx.conn.pragma_update(None, "user_version", 0).unwrap();
        }
        let idx = Index::open(&path).unwrap();
        assert_eq!(idx.stats().unwrap().documents, 0);
    }
}
