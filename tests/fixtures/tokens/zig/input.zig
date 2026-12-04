// zork comment
const ZorkType = struct {
    zork_field: u32,
};

fn zorkFunc(zork_param: u32) []const u8 {
    const zork_local = "zork text";
    return zork_local[zork_param..];
}
