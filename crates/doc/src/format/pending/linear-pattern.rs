//! A linear pattern (solid.pattern.linear) saves its directions as sketch-curve references
//! (`dir1`/`dir2` each `{"sketch": id, "curve": id}`, followed when the sketch changes), its
//! skipped instances (`skip`: 1-based [i, j] pairs), an up-to-reference extent on direction 1
//! (`to`: {"sketch": id, "point": id}, `to_offset`) and an operation for body copies
//! (`operation`: new, the default, or join|cut|intersect into the source body). Older designs
//! need no transformation: nothing saves one yet.
