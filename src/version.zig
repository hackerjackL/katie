const std = @import("std");
pub const major = 0;
pub const minor = 3;
pub const patch = 0;
pub const number = std.fmt.comptimePrint("{d}.{d}.{d}", .{ major, minor, patch });
