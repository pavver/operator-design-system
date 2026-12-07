use super::*;

fn opts() -> Vec<ComboOption> {
    vec![
        ComboOption::new("light.kitchen")
            .label("Kitchen")
            .section("Lights"),
        ComboOption::new("light.hall")
            .label("Hall")
            .section("Lights"),
        ComboOption::new("sensor.temp")
            .label("Temperature")
            .detail("°C")
            .section("Sensors"),
        ComboOption::new("plain"),
    ]
}

#[test]
fn rows_group_consecutive_sections() {
    let rows = filter_rows(&opts(), "");
    let keys: Vec<String> = rows.iter().map(ComboRow::key).collect();
    assert_eq!(
        keys,
        [
            "\u{1}Lights",
            "light.kitchen",
            "light.hall",
            "\u{1}Sensors",
            "sensor.temp",
            "plain"
        ]
    );
    assert_eq!(option_count(&rows), 4);
}

#[test]
fn filtering_matches_label_or_value_and_drops_empty_sections() {
    let rows = filter_rows(&opts(), "SENSOR");
    assert_eq!(rows.len(), 2);
    assert_eq!(row_of(&rows, 0), Some(1));
    assert_eq!(
        option_at(&rows, 0).map(|o| o.value),
        Some("sensor.temp".into())
    );
    assert_eq!(filter_rows(&opts(), "hall").len(), 2);
    assert!(filter_rows(&opts(), "zzz").is_empty());
}

fn values(rows: &[ComboRow]) -> Vec<String> {
    rows.iter().map(ComboRow::key).collect()
}

#[test]
fn options_starting_with_the_query_come_first() {
    let options: Vec<ComboOption> = ["Apparent power", "Power", "Reactive power", "Power factor"]
        .map(ComboOption::from)
        .to_vec();
    assert_eq!(
        values(&filter_rows(&options, "pow")),
        ["Power", "Power factor", "Apparent power", "Reactive power"]
    );
    // Without a query the caller's order stays.
    assert_eq!(values(&filter_rows(&options, ""))[0], "Apparent power");
}

#[test]
fn ranking_keeps_sections_together() {
    let options = vec![
        ComboOption::new("a").label("Wall lamp").section("Home"),
        ComboOption::new("b").label("Lamp").section("Garden"),
        ComboOption::new("c").label("Old lamp").section("Garden"),
        ComboOption::new("lamp.d").label("Torch").section("Shed"),
    ];
    assert_eq!(
        values(&filter_rows(&options, "LAMP")),
        [
            "\u{1}Garden",
            "b",
            "c",
            "\u{1}Shed",
            "lamp.d",
            "\u{1}Home",
            "a"
        ]
    );
}

#[test]
fn keywords_are_searched_and_an_equal_one_ranks_high() {
    let options = vec![
        ComboOption::new("energy").keywords(["kWh", "watt hour"]),
        ComboOption::new("power").keywords(["W", "kW"]),
        ComboOption::new("ratio")
            .label("Percentage")
            .keywords(["%"]),
    ];
    assert_eq!(values(&filter_rows(&options, "kw")), ["power", "energy"]);
    assert_eq!(values(&filter_rows(&options, "%")), ["ratio"]);
    assert!(find_exact(&options, "%").is_none());
}

#[test]
fn step_wraps_and_survives_empty_lists() {
    assert_eq!(step(0, 3, -1), 2);
    assert_eq!(step(2, 3, 1), 0);
    assert_eq!(step(5, 0, 1), 0);
}

#[test]
fn display_and_exact_lookup_use_labels() {
    let o = opts();
    assert_eq!(display_text(&o, "light.hall"), "Hall");
    assert_eq!(display_text(&o, "unknown"), "unknown");
    assert_eq!(
        find_exact(&o, "kitchen").map(|o| o.value),
        Some("light.kitchen".into())
    );
    assert_eq!(
        find_exact(&o, "PLAIN").map(|o| o.value),
        Some("plain".into())
    );
    assert!(find_exact(&o, "kit").is_none());
}

#[test]
fn test_handle_combobox_key() {
    use super::input::{ComboKeyAction, handle_combobox_key};
    assert_eq!(handle_combobox_key("ArrowDown"), Some(ComboKeyAction::Down));
    assert_eq!(handle_combobox_key("ArrowUp"), Some(ComboKeyAction::Up));
    assert_eq!(handle_combobox_key("Enter"), Some(ComboKeyAction::Enter));
    assert_eq!(handle_combobox_key("Escape"), Some(ComboKeyAction::Escape));
    assert_eq!(handle_combobox_key("Tab"), None);
}

#[test]
fn test_resolve_settle() {
    let o = opts();
    assert!(matches!(
        resolve_settle(&o, "Hall", "Hall", false, None),
        SettleAction::Unchanged
    ));
    assert!(matches!(
        resolve_settle(&o, "Kitchen", "unknown", false, None),
        SettleAction::Commit(v) if v == "light.kitchen"
    ));
    assert!(matches!(
        resolve_settle(&o, "custom_val", "unknown", true, None),
        SettleAction::Commit(v) if v == "custom_val"
    ));
    assert!(matches!(
        resolve_settle(&o, "nonexistent", "Kitchen", false, None),
        SettleAction::ResetToShown
    ));
}
