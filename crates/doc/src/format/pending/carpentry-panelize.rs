//! The Panelize feature of the Carpentry tab: `carpentry.panelize` saves a feature of the new
//! kind `panelize` (type name `PanelizeFeature`): the body to cut, the panel thickness, an
//! optional gap, the arrangement (`in_place` or `spread`) and the axis (`x`, `y` or `z`).
//! A design saved with it gets nothing without it: the panels are one body again. The last
//! release reads the design as a newer format file: it warns about the format number, opens
//! what it can read and keeps the rest, holding the feature's place on the timeline as an
//! unknown feature.
