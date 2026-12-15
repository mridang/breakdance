use super::counts::assert_counts;
use super::rich::rich;
use super::*;

#[test]
fn a_snapshot_that_uses_every_field_round_trips_exactly() {
    let snap = rich();
    assert_eq!(round_trip(&snap), snap);
}

#[test]
fn a_file_only_location_round_trips_without_a_line() {
    let snap = rich();
    let fetch = index_of(&snap, "example.com/lib.Client.Fetch");
    let file_only = Snapshot {
        symbols: snap
            .symbols
            .iter()
            .enumerate()
            .map(|(i, symbol)| crate::model::Symbol {
                location: (i == fetch).then(|| Location {
                    linked: false,
                    file: "client.go".into(),
                    line: None,
                }),
                ..symbol.clone()
            })
            .collect(),
        ..snap
    };
    assert_eq!(round_trip(&file_only), file_only);
}

#[test]
fn a_location_read_from_a_source_link_stays_marked() {
    let snap = rich();
    let fetch = index_of(&snap, "example.com/lib.Client.Fetch");
    let mut linked = snap;
    linked.symbols[fetch].location = Some(Location {
        linked: true,
        file: "client.go".into(),
        line: Some(3),
    });
    assert_eq!(round_trip(&linked), linked);
}

#[test]
fn a_rich_snapshot_fills_each_table_it_touches() {
    let snap = rich();
    let mut conn = Connection::open_in_memory().unwrap();
    load(&mut conn, &snap).unwrap();
    assert_counts(&conn, &snap);
}

#[test]
fn a_type_arg_keeps_its_position_target_and_nullability() {
    let back = round_trip(&rich());
    let fetch = &back.symbols[index_of(&back, "example.com/lib.Client.Fetch")];
    let returns = fetch.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(returns.text, "List[*Response]");
    assert_eq!(returns.args.len(), 1);
    assert_eq!(
        returns.args[0].target.as_deref(),
        Some("example.com/lib.Response")
    );
    assert_eq!(returns.args[0].nullable, Some(true));
}
