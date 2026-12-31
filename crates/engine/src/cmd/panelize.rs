//! `carpentry.panelize`: cut a solid body into panels stacked along an axis (carpentry). The
//! body is cut by parallel planes `thickness` apart; every piece becomes a body. The feature is
//! `FeatureKind::Panelize`, evaluated in `eval.rs` beside Split Body.

use serde_json::Value;
use solidcraft_doc::expr::Kind;
use solidcraft_doc::{BodyName, Expr, FeatureKind, PanelArrangement, PanelAxis};

use super::CommandSpec;
use super::features::{add_feature, built_length, check_expr};
use crate::params::{bad, expr, req_expr, str_};
use crate::schema::features::FeatureResult;
use crate::schema::panelize::PanelizeParams;
use crate::schema::{TypedContract, output_schema_for};
use crate::{Result, Session};

const PANELIZE_CONTRACT: TypedContract<PanelizeParams> = TypedContract::new();

const HELP: &str = concat!(
    "body: name (the solid to cut into boards); thickness: expr (a board's thickness along the axis, more than 0); ",
    "width?: expr (a board's width along the second axis; the body is cut to boards this wide; default: the whole width); ",
    "length?: expr (a board's length along the third axis; default: the whole length); ",
    "gap?: expr (with arrangement spread, the distance a board moves for each board before it: positive opens a space between neighbours, negative overlaps them; default 0); ",
    "arrangement?: in_place|spread (in_place keeps the boards where the cut leaves them, touching along the cut planes; spread moves every board after the first along the axis by its index times gap; default in_place); ",
    "axis?: x|y|z (the axis the boards stack along; default z)",
    feature_common_doc!()
);

pub static COMMANDS: &[CommandSpec] = &[CommandSpec::new("carpentry.panelize", "Panelize", crate::checked!("carpentry.panelize", panelize))
    .begins_edit()
    .icon("split_body")
    .contract(&PANELIZE_CONTRACT)
    .output(output_schema_for::<FeatureResult>)
    .params(HELP)];

fn panelize(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "carpentry.panelize";
    let body = str_(p, "body").ok_or_else(|| bad(cmd, "`body` must be the name of the solid to cut"))?;
    if s.model.state().bodies.iter().all(|b| b.name != body) {
        return Err(bad(cmd, format!("no body `{body}`")));
    }
    let thickness = req_expr(cmd, p, "thickness")?;
    check_expr(s, &thickness, Kind::Length, cmd, "thickness")?;
    let typed: Expr = s.doc.with_design_unit(&thickness, Kind::Length).into();
    let t = built_length(s, &typed).map_err(|err| bad(cmd, format!("thickness: {err}")))?;
    if !t.is_finite() || t <= 0.0 {
        return Err(bad(cmd, format!("`thickness` must be more than 0 mm, not {t} mm")));
    }
    let gap = match expr(p, "gap") {
        Some(e) => {
            check_expr(s, &e, Kind::Length, cmd, "gap")?;
            Some(e)
        }
        None if p.get("gap").is_some_and(|v| !v.is_null()) => return Err(bad(cmd, "`gap` must be a number or an expression")),
        None => None,
    };
    let width = match expr(p, "width") {
        Some(e) => {
            check_expr(s, &e, Kind::Length, cmd, "width")?;
            Some(e)
        }
        None if p.get("width").is_some_and(|v| !v.is_null()) => return Err(bad(cmd, "`width` must be a number or an expression")),
        None => None,
    };
    let length = match expr(p, "length") {
        Some(e) => {
            check_expr(s, &e, Kind::Length, cmd, "length")?;
            Some(e)
        }
        None if p.get("length").is_some_and(|v| !v.is_null()) => return Err(bad(cmd, "`length` must be a number or an expression")),
        None => None,
    };
    let arrangement = match str_(p, "arrangement") {
        None | Some("in_place") => PanelArrangement::InPlace,
        Some("spread") => PanelArrangement::Spread,
        Some(_) => return Err(bad(cmd, "`arrangement` must be in_place or spread")),
    };
    let direction = match str_(p, "axis") {
        None | Some("z") => PanelAxis::Z,
        Some("x") => PanelAxis::X,
        Some("y") => PanelAxis::Y,
        Some(_) => return Err(bad(cmd, "`axis` must be x, y or z")),
    };
    add_feature(s, p, FeatureKind::Panelize { body: BodyName(body.into()), thickness, width, length, gap, arrangement, direction })
}
