//! Contract of `carpentry.panelize` (`cmd/panelize.rs`): cut a solid body into panels stacked
//! along an axis. Replies with the plain feature reply, [`super::features::FeatureResult`].

use schemars::JsonSchema;
use serde::Deserialize;

use super::types::{FeatureCommon, LengthExpr};

/// How the panels lie after the cut.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArrangementParam {
    /// The panels stay where the cut leaves them, touching along the cut planes.
    InPlace,
    /// Every panel after the first moves along the axis by its index times `gap`:
    /// a positive `gap` opens a space between neighbours, a negative one overlaps them.
    Spread,
}

/// The axis the panels stack along.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AxisParam {
    X,
    Y,
    Z,
}

/// Cut a solid body into panels: parallel planes `thickness` apart cut the body along the chosen
/// axis; every piece becomes a body. The arrangement keeps the panels in place or spreads (or
/// overlaps) them along the axis by `gap`.
#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct PanelizeParams {
    /// The body to cut into panels, by name.
    pub body: String,
    /// A panel's thickness along the axis, more than 0.
    pub thickness: LengthExpr,
    /// A board's width along the second axis: the body is cut to boards this wide. Default: the
    /// body's whole width.
    #[serde(default)]
    pub width: Option<LengthExpr>,
    /// A board's length along the third axis. Default: the body's whole length.
    #[serde(default)]
    pub length: Option<LengthExpr>,
    /// With `arrangement` `spread`, the distance a panel moves for each panel before it
    /// (positive opens a space, negative overlaps the panels). Default: 0.
    #[serde(default)]
    pub gap: Option<LengthExpr>,
    /// How the panels lie after the cut. Default: in_place.
    #[serde(default)]
    pub arrangement: Option<ArrangementParam>,
    /// The axis the panels stack along. Default: z.
    #[serde(default)]
    pub axis: Option<AxisParam>,
    #[serde(flatten)]
    #[schemars(with = "FeatureCommon")]
    pub common: FeatureCommon,
}
