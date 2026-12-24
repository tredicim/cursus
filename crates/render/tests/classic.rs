use std::fs;
use std::path::{Path, PathBuf};

use cursus_core::{EntryKind, Link, Project, ResolvedTarget, YearMonth};
use cursus_render::{compile_pdf, escape, latex_available, render};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn resolved() -> ResolvedTarget {
    let project = Project::load(examples().join("valid")).expect("load valid project");
    let target = project.find_target("acme-swe").expect("find target");

    project.resolve(target).expect("resolve target")
}

#[test]
fn escapes_every_latex_special_character() {
    assert_eq!(
        escape(r"& % $ # _ { } ~ ^ \"),
        r"\& \% \$ \# \_ \{ \} \textasciitilde{} \textasciicircum{} \textbackslash{}"
    );
    assert_eq!(escape("line one\nline two\r\n"), "line one line two  ");
    assert_eq!(
        escape("plain text, Unicode: àèì"),
        "plain text, Unicode: àèì"
    );
}

#[test]
fn rendering_is_deterministic() {
    let target = resolved();

    assert_eq!(render(&target).unwrap(), render(&target).unwrap());
}

#[test]
fn classic_template_matches_the_golden_file() {
    let rendered = render(&resolved()).unwrap();
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/acme-swe.tex");

    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        fs::write(&golden, &rendered).expect("update golden file");
        return;
    }

    let expected = fs::read_to_string(&golden)
        .expect("read golden file")
        .replace("\r\n", "\n");
    assert_eq!(
        rendered, expected,
        "rendered LaTeX changed; run `UPDATE_GOLDEN=1 cargo test -p cursus-render` to update the golden file"
    );
}

#[test]
fn rendered_document_contains_escaped_user_data() {
    let rendered = render(&resolved()).unwrap();

    assert!(rendered.contains("Cursus: a CV builder for \\{LaTeX\\}"));
    assert!(rendered.contains("100\\% deterministic LaTeX \\& PDFs"));
    assert!(rendered.contains("\\textbackslash{} are escaped"));
    assert!(rendered.contains("\\$\\#\\_"));
    assert!(rendered.contains("\\cvsection{Experience}"));
    assert!(rendered.contains("\\cvsection{Projects}"));
}

fn with_special_url() -> ResolvedTarget {
    let mut target = resolved();
    target.entries[0].entry.links = vec![Link {
        label: "a_b".to_owned(),
        url: r"https://example.com/~me/a_b/{id}^$?x=1&y=%20#top".to_owned(),
    }];

    target
}

#[test]
fn link_urls_are_escaped_for_href_and_labels_as_text() {
    let rendered = render(&with_special_url()).unwrap();

    assert!(
        rendered
            .contains(r"\href{https://example.com/~me/a_b/\%7Bid\%7D\%5E$?x=1&y=\%20\#top}{a\_b}")
    );
}

/// Render a single entry with the given dates and return its heading line.
fn heading(kind: EntryKind, start: Option<&str>, end: Option<&str>) -> String {
    let month = |value| YearMonth::parse(value).expect("valid month");
    let mut target = resolved();
    target.entries.truncate(1);

    let entry = &mut target.entries[0].entry;
    entry.kind = kind;
    entry.title = "Sample".to_owned();
    entry.start = start.map(month);
    entry.end = end.map(month);

    render(&target)
        .unwrap()
        .lines()
        .find(|line| line.contains("{\\bfseries Sample}"))
        .expect("entry heading")
        .to_owned()
}

#[test]
fn ongoing_kinds_without_an_end_date_read_as_present() {
    for kind in [
        EntryKind::Experience,
        EntryKind::Education,
        EntryKind::Project,
    ] {
        assert_eq!(
            heading(kind, Some("2025-06"), None),
            r"\noindent{\bfseries Sample}\hfill June 2025 -- Present\par"
        );
    }
}

#[test]
fn an_award_without_an_end_date_shows_a_single_month() {
    assert_eq!(
        heading(EntryKind::Award, Some("2025-06"), None),
        r"\noindent{\bfseries Sample}\hfill June 2025\par"
    );
}

#[test]
fn a_start_and_end_date_render_as_a_range() {
    assert_eq!(
        heading(EntryKind::Experience, Some("2025-06"), Some("2025-09")),
        r"\noindent{\bfseries Sample}\hfill June 2025 -- September 2025\par"
    );
}

#[test]
fn an_entry_without_a_start_date_shows_no_date() {
    assert_eq!(
        heading(EntryKind::Experience, None, None),
        r"\noindent{\bfseries Sample}\par"
    );
}

#[test]
fn compiles_a_link_with_special_characters_when_latex_is_available() {
    if !latex_available() {
        eprintln!("skipping PDF compilation: no LaTeX compiler on PATH");
        return;
    }

    let directory = tempfile::tempdir().expect("create temp directory");
    let tex = directory.path().join("links.tex");
    fs::write(&tex, render(&with_special_url()).unwrap()).expect("write tex");

    compile_pdf(&tex, directory.path()).expect("compile PDF");
}

#[test]
fn compiles_a_pdf_when_a_latex_compiler_is_available() {
    if !latex_available() {
        eprintln!("skipping PDF compilation: no LaTeX compiler on PATH");
        return;
    }

    let directory = tempfile::tempdir().expect("create temp directory");
    let tex = directory.path().join("acme-swe.tex");
    fs::write(&tex, render(&resolved()).unwrap()).expect("write tex");

    let pdf = compile_pdf(&tex, directory.path()).expect("compile PDF");
    let bytes = fs::read(&pdf).expect("read PDF");

    assert!(bytes.starts_with(b"%PDF"), "output is not a PDF");
    assert!(
        !directory.path().join("acme-swe.aux").exists(),
        "auxiliary files should be removed"
    );
}
