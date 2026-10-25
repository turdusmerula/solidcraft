//! A helix sweep's axis endpoints can be sketch points picked by reference (`start_ref` /
//! `end_ref`: each `{"sketch": id, "point": id}`): the sweep follows the points when the sketch
//! changes, as a hole at sketch points does. `start` and `end` keep the pick's coordinates (the
//! fallback for a vertex or expression pick, and where it was placed). Older designs need no
//! transformation: a helix sweep without the references keeps its axis as stored, as before.
