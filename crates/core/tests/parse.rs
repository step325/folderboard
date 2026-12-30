use folderboard_core::{parse, Date, Metrics, Role, State};

const SAMPLE: &str = "\
# Harbour Café
> Menu online. Next: payments.
2026-12-20 -> 2027-01-20

## Task
- [x] Menu
- [/] Payments 60% @2027-01-10
- [ ] SEO
- [!] Domain: waiting for DNS
done: 2

## Me
- [ ] Renew hosting @2027-01-05

## Client
- [ ] Ask for photos

## Notes
- [ ] not tracked elsewhere
";

fn day(s: &str) -> Date {
    Date::parse(s).expect("valid date")
}

#[test]
fn reads_header_and_sections() {
    let b = parse(SAMPLE);
    assert_eq!(b.title, "Harbour Café");
    assert_eq!(b.recap, "Menu online. Next: payments.");
    assert_eq!(b.start, Some(day("2026-12-20")));
    assert_eq!(b.due, Some(day("2027-01-20")));
    let roles: Vec<_> = b.sections.iter().map(|s| s.role).collect();
    assert_eq!(roles, [Role::Task, Role::Me, Role::Client, Role::Other]);
    assert_eq!(b.sections[0].archived, 2);
}

#[test]
fn reads_items() {
    let b = parse(SAMPLE);
    let t = &b.sections[0].items;
    assert_eq!(t[0].state, State::Done);
    assert_eq!((t[1].state, t[1].percent), (State::Doing, Some(60)));
    assert_eq!(t[1].text, "Payments");
    assert_eq!(t[1].due, Some(day("2027-01-10")));
    assert_eq!(t[3].state, State::Blocked);
    assert_eq!(t[3].text, "Domain: waiting for DNS");
}

#[test]
fn accepts_italian_headings_due_only_unicode_arrow_and_crlf() {
    let b = parse("\u{feff}# X\r\n→ 2027-02-01\r\n## Da fare io\r\n- [X] a\r\n## Cliente\r\n* [ ] b\r\n");
    assert_eq!(b.title, "X");
    assert_eq!((b.start, b.due), (None, Some(day("2027-02-01"))));
    assert_eq!(b.sections[0].role, Role::Me);
    assert_eq!(b.sections[0].items[0].state, State::Done);
    assert_eq!(b.sections[1].role, Role::Client);
    assert_eq!(b.sections[1].items[0].text, "b");
}

#[test]
fn keeps_text_that_only_looks_like_metadata() {
    let b = parse("## Task\n- [ ] Raise margin to 30% of revenue\n- [ ] Mail bob@site.com\n- [ ] Odd 250%\n- [ ] Bad @2027-02-30\n");
    let texts: Vec<_> = b.sections[0].items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(texts, ["Raise margin to 30% of revenue", "Mail bob@site.com", "Odd 250%", "Bad @2027-02-30"]);
}

#[test]
fn ignores_code_fences_and_handles_empty_input() {
    let b = parse("## Task\n```\n- [ ] sample\n```\n- [ ] real\n");
    assert_eq!(b.sections[0].items.len(), 1);
    assert!(parse("").sections.is_empty());
}

#[test]
fn metrics_count_only_project_work_towards_progress() {
    let m = Metrics::of(&parse(SAMPLE), day("2027-01-04"));
    // task: 100+60+0+0 plus 2 archived = 360/6; the other sections do not count
    assert_eq!(m.percent, Some(60));
    assert_eq!((m.done, m.total), (3, 6));
    assert_eq!(m.days_left, Some(16));
    assert_eq!(m.time_percent, Some(48));
    assert_eq!(m.gap, Some(12));
    assert_eq!((m.overdue, m.blocked), (0, 1));
}

#[test]
fn metrics_flag_overdue_and_survive_odd_ranges() {
    let m = Metrics::of(&parse(SAMPLE), day("2027-01-25"));
    assert_eq!(m.overdue, 2);
    assert_eq!((m.days_left, m.time_percent), (Some(-5), Some(100)));
    let m = Metrics::of(&parse("2027-01-20 -> 2027-01-20\n"), day("2027-01-20"));
    assert_eq!((m.percent, m.time_percent, m.gap), (None, Some(100), None));
}

#[test]
fn dates_validate_and_subtract() {
    assert!(Date::parse("2027-02-29").is_none());
    assert!(Date::parse("2028-02-29").is_some());
    assert!(Date::parse("2027-1-5").is_none());
    assert_eq!(day("2027-03-01").days_since(day("2026-12-31")), 60);
    assert_eq!(day("2026-12-30").to_string(), "2026-12-30");
}
