//! Panelize (`carpentry.panelize`): cut a solid body into panels stacked along an axis.
//! One field per row; the command checks the values.
use crate::dialogs::tool_body::{ToolBody, render};
use crate::{
    SolveApp,
    dialogs::Kind,
    selection::{BODIES, SelInput, SelectionExt as _},
    tool_form::{Content, Field, Report},
};
use serde_json::{Map, Value, json};
use solidcraft_engine::doc::FeatureKind;

const CMD: &str = "carpentry.panelize";
const ARRANGEMENTS: [&str; 2] = ["in_place", "spread"];
const AXES: [&str; 3] = ["x", "y", "z"];

#[derive(Clone, Debug)]
pub struct Panelize {
    pub thickness: String,
    pub width: String,
    pub length: String,
    /// An index into [`ARRANGEMENTS`].
    pub arrangement: usize,
    pub gap: String,
    /// An index into [`AXES`].
    pub axis: usize,
}

impl Default for Panelize {
    fn default() -> Self {
        Self { thickness: "18 mm".into(), width: String::new(), length: String::new(), arrangement: 0, gap: "0 mm".into(), axis: 2 }
    }
}

fn new_panelize(doc: &solidcraft_engine::doc::Document) -> Panelize {
    Panelize { thickness: crate::length_input::shown(doc, 18.0), ..Panelize::default() }
}

pub fn start(app: &SolveApp, id: &str) -> Option<(Kind, Vec<SelInput>)> {
    (id == CMD).then(|| (Kind::Panelize(new_panelize(&app.session.doc)), vec![SelInput::new("ui.panelize.body", BODIES, false)]))
}

pub fn rows(app: &SolveApp, host: &mut impl ToolBody, h: &mut Panelize, _inputs: &mut [SelInput]) -> bool {
    render(
        host,
        [
            Field::expr("panelize_thickness", "ui.panelize.thickness", &mut h.thickness, ""),
            Field::expr("panelize_width", "ui.panelize.width", &mut h.width, "").with_help(tr!(app, "ui.panelize.width_tip")),
            Field::expr("panelize_length", "ui.panelize.length", &mut h.length, "").with_help(tr!(app, "ui.panelize.length_tip")),
        ],
    );
    render(
        host,
        [Field::choice(
            "panelize_arrangement",
            "ui.panelize.arrangement",
            &mut h.arrangement,
            &["ui.panelize.in_place", "ui.panelize.spread"],
        )],
    );
    if h.arrangement == 1 {
        render(host, [Field::expr("panelize_gap", "ui.panelize.gap", &mut h.gap, "").with_help(tr!(app, "ui.panelize.gap_tip"))]);
    }
    let mut enter = render(host, [Field::choice("panelize_axis", "ui.panelize.axis", &mut h.axis, &["ui.panelize.axis_x", "ui.panelize.axis_y", "ui.panelize.axis_z"])]);
    if let Some(reply) = &app.preview.report {
        enter |= report(host, reply);
    }
    enter
}

/// The preview's line under the fields: how many boards the current sizes cut. The 3D preview of
/// the boards themselves is the dialog host's, from the same reply's created bodies.
fn report(host: &mut impl ToolBody, reply: &Value) -> bool {
    let Some(boards) = reply.get("created_bodies").and_then(Value::as_array).map(|a| a.len()).filter(|n| *n > 0) else { return false };
    let key = "ui.panelize.report_boards";
    let count = boards.to_string();
    let line = solidcraft_ui_text::locale().format(key, &[("boards", count.as_str())]);
    render(host, [Field::content("panelize_summary", Content::Report(&[Report::line(key, line)]))]);
    false
}

pub fn commands(_app: &SolveApp, h: &Panelize, inputs: &[SelInput], extra: &Map<String, Value>) -> Result<Vec<(String, Value)>, String> {
    let bodies = crate::selection::items(inputs, 0).body_names();
    let Some(body) = bodies.first() else { return Err(tr!(_app, "ui.panelize.body_missing").into()) };
    let mut args = json!({
        "body": body,
        "thickness": h.thickness,
        "arrangement": ARRANGEMENTS.get(h.arrangement).copied().unwrap_or("in_place"),
        "axis": AXES.get(h.axis).copied().unwrap_or("z"),
    });
    if !h.width.trim().is_empty() {
        args["width"] = json!(h.width);
    }
    if !h.length.trim().is_empty() {
        args["length"] = json!(h.length);
    }
    if h.arrangement == 1 {
        args["gap"] = json!(h.gap);
    }
    if let Value::Object(args) = &mut args {
        for (k, v) in extra {
            args.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    Ok(vec![(CMD.into(), args)])
}

pub fn for_feature(app: &SolveApp, kind: &FeatureKind) -> Option<(Kind, Vec<SelInput>, Map<String, Value>)> {
    let FeatureKind::Panelize { body, thickness, width, length, gap, arrangement, direction } = kind else { return None };
    let (_, mut inputs) = start(app, CMD)?;
    let h = Panelize {
        thickness: thickness.as_str().into(),
        width: width.as_deref().map_or_else(String::new, str::to_string),
        length: length.as_deref().map_or_else(String::new, str::to_string),
        arrangement: match arrangement {
            solidcraft_engine::doc::PanelArrangement::InPlace => 0,
            solidcraft_engine::doc::PanelArrangement::Spread => 1,
        },
        gap: gap.as_deref().map_or_else(|| "0 mm".into(), str::to_string),
        axis: match direction {
            solidcraft_engine::doc::PanelAxis::X => 0,
            solidcraft_engine::doc::PanelAxis::Y => 1,
            solidcraft_engine::doc::PanelAxis::Z => 2,
        },
    };
    if let Some(input) = inputs.get_mut(0) {
        input.items = vec![solidcraft_engine::Sel::Body { name: body.0.clone() }];
    }
    Some((Kind::Panelize(h), inputs, Map::new()))
}
