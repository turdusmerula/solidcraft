//! A linear pattern (solid.pattern.linear) saves its direction 1 as a sketch-curve reference
//! (`dir1` `{"sketch": id, "curve": id}`, followed when the sketch changes) or a fixed
//! vector, one spacing both directions share (`spacing1`), its skipped instances (`skip`:
//! 1-based [i, j] pairs), an up-to-reference extent per direction — direction 1: a sketch
//! point (`to`: {"sketch": id, "point": id}), a body edge (`to_edge`: [x, y, z], a point on
//! it) or a body face (`to_face`: [x, y, z], a point on it), with `to_offset`; direction 2
//! (always the opposite way) the same (`to2`, `to_edge2`, `to_face2`, `to_offset2`) — and an
//! operation for body copies (`operation`: new, the default, or join|cut|intersect into the
//! source body). A direction saves its count (`count1`/`count2`) or an up-to reference, never
//! both; `symmetric2` marks direction 2 as mirroring direction 1 about the original
//! (`2 * count1 - 1` slots), with no `count2` or reference. A direction's up-to extent may
//! add instances past its reference with `to_extend`/`to_extend2` (unitless expressions,
//! default 0: the reference's count plus this many more). Older designs need no
//! transformation: nothing saves one yet.
