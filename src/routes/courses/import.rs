//! "Add a course from a file" (#252): `POST /courses/import` takes the one
//! JSON file a course's download makes (`export` in `files.rs`) and makes a
//! new private course of the account's own from it. The other half of moving
//! a course between two servers by file.
//!
//! Memory is what this file is careful about (a Pi Zero 2 W has 512 MB):
//! one upload at a time on the whole box, the lock taken before the body is
//! read; the body's file part is read where it lies, entry by entry, never
//! as one JSON tree; one course file is a tree at a time, and only as long
//! as it fits a course file; the body is let go before the course is built.
//!
//! The form is a plain `multipart/form-data` one, so it works without
//! script. axum's `multipart` feature stays off (it brings `multer` and
//! `encoding_rs`): `file_part` below finds the one file in the body.

use std::cell::Cell;
use std::collections::HashSet;

use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::Deserializer;
use serde_json::Value;

use super::create::{store_new, Then};
use super::*;
use crate::perms::Perm;

/// The largest course file the form takes (25 MiB). The page states it.
/// The course limits (`courses::Limits`) are smaller and still apply to
/// what is in the file: a download is pretty-printed, so it is bigger than
/// the course it holds.
pub const MAX_IMPORT_BYTES: usize = 25 * 1024 * 1024;

/// Room in the body for what a browser puts around the file: the boundary
/// lines and the part's headers.
const ENVELOPE_BYTES: usize = 16 * 1024;

/// How much of a body that will be refused is still read (and thrown away
/// as it arrives) so the browser gets the page that says why: an answer sent
/// while the upload is still coming is often lost with the connection.
const DRAIN_BYTES: usize = 4 * MAX_IMPORT_BYTES;

/// How long one upload may take to arrive while it holds the import's turn
/// (25 MB in ten minutes is 42 KB a second). The listener's own idle
/// timeout (`server.rs`) only ends a body that sends nothing at all.
const UPLOAD_TIME: std::time::Duration = std::time::Duration::from_secs(600);

/// The download's format version this build reads: the one `export` writes.
const FILE_VERSION: &str = super::files::EXPORT_VERSION;

/// One import at a time on the whole box: held from before the body is
/// read until the course is stored, so two uploads are never in memory
/// together. A second import waits its turn.
static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

// ---------- the upload's body ----------

/// What reading a request body came to.
enum Upload {
    Whole(Vec<u8>),
    /// More than was asked for; the rest was read and dropped (up to `DRAIN_BYTES`).
    TooBig,
    /// The client stopped sending.
    Broken,
}

/// Read `body`, keeping at most `keep` bytes. A longer body is `TooBig`:
/// what was kept is freed at once and the rest is dropped as it arrives.
async fn read_body(mut body: axum::body::Body, keep: usize) -> Upload {
    let declared = usize::try_from(http_body::Body::size_hint(&body).lower()).unwrap_or(usize::MAX);
    let mut buf: Vec<u8> = Vec::new();
    // Its whole size at once: a growing Vec would hold up to twice the upload.
    buf.reserve_exact(declared.min(keep));
    let (mut seen, mut over) = (0usize, false);
    loop {
        let frame = std::future::poll_fn(|cx| http_body::Body::poll_frame(std::pin::Pin::new(&mut body), cx)).await;
        let data = match frame {
            None => return if over { Upload::TooBig } else { Upload::Whole(buf) },
            Some(Err(_)) => return Upload::Broken,
            Some(Ok(frame)) => match frame.into_data() {
                Ok(data) => data,
                Err(_) => continue, // trailers
            },
        };
        seen = seen.saturating_add(data.len());
        if over {
            if seen > DRAIN_BYTES {
                return Upload::TooBig;
            }
        } else if seen > keep {
            over = true;
            buf = Vec::new();
        } else {
            buf.extend_from_slice(&data);
        }
    }
}

/// Why no file came out of an upload's body.
#[derive(Debug, PartialEq, Eq)]
enum NoFile {
    /// No part of the form is a file.
    NoFilePart,
    /// The body ends before the part does (or is not what its boundary says).
    CutOff,
}

