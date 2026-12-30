use folderboard_core::{apply, parse, BoardError, Date, Edit, Role, State};

const SRC: &str = "# X\n> old\n\n## Task\n- [x] Menu\n- [/] Payments 60% @2027-01-10\n- [ ] SEO pages\n\n## Me\n- [ ] Hosting\n\n## Notes\nfree text\n";

fn ok(src: &str, e: Edit) -> String {
    apply(src, &e).expect("edit applies")
}
fn state(q: &str, state: State) -> Edit {
    Edit::State { query: q.into(), state, percent: None }
}

#[test]
fn changes_only_the_matching_line() {
    let out = ok(SRC, Edit::State { query: "pay".into(), state: State::Doing, percent: Some(80) });
    assert_eq!(out, SRC.replace("Payments 60%", "Payments 80%"));
}

#[test]
fn done_drops_percent_and_keeps_due() {
    let out = ok(SRC, state("payments", State::Done));
    assert!(out.contains("- [x] Payments @2027-01-10\n"));
}

#[test]
fn preserves_crlf_indent_and_bullet() {
    let out = ok("## Task\r\n  * [ ] A\r\n- [ ] B\r\n", state("a", State::Done));
    assert_eq!(out, "## Task\r\n  * [x] A\r\n- [ ] B\r\n");
}

#[test]
fn exact_match_wins_and_ambiguity_is_an_error() {
    let src = "## Task\n- [ ] Menu\n- [ ] Menu photos\n- [ ] Pay A\n- [ ] Pay B\n";
    assert!(ok(src, state("menu", State::Done)).contains("- [x] Menu\n- [ ] Menu photos"));
    assert!(matches!(apply(src, &state("pay", State::Done)), Err(BoardError::Ambiguous { .. })));
    assert!(matches!(apply(src, &state("zzz", State::Done)), Err(BoardError::NotFound(_))));
}

#[test]
fn adds_to_existing_or_new_section() {
    let add = |role, text: &str| Edit::Add { role, text: text.into(), due: Date::parse("2027-01-09") };
    let out = ok(SRC, add(Role::Me, "Call"));
    assert!(out.contains("- [ ] Hosting\n- [ ] Call @2027-01-09\n\n## Notes"));
    let out = ok(SRC, add(Role::Client, "Photos"));
    assert_eq!(parse(&out).sections.len(), 4);
    assert!(out.ends_with("\n## Client\n- [ ] Photos @2027-01-09\n"));
    let out = ok("# X", add(Role::Task, "First"));
    assert_eq!(out, "# X\n\n## Task\n- [ ] First @2027-01-09\n");
}

#[test]
fn rejects_text_that_would_break_the_file() {
    let bad = |t: &str| apply(SRC, &Edit::Add { role: Role::Me, text: t.into(), due: None });
    assert!(matches!(bad("a\n## Task"), Err(BoardError::InvalidText)));
    assert!(matches!(bad("red \u{1b}[31m"), Err(BoardError::InvalidText)));
    assert!(matches!(bad("  "), Err(BoardError::InvalidText)));
    assert!(matches!(apply(SRC, &Edit::Recap("a\nb".into())), Err(BoardError::InvalidText)));
}

#[test]
fn sets_recap_removes_and_prunes() {
    assert_eq!(ok(SRC, Edit::Recap("new".into())), SRC.replace("> old", "> new"));
    assert_eq!(ok("# X\n## Me\n", Edit::Recap("hi".into())), "# X\n> hi\n## Me\n");
    assert_eq!(ok(SRC, Edit::Remove("seo".into())), SRC.replace("- [ ] SEO pages\n", ""));
    let once = ok(SRC, Edit::Prune);
    assert!(once.contains("## Task\n- [/] Payments 60% @2027-01-10\n- [ ] SEO pages\ndone: 1\n"));
    let twice = ok(&ok(&once, state("seo", State::Done)), Edit::Prune);
    assert!(twice.contains("done: 2\n") && !twice.contains("done: 1\n"));
}

#[test]
fn toggles_by_line_only_if_text_still_matches() {
    let e = |text: &str| Edit::ToggleLine { line: 6, text: text.into() };
    assert!(ok(SRC, e("SEO pages")).contains("- [x] SEO pages"));
    assert!(matches!(apply(SRC, &e("Other")), Err(BoardError::Stale)));
}

#[test]
fn moves_due_date() {
    let e = |d: Option<&str>| Edit::Due { query: "pay".into(), due: d.and_then(Date::parse) };
    assert!(ok(SRC, e(Some("2027-02-01"))).contains("Payments 60% @2027-02-01"));
    assert!(ok(SRC, e(None)).contains("Payments 60%\n"));
}
