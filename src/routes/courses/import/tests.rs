use super::*;
use serde_json::json;

// ---------- the multipart reader ----------

const B: &str = "----WebKitFormBoundaryAbC123";

/// A form body: text fields (`None`) and file fields (`Some(filename)`), as a browser writes them.
fn form(parts: &[(&str, Option<&str>, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, filename, content) in parts {
        out.extend(format!("--{B}\r\nContent-Disposition: form-data; name=\"{name}\"").bytes());
        if let Some(f) = filename {
            out.extend(format!("; filename=\"{f}\"\r\nContent-Type: application/json").bytes());
        }
        out.extend(b"\r\n\r\n");
        out.extend(*content);
        out.extend(b"\r\n");
    }
    out.extend(format!("--{B}--\r\n").bytes());
    out
}

#[test]
fn the_boundary_is_read_from_the_content_type() {
    assert_eq!(boundary("multipart/form-data; boundary=----WebKitFormBoundaryAbC123"), Some(B));
    assert_eq!(boundary("Multipart/Form-Data;charset=utf-8; BOUNDARY=abc"), Some("abc"));
    // Quoted, as RFC 2046 allows (and needs for a boundary with a space or a colon).
    assert_eq!(boundary("multipart/form-data; boundary=\"a b:c=d\""), Some("a b:c=d"));
    for none in [
        "",
        "multipart/form-data",
        "multipart/form-data; boundary=",
        "multipart/form-data; boundary=\"\"",
        "application/x-www-form-urlencoded",
        "application/json; boundary=abc",
        "multipart/mixed; boundary=abc",
    ] {
        assert_eq!(boundary(none), None, "{none}");
    }
    let long = "x".repeat(71);
    assert_eq!(boundary(&format!("multipart/form-data; boundary={long}")), None);
    assert_eq!(boundary(&format!("multipart/form-data; boundary={}", &long[..70])), Some(&long[..70]));
}

#[test]
fn the_first_file_part_is_taken() {
    // The file, among text fields; a second file is not looked at.
    let body = form(&[("note", None, b"hello"), ("file", Some("course.json"), b"{\"a\": 1}"), ("other", Some("b.json"), b"second")]);
    assert_eq!(file_part(&body, B), Ok(&b"{\"a\": 1}"[..]));
    // A file field left empty is a file part with nothing in it.
    assert_eq!(file_part(&form(&[("file", Some(""), b"")]), B), Ok(&b""[..]));
    // Text before the first boundary line and after the last is ignored.
    let mut wrapped = b"preamble\r\n".to_vec();
    wrapped.extend(form(&[("file", Some("c.json"), b"{}")]));
    wrapped.extend(b"epilogue");
    assert_eq!(file_part(&wrapped, B), Ok(&b"{}"[..]));
    // Spaces after a boundary, header names in any case, `filename*`, a `;` inside a quoted name.
    let odd = format!("--{B} \t\r\ncontent-DISPOSITION: form-data; name=\"a;b\"; filename*=UTF-8''c.json\r\n\r\nX\r\n--{B}--");
    assert_eq!(file_part(odd.as_bytes(), B), Ok(&b"X"[..]));
    // A part with no headers at all is not a file.
    let bare = format!("--{B}\r\n\r\nnot a file\r\n--{B}\r\nContent-Disposition: form-data; name=\"f\"; filename=\"f\"\r\n\r\nY\r\n--{B}--\r\n");
    assert_eq!(file_part(bare.as_bytes(), B), Ok(&b"Y"[..]));
}

#[test]
fn a_form_without_a_file_has_no_file_part() {
    assert_eq!(file_part(&form(&[]), B), Err(NoFile::NoFilePart));
    assert_eq!(file_part(&form(&[("note", None, b"hello"), ("more", None, b"x")]), B), Err(NoFile::NoFilePart));
    // A text field that is called "filename", or whose value says filename=, is still a text field.
    assert_eq!(file_part(&form(&[("filename", None, b"filename=\"x\"")]), B), Err(NoFile::NoFilePart));
    let quoted = format!("--{B}\r\nContent-Disposition: form-data; name=\"a; filename=b\"\r\n\r\nX\r\n--{B}--\r\n");
    assert_eq!(file_part(quoted.as_bytes(), B), Err(NoFile::NoFilePart));
}

#[test]
fn a_cut_off_body_is_refused() {
    let whole = form(&[("note", None, b"hello"), ("file", Some("course.json"), b"{\"a\": 1, \"b\": 2}")]);
    assert!(file_part(&whole, B).is_ok());
    // Every shorter body ends before the file does (the last lines after the file's closing boundary aside).
    let closing = whole.len() - "--\r\n".len();
    for cut in 0..closing {
        assert_eq!(file_part(&whole[..cut], B), Err(NoFile::CutOff), "cut at {cut}: {:?}", String::from_utf8_lossy(&whole[..cut]));
    }
    // Nothing, rubbish, and a body for another boundary.
    assert_eq!(file_part(b"", B), Err(NoFile::CutOff));
    assert_eq!(file_part(b"{\"version\": \"1.0\"}", B), Err(NoFile::CutOff));
    assert_eq!(file_part(&whole, "another-boundary"), Err(NoFile::CutOff));
}

#[test]
fn what_looks_like_a_boundary_inside_the_file_is_content() {
    // The boundary in the middle of a line, at the start of a line with more after it, a shorter one, and bare line feeds.
    let inside = format!("a --{B} b\r\n--{B}x\r\n--{B}-\r\n--{}\r\n\n--{B}\n--{B}--\nend", &B[..10]);
    let body = form(&[("file", Some("c.json"), inside.as_bytes())]);
    assert_eq!(file_part(&body, B), Ok(inside.as_bytes()));
}

#[test]
fn line_breaks_in_the_file_are_kept() {
    // The line break before a boundary belongs to the boundary; the file's own stay, CRLF or LF.
    for content in [&b"line\r\n"[..], b"\r\n", b"\r\n\r\nline\r\n\r\n", b"a\nb\n", b"\n", b"a\rb"] {
        assert_eq!(file_part(&form(&[("file", Some("c.json"), content)]), B), Ok(content), "{content:?}");
    }
    // Bare line feeds between the parts are not a multipart body.
    let lf = String::from_utf8(form(&[("file", Some("c.json"), b"{}")])).unwrap().replace("\r\n", "\n");
    assert_eq!(file_part(lf.as_bytes(), B), Err(NoFile::CutOff));
}

#[test]
fn a_body_over_the_limit_is_dropped_not_kept() {
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let read = |len: usize, keep: usize| rt.block_on(read_body(axum::body::Body::from(vec![7u8; len]), keep));
    assert!(matches!(read(100, 100), Upload::Whole(b) if b == vec![7u8; 100]));
    assert!(matches!(read(0, 0), Upload::Whole(b) if b.is_empty()));
    assert!(matches!(read(101, 100), Upload::TooBig));
    assert!(matches!(read(5, 0), Upload::TooBig));
}

// ---------- the course file ----------

const MAX: usize = courses::MAX_COURSE_BYTES;

#[test]
fn the_version_may_stand_anywhere() {
    let manifest = r#""course.json": {"id": "x", "title": "T"}"#;
    for text in [format!(r#"{{"version": "1.0", {manifest}}}"#), format!(r#"{{{manifest}, "version": "1.0"}}"#), format!("\u{feff} {{{manifest}, \"version\": \"1.0\"}}\n")] {
        let (files, title) = read_course_file(text.as_bytes(), MAX).unwrap();
        assert_eq!(title.as_deref(), Some("T"));
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].content, "{\n  \"id\": \"x\",\n  \"title\": \"T\"\n}\n");
    }
    // A file that is not a course file says so, whatever else is wrong with it and wherever the version would be.
    let says = |text: &str| read_course_file(text.as_bytes(), MAX).unwrap_err();
    assert_eq!(says(r#"{"name": "x", "private": true}"#), crate::t("courses.import.no_version"));
    assert_eq!(says(r#"{"../x.json": {}, "version": "2.0"}"#), crate::t2("courses.import.version", "version", "2.0", "known", "1.0"));
    assert_eq!(says(r#"{"version": 2, "course.json": {}}"#), crate::t2("courses.import.version", "version", "2", "known", "1.0"));
    assert_eq!(says(r#"{"version": {"major": [1, 0], "minor": "a long, long, long, long, long, long, long, long, long text"}}"#), crate::t2("courses.import.version", "version", "null", "known", "1.0"));
    assert_eq!(says("[1, 2]"), crate::t("courses.import.not_course_file"));
    assert_eq!(says("  "), crate::t("courses.import.not_course_file"));
    assert_eq!(read_course_file(&[b'{', 0xff, b'}'], MAX).unwrap_err(), crate::t("courses.import.not_course_file"));
    // Not JSON after all, or more after the object.
    assert!(says(r#"{"version": "1.0", "course.json": {"#).starts_with(crate::t1("courses.import.not_json", "why", "").trim_end()));
    assert!(says(r#"{"version": "1.0"} {"version": "1.0"}"#).starts_with(crate::t1("courses.import.not_json", "why", "").trim_end()));
}

#[test]
fn a_file_larger_than_a_course_file_is_never_held() {
    // 400,000 numbers are under a megabyte in the upload and far over it as a stored (pretty-printed) file.
    let numbers = vec!["1"; 400_000].join(",");
    let text = format!(r#"{{"version": "1.0", "course.json": {{}}, "lessons/big.json": {{"x": [{numbers}]}}, "lessons/after.json": {{}}}}"#);
    assert!(text.len() < courses::MAX_FILE_BYTES);
    assert_eq!(read_course_file(text.as_bytes(), MAX).unwrap_err(), file_too_large("lessons/big.json"));
    // The budget itself: what fits comes back whole, what does not comes back as nothing, and the walk goes on after it.
    let tree = |text: &str, budget: usize| {
        struct One(usize);
        impl<'de> Visitor<'de> for One {
            type Value = (Option<Value>, Option<String>);
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                map.next_key::<String>()?;
                let value = bounded_value(&mut map, self.0)?;
                let next = map.next_key::<String>()?;
                while map.next_value::<IgnoredAny>().is_ok() && map.next_key::<IgnoredAny>()?.is_some() {}
                Ok((value, next))
            }
        }
        serde_json::Deserializer::from_str(text).deserialize_map(One(budget)).unwrap()
    };
    let text = r#"{"a": {"k": [1, 2.5, -3, true, null, "four"], "m": {}}, "next": 0}"#;
    assert_eq!(tree(text, 1000), (Some(json!({"k": [1, 2.5, -3, true, null, "four"], "m": {}})), Some("next".into())));
    // 9 values at 4 each, the keys "k" and "m", and "four": 42.
    assert_eq!(tree(text, 42).0, Some(json!({"k": [1, 2.5, -3, true, null, "four"], "m": {}})));
    for budget in 0..42 {
        assert_eq!(tree(text, budget), (None, Some("next".into())), "{budget}");
    }
    // A picture of exactly the largest size passes; one byte more is the file-size refusal.
    let svg = |len: usize| format!("<svg>{}</svg>", " ".repeat(len - 11));
    let with = |len: usize| format!(r#"{{"version": "1.0", "pictures/p.svg": {}}}"#, json!(svg(len)));
    assert_eq!(read_course_file(with(courses::MAX_FILE_BYTES).as_bytes(), MAX).unwrap().0[0].content.len(), courses::MAX_FILE_BYTES);
    assert_eq!(read_course_file(with(courses::MAX_FILE_BYTES + 1).as_bytes(), MAX).unwrap_err(), file_too_large("pictures/p.svg"));
    assert_eq!(read_course_file(with(courses::MAX_FILE_BYTES + 100).as_bytes(), MAX).unwrap_err(), file_too_large("pictures/p.svg"));
    // The files together are held to the course limit as they are read.
    let two = format!(r#"{{"version": "1.0", "pictures/a.svg": {0}, "pictures/b.svg": {0}}}"#, json!(svg(600)));
    assert_eq!(read_course_file(two.as_bytes(), 1200).unwrap().0.len(), 2);
    assert_eq!(read_course_file(two.as_bytes(), 1199).unwrap_err(), crate::t1("courses.import.course_too_big", "max", courses::megabytes(1199)));
}

// ---------- the route ----------

struct Site {
    rt: tokio::runtime::Runtime,
    state: Arc<AppState>,
    base: String,
    agent: ureq::Agent,
    /// The owner, and their session cookie.
    ann: i64,
    cookie: String,
}

/// A test server with an owner (ann) who has one starter course, `src-abc123`.
fn site(limits: courses::Limits) -> Site {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let mut state = crate::routes::test_state(false);
    let builtin = courses::Courses::load_builtin(std::path::Path::new("data")).unwrap();
    Arc::get_mut(&mut state).unwrap().courses = Arc::new(builtin.with_limits(limits));
    let ann = state.db.with(|c| crate::auth::create_user(c, "ann@example.org", "x")).unwrap();
    state.db.with(|c| c.execute("UPDATE users SET owner = 1 WHERE id = ?1", [ann])).unwrap();
    let cookie = format!("sid={}", state.db.with(|c| crate::auth::create_session(c, ann)).unwrap());
    state.db.with(|c| courses::create_course(c, ann, SRC, "Round trip", &courses::starter_files(SRC, "Round trip"))).unwrap();
    let app = crate::routes::router(state.clone());
    let base = rt.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://{addr}")
    });
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).max_redirects(0).build().into();
    Site { rt, state, base, agent, ann, cookie }
}

const SRC: &str = "src-abc123";

impl Site {
    /// Post `body` to the import as `content_type`: the status, and the redirect's target or the page.
    fn post(&self, cookie: &str, content_type: &str, body: &[u8]) -> (u16, String) {
        let mut r = self.agent.post(&format!("{}/courses/import", self.base)).header("cookie", cookie).header("content-type", content_type).send(body).unwrap();
        let to = r.headers().get("location").map(|v| v.to_str().unwrap().to_string());
        (r.status().as_u16(), to.unwrap_or_else(|| r.body_mut().read_to_string().unwrap()))
    }

    /// Add the course file `file` through the form, as a browser sends it.
    fn import(&self, cookie: &str, file: &[u8]) -> (u16, String) {
        self.post(cookie, &format!("multipart/form-data; boundary={B}"), &form(&[("file", Some("course.json"), file)]))
    }

    /// The new course's id, from a successful import's redirect to its editor.
    fn added(&self, file: &[u8]) -> String {
        let (status, to) = self.import(&self.cookie, file);
        assert_eq!(status, 303, "{to:.600}");
        to.strip_prefix("/courses/").and_then(|rest| rest.strip_suffix("?notice=imported")).unwrap_or_else(|| panic!("{to}")).to_string()
    }

    fn get(&self, cookie: &str, path: &str) -> ureq::http::Response<ureq::Body> {
        self.agent.get(&format!("{}{path}", self.base)).header("cookie", cookie).call().unwrap()
    }

    fn page(&self, cookie: &str, path: &str) -> String {
        self.get(cookie, path).body_mut().read_to_string().unwrap()
    }

    /// Course `id`'s download.
    fn export(&self, id: &str) -> Value {
        serde_json::from_str(&self.page(&self.cookie, &format!("/courses/{id}/export.json"))).unwrap()
    }

    /// How many courses there are, anybody's.
    fn count(&self) -> i64 {
        self.state.db.with(|c| c.query_row("SELECT COUNT(*) FROM courses", [], |r| r.get(0))).unwrap()
    }

    /// Another account with the permission bits `perms`, and its cookie.
    fn account(&self, email: &str, perms: i64) -> String {
        let uid = self.state.db.with(|c| crate::auth::create_user(c, email, "x")).unwrap();
        self.state.db.with(|c| c.execute("UPDATE users SET perms = ?2, preset_id = NULL WHERE id = ?1", rusqlite::params![uid, perms])).unwrap();
        format!("sid={}", self.state.db.with(|c| crate::auth::create_session(c, uid)).unwrap())
    }
}

/// The page's text with its HTML escapes undone, to find a message with quotes in it.
fn unescaped(page: &str) -> String {
    let mut s = page.to_string();
    for (from, to) in [("&#34;", "\""), ("&quot;", "\""), ("&#39;", "'"), ("&#x27;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")] {
        s = s.replace(from, to);
    }
    s
}

/// A download's files without what a new course changes: the manifest's id.
fn without_id(mut file: Value) -> Value {
    file["course.json"].as_object_mut().unwrap().remove("id");
    file
}

/// Round trip: a course's download, added from the file, is a new course of
/// the account's own with the same files (its manifest's id is its own), it
/// loads, and it opens in the editor with the notice.
#[test]
fn a_downloaded_course_is_added_from_its_file() {
    let s = site(courses::Limits::default());
    let file = s.export(SRC);
    assert_eq!(file["version"], "1.0");
    let (status, to) = s.import(&s.cookie, file.to_string().as_bytes());
    assert_eq!(status, 303, "{to:.600}");
    let id = to.strip_prefix("/courses/").unwrap().strip_suffix("?notice=imported").unwrap().to_string();
    assert_ne!(id, SRC);
    assert_eq!(s.count(), 2);
    let again = s.export(&id);
    assert_eq!(again["course.json"]["id"], json!(id));
    assert_eq!(again["course.json"]["title"], "Round trip");
    assert_eq!(without_id(again), without_id(file.clone()));
    let row = s.state.db.with(|c| courses::course(c, &id)).unwrap().unwrap();
    assert_eq!((row.owner_id, row.title.as_str(), row.error, row.state), (s.ann, "Round trip", None, courses::CourseState::Ready));
    // The editor opens on it and says where it came from.
    let editor = s.page(&s.cookie, &to);
    assert!(editor.contains(&crate::t("courses.import.added")), "{editor:.2000}");
    assert!(editor.contains(r#"data-loads="true""#));
    // The file as the download writes it (pretty-printed), and with the version last.
    let pretty = serde_json::to_string_pretty(&file).unwrap();
    let mut last = file.as_object().unwrap().clone();
    last.remove("version");
    let last = format!("{}, \"version\": \"1.0\"}}", serde_json::to_string(&last).unwrap().strip_suffix('}').unwrap());
    for text in [pretty, last] {
        let id = s.added(text.as_bytes());
        assert_eq!(without_id(s.export(&id)), without_id(file.clone()));
    }
    // The same file twice is two courses; the first is untouched.
    assert_eq!(s.count(), 4);
    assert_eq!(s.export(SRC), file);
    // The form is on Courses, and says how large a file may be.
    let courses_page = s.page(&s.cookie, "/courses");
    assert!(courses_page.contains(r#"data-testid="courses-import-form""#) && courses_page.contains(r#"enctype="multipart/form-data""#));
    assert!(courses_page.contains("25 MB"), "the page states the limit");
}

/// Nothing is made from a file that is not a course's download, that this
/// build cannot read, that reaches outside the course or that would not
/// load, and the Courses page says why with the form still there.
#[test]
fn a_file_that_would_not_load_makes_nothing() {
    let s = site(courses::Limits::default());
    let file = s.export(SRC);
    let lesson = file.as_object().unwrap().keys().find(|k| k.starts_with("lessons/")).unwrap().clone();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut f = file.clone();
        change(&mut f);
        f.to_string()
    };
    let version = |v: &str| crate::t2("courses.import.version", "version", v, "known", "1.0");
    let bad_path = |p: &str| crate::t1("courses.file.bad_path", "path", p);
    let many: String = (0..=courses::MAX_FILES).map(|i| format!(r#", "lessons/l{i}.json": {{}}"#)).collect();
    let twice = file.to_string().replacen('{', &format!("{{\"{lesson}\": {{}},"), 1);
    let cases: Vec<(String, String)> = vec![
        ("this is not json".into(), crate::t("courses.import.not_course_file")),
        ("[1]".into(), crate::t("courses.import.not_course_file")),
        (r#"{"version": "1.0", "course.json": {"id": "#.into(), crate::t1("courses.import.not_json", "why", "")),
        (with(&|f| drop(f.as_object_mut().unwrap().remove("version"))), crate::t("courses.import.no_version")),
        (with(&|f| f["version"] = json!("2.0")), version("2.0")),
        (with(&|f| f["version"] = json!(1.0)), version("1.0")),
        (with(&|f| f["../x.json"] = json!({})), bad_path("../x.json")),
        (with(&|f| f["/etc/passwd"] = json!({})), bad_path("/etc/passwd")),
        (with(&|f| f["lessons/../../course.json"] = json!({})), bad_path("lessons/../../course.json")),
        (with(&|f| f["notes.txt"] = json!("hello")), bad_path("notes.txt")),
        // Neither an object nor a string where a file should be.
        (with(&|f| f[&lesson] = json!(5)), crate::t1("courses.import.not_a_file", "path", &lesson)),
        (with(&|f| f[&lesson] = json!([{"id": "x"}])), crate::t1("courses.import.not_a_file", "path", &lesson)),
        (with(&|f| f["pictures/p.svg"] = json!({"svg": true})), crate::t("courses.file.not_svg")),
        (with(&|f| f["pictures/p.svg"] = json!("<html><script>alert(1)</script></html>")), crate::t("courses.file.not_svg")),
        (twice, crate::t1("courses.import.duplicate", "path", &lesson)),
        (format!(r#"{{"version": "1.0", "course.json": {{}}{many}}}"#), crate::t1("courses.editor.too_many_files", "max", courses::MAX_FILES)),
        (with(&|f| drop(f.as_object_mut().unwrap().remove("course.json"))), crate::t("courses.import.no_manifest")),
        // A lesson that breaks the course's rules: the reason is the editor's.
        (with(&|f| drop(f[&lesson].as_object_mut().unwrap().remove("id"))), crate::t1("courses.import.not_loaded", "why", "")),
        (with(&|f| f["course.json"] = json!({"title": "No units"})), crate::t1("courses.import.not_loaded", "why", "")),
    ];
    for (content, says) in &cases {
        let (status, page) = s.import(&s.cookie, content.as_bytes());
        assert_eq!(status, 200, "{content:.80}: {page:.300}");
        let notice = unescaped(page.split(r#"data-testid="courses-notice">"#).nth(1).unwrap_or_else(|| panic!("no notice for {content:.80}")).split("</p>").next().unwrap());
        // (A refusal worded by `Problem` starts with a capital.)
        assert!(notice.to_lowercase().contains(says.trim_end().to_lowercase().as_str()), "{content:.80}: {says:?} is not in {notice:?}");
        assert!(page.contains(r#"data-testid="courses-import-form""#));
        assert_eq!(s.count(), 1, "{content:.80}");
    }
    // A string where a lesson should be is that lesson's text, and it is not JSON.
    let (status, page) = s.import(&s.cookie, with(&|f| f[&lesson] = json!("Lesson one: greetings")).as_bytes());
    assert!(status == 200 && page.contains(r#"data-testid="courses-notice""#) && s.count() == 1);
    // What a form can send that is not one file.
    let multipart = format!("multipart/form-data; boundary={B}");
    let whole = form(&[("file", Some("course.json"), file.to_string().as_bytes())]);
    let sent: Vec<(&str, Vec<u8>, String)> = vec![
        (&multipart, form(&[("file", Some(""), b"")]), crate::t("courses.import.empty")),
        (&multipart, form(&[("note", None, b"hello")]), crate::t("courses.import.no_file")),
        (&multipart, whole[..whole.len() - 60].to_vec(), crate::t("courses.import.cut_off")),
        ("application/x-www-form-urlencoded", b"content=%7B%7D".to_vec(), crate::t("courses.import.no_file")),
        ("application/json", file.to_string().into_bytes(), crate::t("courses.import.no_file")),
    ];
    for (content_type, body, says) in &sent {
        let (status, page) = s.post(&s.cookie, content_type, body);
        assert!(status == 200 && page.contains(says.as_str()), "{content_type}: {says:?} is not in {page:.300}");
        assert_eq!(s.count(), 1);
    }
    // After all that the good file still goes in.
    s.added(file.to_string().as_bytes());
}

/// The upload limit (25 MB, stated on the page) and the course limits, which
/// still apply to what is in the file.
#[test]
fn the_limits_hold() {
    let limits = courses::Limits { max_courses: 3, course_bytes: 40_000, account_bytes: 60_000 };
    let s = site(limits);
    let file = s.export(SRC);
    let too_big = crate::t1("courses.import.too_big", "max", "25 MB");
    // A body over the limit is refused with the page, not a bare error; so is a file part over it.
    let padded = |len: usize| format!(r#"{{"version": "1.0", "x": "{}"}}"#, "y".repeat(len)).into_bytes();
    for len in [MAX_IMPORT_BYTES + ENVELOPE_BYTES, MAX_IMPORT_BYTES] {
        let (status, page) = s.import(&s.cookie, &padded(len));
        assert!(status == 200 && page.contains(&too_big) && page.contains(r#"data-testid="courses-import-form""#), "{len}: {status} {page:.300}");
    }
    // A body as large as a file may be is read, far past the 2 MB of the other large routes (it is refused for what is in it).
    let (status, page) = s.import(&s.cookie, &padded(MAX_IMPORT_BYTES - 100));
    assert!(status == 200 && unescaped(&page).contains(&crate::t1("courses.file.bad_path", "path", "x")), "{status} {page:.300}");
    assert_eq!(s.count(), 1);

    // A course over the course limit, whatever the file's size.
    let picture = |len: usize| json!(format!("<svg>{}</svg>", " ".repeat(len)));
    let mut heavy = file.clone();
    heavy["pictures/a.svg"] = picture(30_000);
    heavy["pictures/b.svg"] = picture(30_000);
    let (status, page) = s.import(&s.cookie, heavy.to_string().as_bytes());
    assert!(status == 200 && page.contains(&crate::t1("courses.import.course_too_big", "max", courses::megabytes(40_000))), "{status} {page:.300}");
    // All of the account's courses together.
    let mut medium = file.clone();
    medium["pictures/a.svg"] = picture(30_000);
    s.added(medium.to_string().as_bytes());
    let (status, page) = s.import(&s.cookie, medium.to_string().as_bytes());
    assert!(status == 200 && unescaped(&page).contains(&crate::t1("courses.import.no_room", "max", courses::megabytes(60_000))), "{status} {page:.300}");
    assert_eq!(s.count(), 2);
    // The number of courses, with the course list's notice.
    s.added(file.to_string().as_bytes());
    assert_eq!(s.import(&s.cookie, file.to_string().as_bytes()), (303, "/courses?notice=course-count-3".to_string()));
    assert_eq!(s.count(), 3);
}

/// Needs Create courses, as Create a course and Copy do: without it the
/// route answers 403, nothing is made and the page has no form. A request
/// from another site is refused like any other form's.
#[test]
fn adding_from_a_file_needs_create_courses() {
    let s = site(courses::Limits::default());
    let file = s.export(SRC).to_string();
    let student = s.account("stu@example.org", 0);
    let teacher = s.account("tea@example.org", 1);
    assert_eq!(s.import(&student, file.as_bytes()).0, 403);
    assert_eq!(s.count(), 1);
    assert!(!s.page(&student, "/courses").contains("courses-import"));
    // Signed out: to the sign-in page.
    let (status, to) = s.import("sid=nobody", file.as_bytes());
    assert!(status == 303 && to.starts_with("/login"), "{status} {to:.200}");
    // With the permission the course is the account's own, not the owner's.
    assert!(s.page(&teacher, "/courses").contains(r#"data-testid="courses-import-form""#));
    let (status, to) = s.import(&teacher, file.as_bytes());
    assert_eq!(status, 303, "{to:.300}");
    let id = to.strip_prefix("/courses/").unwrap().split('?').next().unwrap().to_string();
    assert_ne!(s.state.db.with(|c| courses::course(c, &id)).unwrap().unwrap().owner_id, s.ann);
    assert_eq!(s.get(&s.cookie, &format!("/courses/{id}")).status(), 404, "another account's course");
    // The cross-site check reads headers, so it covers a multipart form too.
    let body = form(&[("file", Some("course.json"), file.as_bytes())]);
    for (name, value) in [("sec-fetch-site", "cross-site"), ("origin", "https://elsewhere.example")] {
        let r = s.agent.post(&format!("{}/courses/import", s.base)).header("cookie", &s.cookie).header(name, value).header("content-type", &format!("multipart/form-data; boundary={B}")).send(&body[..]).unwrap();
        assert_eq!(r.status(), 403, "{name}");
    }
    assert_eq!(s.count(), 2);
}

/// A built-in course's files, as its download would hold them, come back as
/// a course that loads with the same lessons.
#[test]
fn a_built_in_course_is_added_from_its_files() {
    let s = site(courses::Limits::default());
    let files = s.state.courses.builtin_files("spanish").unwrap().unwrap();
    let mut file = serde_json::Map::new();
    file.insert("version".into(), json!("1.0"));
    for f in &files {
        file.insert(f.path.clone(), serde_json::from_str(&f.content).unwrap_or(Value::String(f.content.clone())));
    }
    let id = s.added(serde_json::to_string_pretty(&file).unwrap().as_bytes());
    let row = s.state.db.with(|c| courses::course(c, &id)).unwrap().unwrap();
    assert_eq!(row.error, None);
    let original = s.state.courses.builtin_by_id("spanish").unwrap();
    assert_eq!(row.title, original.title());
    let mut expected = Value::Object(file);
    expected["course.json"]["id"] = json!(id);
    assert_eq!(s.export(&id), expected);
    // It opens and has the lessons the built-in course has.
    let store = s.rt.block_on(s.state.courses.get(&s.state.db, &id)).unwrap().unwrap();
    let built = s.state.courses.builtin_store("spanish").unwrap();
    let slugs = |c: &ContentStore| c.lessons().iter().map(|l| l.slug.clone()).collect::<Vec<_>>();
    assert!(!slugs(&store).is_empty());
    assert_eq!(slugs(&store), slugs(&built));
}

/// A picture in an added course is somebody else's SVG. It is only ever
/// served as a picture under a policy that runs no script, and lesson text
/// shows it through `<img>`, where a browser runs none either.
#[test]
fn an_added_courses_pictures_cannot_run_script() {
    let s = site(courses::Limits::default());
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" onload=\"alert(1)\"><script>alert(document.cookie)</script><a href=\"javascript:alert(2)\">x</a></svg>";
    let mut file = s.export(SRC);
    file["pictures/room.svg"] = json!(svg);
    let lesson = file.as_object().unwrap().keys().find(|k| k.starts_with("lessons/")).unwrap().clone();
    file[&lesson]["content"] = json!("## A room\n\n![room](pictures/room.svg)\n\n<script>alert(3)</script> <img src=x onerror=alert(4)>");
    let id = s.added(file.to_string().as_bytes());
    assert_eq!(s.export(&id)["pictures/room.svg"], json!(svg), "stored as it came");
    // The picture, opened by its address in the course.
    let opened = s.agent.post(&format!("{}/courses/open/{id}", s.base)).header("cookie", &s.cookie).send_empty().unwrap();
    assert_eq!(opened.status(), 303);
    let mut picture = s.get(&s.cookie, "/pictures/room.svg");
    let header = |r: &ureq::http::Response<ureq::Body>, name: &str| r.headers().get(name).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
    assert_eq!(picture.status(), 200);
    assert_eq!(header(&picture, "content-type"), "image/svg+xml");
    assert_eq!(header(&picture, "x-content-type-options"), "nosniff");
    let csp = header(&picture, "content-security-policy");
    assert!(csp.contains("default-src 'none'"), "{csp}");
    assert!(!csp.contains("script-src") && !csp.contains("'self'"), "no source of script is allowed: {csp}");
    assert_eq!(header(&picture, "x-frame-options"), "DENY");
    assert_eq!(picture.body_mut().read_to_string().unwrap(), svg);
    // In the lesson it is an <img>, and the lesson's own HTML is shown as text.
    let store = s.rt.block_on(s.state.courses.get(&s.state.db, &id)).unwrap().unwrap();
    let slug = store.lessons()[0].slug.clone();
    let page = s.page(&s.cookie, &format!("/lessons/{slug}"));
    assert!(page.contains(r#"<img src="pictures/room.svg" alt="room" />"#), "{page:.3000}");
    assert!(!page.contains("<script>alert") && !page.contains("<svg xmlns") && !page.contains("<img src=x"), "nothing of the file's is inline markup");
    assert!(page.contains("&lt;script&gt;alert(3)"));
}

/// One import at a time: several sent together each wait their turn and all
/// are added.
#[test]
fn imports_sent_together_all_succeed() {
    let s = site(courses::Limits::default());
    let file = s.export(SRC).to_string();
    let body = form(&[("file", Some("course.json"), file.as_bytes())]);
    let posts: Vec<_> = (0..4)
        .map(|_| {
            let (agent, url, cookie, body) = (s.agent.clone(), format!("{}/courses/import", s.base), s.cookie.clone(), body.clone());
            std::thread::spawn(move || agent.post(&url).header("cookie", &cookie).header("content-type", &format!("multipart/form-data; boundary={B}")).send(&body[..]).unwrap().status().as_u16())
        })
        .collect();
    for p in posts {
        assert_eq!(p.join().unwrap(), 303);
    }
    assert_eq!(s.count(), 5);
    // While an import holds the lock, another waits and then goes through.
    let held = s.rt.block_on(ONE_AT_A_TIME.lock());
    let (agent, url, cookie) = (s.agent.clone(), format!("{}/courses/import", s.base), s.cookie.clone());
    let waiting = std::thread::spawn(move || agent.post(&url).header("cookie", &cookie).header("content-type", &format!("multipart/form-data; boundary={B}")).send(&body[..]).unwrap().status().as_u16());
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(s.count(), 5, "nothing is read or made while another import runs");
    assert!(!waiting.is_finished());
    drop(held);
    assert_eq!(waiting.join().unwrap(), 303);
    assert_eq!(s.count(), 6);
}