/// The boundary of a `multipart/form-data` content type (RFC 2046: 1 to 70
/// characters, quoted or not); `None` for any other content type.
fn boundary(content_type: &str) -> Option<&str> {
    let mut pieces = content_type.split(';');
    if !pieces.next()?.trim().eq_ignore_ascii_case("multipart/form-data") {
        return None;
    }
    for piece in pieces {
        let Some((name, value)) = piece.split_once('=') else { continue };
        if name.trim().eq_ignore_ascii_case("boundary") {
            let value = value.trim();
            let value = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value);
            return (!value.is_empty() && value.len() <= 70).then_some(value);
        }
    }
    None
}

/// Where `needle` first is in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    let (&first, _) = needle.split_first()?;
    let mut from = 0;
    loop {
        let at = from + hay.get(from..)?.iter().position(|&b| b == first)?;
        if hay.get(at..)?.starts_with(needle) {
            return Some(at);
        }
        from = at + 1;
    }
}

/// The next boundary line in `hay`: where the bytes before it end, and
/// where the line's own `--boundary` ends. `delimiter` is `--boundary`. It
/// counts only at the start of a line (`at_start`: `hay` begins one) and
/// when the line goes on as a boundary line does, with `--` or, after
/// spaces, a line break; the same characters inside the file are content.
fn next_boundary(hay: &[u8], delimiter: &[u8], at_start: bool) -> Option<(usize, usize)> {
    let is_line = |after: usize| {
        let rest = hay.get(after..).unwrap_or_default();
        let pad = rest.iter().take_while(|b| matches!(b, b' ' | b'\t')).count();
        rest.starts_with(b"--") || rest.get(pad..).is_some_and(|r| r.starts_with(b"\r\n"))
    };
    if at_start && hay.starts_with(delimiter) && is_line(delimiter.len()) {
        return Some((0, delimiter.len()));
    }
    let needle = [b"\r\n", delimiter].concat();
    let mut from = 0;
    loop {
        let at = from + find(hay.get(from..)?, &needle)?;
        let after = at + needle.len();
        if is_line(after) {
            return Some((at, after));
        }
        from = at + 2;
    }
}

/// A header value's parameters: its pieces between the `;` outside quotes.
fn params(value: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quoted, mut escaped) = (0, false, false);
    for (i, c) in value.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ';' if !quoted => {
                out.extend(value.get(start..i));
                start = i + 1;
            }
            _ => {}
        }
    }
    out.extend(value.get(start..));
    out
}

/// Do a part's headers say it is a file (`Content-Disposition` with a `filename`)?
fn has_filename(headers: &[u8]) -> bool {
    String::from_utf8_lossy(headers).split("\r\n").any(|line| {
        let Some((name, value)) = line.split_once(':') else { return false };
        name.trim().eq_ignore_ascii_case("content-disposition")
            && params(value).iter().any(|p| {
                let key = p.split_once('=').map_or("", |(k, _)| k.trim());
                key.eq_ignore_ascii_case("filename") || key.eq_ignore_ascii_case("filename*")
            })
    })
}

/// The content of the first file part of a `multipart/form-data` body: the
/// first part whose `Content-Disposition` has a `filename`. A slice of
/// `body`, nothing is copied. A file field left empty is a file part with no
/// content.
fn file_part<'a>(body: &'a [u8], boundary: &str) -> Result<&'a [u8], NoFile> {
    let delimiter = format!("--{boundary}").into_bytes();
    let (_, mut at) = next_boundary(body, &delimiter, true).ok_or(NoFile::CutOff)?;
    loop {
        let rest = body.get(at..).unwrap_or_default();
        if rest.starts_with(b"--") {
            return Err(NoFile::NoFilePart); // the closing line
        }
        let part = rest.get(find(rest, b"\r\n").ok_or(NoFile::CutOff)? + 2..).unwrap_or_default();
        // Headers end at an empty line; a part may have none.
        let (headers, content) = if let Some(content) = part.strip_prefix(b"\r\n") {
            (&b""[..], content)
        } else {
            let end = find(part, b"\r\n\r\n").ok_or(NoFile::CutOff)?;
            (part.get(..end).unwrap_or_default(), part.get(end + 4..).unwrap_or_default())
        };
        let (len, after) = next_boundary(content, &delimiter, false).ok_or(NoFile::CutOff)?;
        if has_filename(headers) {
            return Ok(content.get(..len).unwrap_or_default());
        }
        at = body.len() - content.len() + after;
    }
}

// ---------- the course file ----------

/// What one value of a course file costs against its size, at least: in the
/// stored text (pretty-printed) every value has a line of its own, indented.
const NODE: usize = 4;

