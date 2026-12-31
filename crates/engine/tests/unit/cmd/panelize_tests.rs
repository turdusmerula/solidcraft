use serde_json::Value;
use solidcraft_derive::json;

use crate::Session;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn panelize(s: &mut Session, extra: Value) -> Result<Value, crate::EngineError> {
    let mut p = json!({"body": "Block", "thickness": 10, "name": "Panels"});
    for (k, v) in extra.as_object().cloned().unwrap_or_default() {
        p[k] = v;
    }
    s.execute("carpentry.panelize", &p)
}

fn block() -> Session {
    let mut s = crate::session();
    run(&mut s, "solid.box", json!({"length": 100, "width": 60, "height": 45, "body_name": "Block"}));
    s
}

fn panel_thicknesses(s: &Session) -> Vec<f64> {
    let st = s.model.state();
    let mut out: Vec<f64> = st
        .bodies
        .iter()
        .map(|b| {
            let bounds = b.body.exact_bounds().unwrap();
            (bounds.max.z - bounds.min.z) as f64
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

#[test]
fn panelize_cuts_boards_of_a_configured_size() {
    let mut s = block();
    panelize(&mut s, json!({"thickness": 10, "width": 30, "length": 50})).unwrap();
    let st = s.model.state();
    assert_eq!(st.bodies.len(), 40, "5 slabs x 4 columns x 2 rows");
    for b in &st.bodies {
        let bounds = b.body.exact_bounds().unwrap();
        let (dz, dx, dy) = (bounds.max.z - bounds.min.z, bounds.max.x - bounds.min.x, bounds.max.y - bounds.min.y);
        assert!(dz <= 10.0 + 1e-6 && dx <= 30.0 + 1e-6 && dy <= 50.0 + 1e-6, "{}: {dx} x {dy} x {dz}", b.name);
    }
    let full = st.bodies.iter().filter(|b| {
        let bounds = b.body.exact_bounds().unwrap();
        let (dz, dx, dy) = ((bounds.max.z - bounds.min.z) as f64, (bounds.max.x - bounds.min.x) as f64, (bounds.max.y - bounds.min.y) as f64);
        (dz - 10.0).abs() < 1e-6 && (dx - 30.0).abs() < 1e-6 && (dy - 50.0).abs() < 1e-6
    });
    assert_eq!(full.count(), 12, "twelve full 10 x 30 x 50 boards");
}

#[test]
fn panelize_board_size_follows_parameters() {
    let mut s = block();
    run(&mut s, "parameters.add", json!({"name": "board", "expression": "30 mm"}));
    panelize(&mut s, json!({"thickness": 10, "width": "board"})).unwrap();
    assert_eq!(s.model.state().bodies.len(), 5 * 4, "width 30: 4 columns");
    run(&mut s, "parameters.change", json!({"name": "board", "expression": "20 mm"}));
    assert_eq!(s.model.state().bodies.len(), 5 * 5, "width 20: 5 columns");
}

#[test]
fn panelize_cuts_a_body_into_stacked_panels() {
    let mut s = block();
    let reply = panelize(&mut s, json!({})).unwrap();
    assert_eq!(reply["name"], "Panels", "{reply}");
    let st = s.model.state();
    assert_eq!(st.bodies.len(), 5, "{:?}", st.bodies.iter().map(|b| &b.name).collect::<Vec<_>>());
    assert_eq!(st.bodies[0].name, "Block", "the lowest panel keeps the name");
    assert!(st.bodies.iter().any(|b| b.name == "Block (4)"), "the pieces are numbered");
    assert_eq!(panel_thicknesses(&s), [5.0, 10.0, 10.0, 10.0, 10.0], "four full panels and the 5 mm offcut");
    let total: f64 = st.bodies.iter().map(|b| solidcraft_kernel::measure(&b.body).unwrap().volume).sum();
    assert!((total - 100.0 * 60.0 * 45.0).abs() < 1.0, "no material is lost: {total}");
}

#[test]
fn panelize_spreads_panels_by_the_gap() {
    let mut s = block();
    panelize(&mut s, json!({"arrangement": "spread", "gap": 5})).unwrap();
    let st = s.model.state();
    assert_eq!(st.bodies.len(), 5);
    let mut ranges: Vec<[f64; 2]> = st
        .bodies
        .iter()
        .map(|b| {
            let bounds = b.body.exact_bounds().unwrap();
            [bounds.min.z as f64, bounds.max.z as f64]
        })
        .collect();
    ranges.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for w in ranges.windows(2) {
        let space = w[1][0] - w[0][1];
        assert!((space - 5.0).abs() < 1e-6, "a 5 mm space between neighbours: {:?}", w);
    }
    assert!((ranges[4][1] - (45.0 + 4.0 * 5.0)).abs() < 1e-6, "the stack is 20 mm taller: {:?}", ranges[4]);
}

#[test]
fn panelize_overlaps_panels_with_a_negative_gap() {
    let mut s = block();
    panelize(&mut s, json!({"arrangement": "spread", "gap": -5})).unwrap();
    let st = s.model.state();
    assert_eq!(st.bodies.len(), 5);
    let top = st
        .bodies
        .iter()
        .map(|b| b.body.exact_bounds().unwrap().max.z as f64)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!((top - (45.0 - 4.0 * 5.0)).abs() < 1e-6, "the stack compresses by 20 mm: {top}");
}

#[test]
fn panelize_refuses_what_cannot_be_cut() {
    let mut s = block();
    for (extra, words) in [
        (json!({"body": "Nope"}), "no body"),
        (json!({"thickness": 0}), "more than 0"),
        (json!({"thickness": 100}), "nothing is left"),
        (json!({"arrangement": "around"}), "in_place or spread"),
        (json!({"axis": "q"}), "x, y or z"),
    ] {
        let e = panelize(&mut s, extra.clone()).expect_err(&extra.to_string()).to_string();
        assert!(e.contains(words), "{extra}: {e}");
    }
}

#[test]
fn panelize_follows_its_parameters() {
    let mut s = block();
    run(&mut s, "parameters.add", json!({"name": "thick", "expression": "15 mm"}));
    panelize(&mut s, json!({"thickness": "thick"})).unwrap();
    assert_eq!(s.model.state().bodies.len(), 3);
    run(&mut s, "parameters.change", json!({"name": "thick", "expression": "9 mm"}));
    assert_eq!(s.model.state().bodies.len(), 5, "the timeline feature is re-evaluated");
}

#[test]
fn panelize_cuts_along_x_and_y() {
    for (axis, extent) in [("x", 100.0_f64), ("y", 60.0)] {
        let mut s = block();
        panelize(&mut s, json!({"axis": axis, "thickness": 25})).unwrap();
        let cuts = ((extent - 1e-6) / 25.0).floor() as usize;
        assert_eq!(s.model.state().bodies.len(), cuts + 1, "{axis}: {} pieces", cuts + 1);
    }
}