/// One value of the file as a tree, as long as it fits what is `left` of a
/// budget in bytes: each value costs `NODE` and each string or key its
/// length, which is never more than its pretty-printed text takes. Once the
/// budget is spent (`left` is `None`) the rest of the value is read past
/// without being kept and the result is `Null`. So a file's tree is bounded
/// by `MAX_FILE_BYTES` however large the upload is, and a value over the
/// budget is a file `check_file` would refuse as too large anyway.
#[derive(Clone, Copy)]
struct Tree<'a> {
    left: &'a Cell<Option<usize>>,
}

impl Tree<'_> {
    /// Take `cost` from the budget: `false` when it does not cover it.
    fn take(self, cost: usize) -> bool {
        let rest = self.left.get().and_then(|left| left.checked_sub(cost));
        self.left.set(rest);
        rest.is_some()
    }

    fn leaf(self, cost: usize, value: impl FnOnce() -> Value) -> Value {
        if self.take(NODE.saturating_add(cost)) { value() } else { Value::Null }
    }
}

impl<'de> DeserializeSeed<'de> for Tree<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Tree<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(self.leaf(0, || Value::Bool(v)))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(self.leaf(0, || Value::from(v)))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(self.leaf(0, || Value::from(v)))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(self.leaf(0, || Value::from(v)))
    }

    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(self.leaf(v.len(), || Value::String(v.to_string())))
    }

    fn visit_string<E>(self, v: String) -> Result<Value, E> {
        Ok(self.leaf(v.len(), || Value::String(v)))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(self.leaf(0, || Value::Null))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut out = Vec::new();
        while self.take(0) {
            match seq.next_element_seed(self)? {
                Some(v) => out.push(v),
                None => return Ok(self.leaf(0, || Value::Array(out))),
            }
        }
        drop(out);
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Value::Null)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut out = serde_json::Map::new();
        while self.take(0) {
            let Some(key) = map.next_key::<String>()? else {
                return Ok(self.leaf(0, || Value::Object(out)));
            };
            self.take(key.len());
            let value = map.next_value_seed(self)?;
            out.insert(key, value);
        }
        drop(out);
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(Value::Null)
    }
}

/// One value of the file within `budget` bytes (`Tree`), or `None` when it
/// is larger.
fn bounded_value<'de, A: MapAccess<'de>>(map: &mut A, budget: usize) -> Result<Option<Value>, A::Error> {
    let left = Cell::new(Some(budget));
    let value = map.next_value_seed(Tree { left: &left })?;
    Ok(left.get().map(|_| value))
}

/// What walking a course file found.
#[derive(Default)]
struct Walked {
    /// The file's `"version"`, wherever in the object it stands.
    version: Option<Value>,
    files: Vec<CourseFile>,
    /// The manifest's `title`.
    title: Option<String>,
    /// Why the file is refused, in the page's words: the first reason met.
    /// From there on nothing is kept; the walk only looks for the version.
    refusal: Option<String>,
}

/// Walks the file's top-level object entry by entry: `"version"`, and every
/// other key a path with its file. At most one file is a tree at a time.
struct Walk {
    /// The most the files may take together (`Limits::course_bytes`).
    max_course: usize,
}

impl Walk {
    /// The entry at `path`, whose value is next in `map`: its file, or why
    /// it is refused. Everything that can be said from the path is said
    /// before the value is read.
    fn file<'de, A: MapAccess<'de>>(&self, path: String, map: &mut A, seen: &mut HashSet<String>, so_far: &Walked, size: &mut usize) -> Result<Result<CourseFile, String>, A::Error> {
        let early = if !courses::valid_path(&path) {
            check_file(&path, "").err()
        } else if seen.contains(&path) {
            Some(crate::t1("courses.import.duplicate", "path", &path))
        } else if so_far.files.len() >= courses::MAX_FILES {
            Some(crate::problems::Problem::refused(crate::t1("courses.editor.too_many_files", "max", courses::MAX_FILES)).text)
        } else {
            None
        };
        if let Some(refusal) = early {
            map.next_value::<IgnoredAny>()?;
            return Ok(Err(refusal));
        }
        // A little over the limit, so `check_file` is the one that says no to a file just past it.
        let content = match bounded_value(map, courses::MAX_FILE_BYTES + 64)? {
            None => return Ok(Err(file_too_large(&path))),
            Some(v @ Value::Object(_)) => match serde_json::to_string_pretty(&v) {
                Ok(text) => text + "\n",
                Err(e) => return Ok(Err(e.to_string())),
            },
            // A picture: the file's text as it is.
            Some(Value::String(text)) => text,
            Some(_) => return Ok(Err(crate::t1("courses.import.not_a_file", "path", &path))),
        };
        if let Err(refusal) = check_file(&path, &content) {
            return Ok(Err(refusal));
        }
        *size = size.saturating_add(content.len());
        if *size > self.max_course {
            return Ok(Err(crate::t1("courses.import.course_too_big", "max", courses::megabytes(self.max_course))));
        }
        seen.insert(path.clone());
        Ok(Ok(CourseFile { path, content }))
    }
}

impl<'de> Visitor<'de> for Walk {
    type Value = Walked;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a course file: one JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Walked, A::Error> {
        let mut out = Walked::default();
        let mut seen = HashSet::new();
        let mut size = 0usize;
        while let Some(key) = map.next_key::<String>()? {
            if key == "version" {
                // Any value; one too long to be a version reads as an unknown one.
                out.version = Some(bounded_value(&mut map, 64)?.unwrap_or(Value::Null));
            } else if out.refusal.is_some() {
                map.next_value::<IgnoredAny>()?;
            } else {
                match self.file(key, &mut map, &mut seen, &out, &mut size)? {
                    Ok(file) => {
                        if file.path == MANIFEST_FILE {
                            out.title = serde_json::from_str::<Value>(&file.content).ok().and_then(|m| m.get("title").and_then(Value::as_str).map(str::to_string));
                        }
                        out.files.push(file);
                    }
                    Err(refusal) => {
                        out.refusal = Some(refusal);
                        out.files = Vec::new();
                    }
                }
            }
        }
        Ok(out)
    }
}

/// The files and the title of a course file (a course's download), or why
/// it is not one, in the words the page shows. The files have passed
/// `check_file`, are at most `MAX_FILES` and take at most `max_course`
/// bytes together.
fn read_course_file(file: &[u8], max_course: usize) -> Result<(Vec<CourseFile>, Option<String>), String> {
    let text = std::str::from_utf8(file).map_err(|_| crate::t("courses.import.not_course_file"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !text.trim_start().starts_with('{') {
        return Err(crate::t("courses.import.not_course_file"));
    }
    let mut de = serde_json::Deserializer::from_str(text);
    let walked = (&mut de).deserialize_map(Walk { max_course }).and_then(|w| de.end().map(|()| w));
    let walked = walked.map_err(|e| crate::t1("courses.import.not_json", "why", crate::problems::Problem::from_serde(&e, Some(text)).text))?;
    match &walked.version {
        None => return Err(crate::t("courses.import.no_version")),
        Some(Value::String(v)) if v == FILE_VERSION => {}
        Some(other) => {
            let version = other.as_str().map_or_else(|| other.to_string(), str::to_string);
            return Err(crate::t2("courses.import.version", "version", version, "known", FILE_VERSION));
        }
    }
    match walked.refusal {
        Some(refusal) => Err(refusal),
        None => Ok((walked.files, walked.title)),
    }
}

/// A course that came out of an upload, built and ready to store.
struct Ready {
    id: String,
    title: String,
    files: Vec<CourseFile>,
    /// `Checked::Built`: it loads.
    checked: courses::Checked,
}

/// From an upload's body to a built course, or the refusal the page shows.
/// Takes the body so it is freed before the course is built. Slow (parsing
/// megabytes, then the build): runs on a thread of its own, not on the
/// async worker.
fn course_from_upload(body: Vec<u8>, boundary: &str, max_course: usize) -> Result<Ready, String> {
    let (mut files, title) = match file_part(&body, boundary) {
        Err(NoFile::NoFilePart) => return Err(crate::t("courses.import.no_file")),
        Err(NoFile::CutOff) => return Err(crate::t("courses.import.cut_off")),
        Ok([]) => return Err(crate::t("courses.import.empty")),
        Ok(file) if file.len() > MAX_IMPORT_BYTES => return Err(too_big()),
        Ok(file) => read_course_file(file, max_course)?,
    };
    drop(body);
    let Some(at) = files.iter().position(|f| f.path == MANIFEST_FILE) else {
        return Err(crate::t("courses.import.no_manifest"));
    };
    let title = title.as_deref().map(courses::short_title).filter(|t| !t.is_empty()).unwrap_or_else(courses::untitled);
    // A new id, written into the manifest as Copy writes it (only the manifest is rewritten).
    let id = courses::new_course_id(&title);
    let manifest = courses::copied_files(&[files.swap_remove(at)], &id, &title)?;
    files.extend(manifest);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    // The whole course, as a save checks it, before anything is stored.
    match courses::check(&id, &files) {
        courses::Checked::Failed(why) => Err(crate::t1("courses.import.not_loaded", "why", why)),
        checked => Ok(Ready { id, title, files, checked }),
    }
}

fn too_big() -> String {
    crate::t1("courses.import.too_big", "max", courses::megabytes(MAX_IMPORT_BYTES))
}

/// POST /courses/import: "Add a course from a file". The body is a
/// `multipart/form-data` form with one file, a course's download. Every file
/// in it is checked as the editor checks a file (`check_file`), then the
/// whole course as a save checks it; only a course that loads is stored, as
/// a new private course of the account's own with a new id and the file's
/// title, within the course limits. It opens in the editor. A refusal is
/// the Courses page with the reason and the form. Needs Create courses, like
/// Create a course and Copy (403 without), and counts as a course write.
///
/// The cross-site check (`security::csrf`) reads the request's headers, not
/// a form field, so it covers this form like every other.
pub async fn import(State(state): State<Arc<AppState>>, user: CurrentUser, req: axum::extract::Request) -> Result<Response, AppError> {
    user.require(Perm::CreateCourses)?;
    let (parts, body) = req.into_parts();
    let content_type = parts.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let max = MAX_IMPORT_BYTES + ENVELOPE_BYTES;
    // Refusals that need nothing of the body: it is read past, not kept, and no import waits for it.
    let early = match boundary(content_type) {
        None => Some(Err(crate::t("courses.import.no_file"))),
        Some(_) if http_body::Body::size_hint(&body).lower() > max as u64 => Some(Err(too_big())),
        Some(_) if too_many_writes(&state, &user).is_some() => Some(Ok("/courses?notice=too-many-writes")),
        Some(_) => None,
    };
    if let Some(answer) = early {
        read_body(body, 0).await;
        return match answer {
            Ok(to) => Ok(Redirect::to(&crate::url(to)).into_response()),
            Err(why) => picker_page(&state, user, Some(why), None).await,
        };
    }
    let boundary = boundary(content_type).unwrap_or_default().to_string();

    let one = ONE_AT_A_TIME.lock().await;
    // An upload that takes longer than this has stopped being one: the next import gets its turn.
    let body = match tokio::time::timeout(UPLOAD_TIME, read_body(body, max)).await {
        Ok(Upload::Whole(bytes)) => bytes,
        Ok(Upload::TooBig) => return picker_page(&state, user, Some(too_big()), None).await,
        Ok(Upload::Broken) | Err(_) => return Err(AppError::BadRequest(crate::t("courses.import.cut_off"))),
    };
    let max_course = state.courses.limits().course_bytes;
    let lang = crate::i18n::snapshot();
    let made = courses::off_worker(move || crate::i18n::in_scope(lang, || course_from_upload(body, &boundary, max_course))).await;
    let ready = match made {
        Some(Ok(ready)) => ready,
        Some(Err(why)) => return picker_page(&state, user, Some(why), None).await,
        None => return picker_page(&state, user, Some(crate::t("courses.editor.build_stopped")), None).await,
    };
    let stored = store_new(&state, user.id, &ready.id, &ready.title, ready.files, Then::Record(ready.checked)).await?;
    drop(one);
    match stored {
        Ok(()) => {
            tracing::info!("user {} added course {} from a file", user.id, ready.id);
            Ok(to_editor(&ready.id, "imported"))
        }
        Err(no) if no.key.starts_with("copy-no-room-") => {
            let max = courses::megabytes(state.courses.limits().account_bytes);
            picker_page(&state, user, Some(crate::t1("courses.import.no_room", "max", max)), None).await
        }
        // The course count, with the course list's own notice.
        Err(no) => Ok(Redirect::to(&crate::url(&format!("/courses?notice={}", no.key))).into_response()),
    }
}

#[cfg(test)]
mod tests;
