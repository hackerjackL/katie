const draw = @import("../graphics/draw.zig");
const Rect = @import("../platform/platform.zig").Rect;

// Shared background and outer edge for toolbar surfaces.
pub fn surface(pixels: []u32, r: Rect, pal: *const UiPalette) draw.Surface {
    const surf = draw.Surface{ .pixels = pixels.ptr, .stride = r.width(), .origin_x = r.left, .origin_y = r.top, .clip = r };
    draw.fill_vertical_gradient(&surf, r, pal.bg_top, pal.bg_bottom);
    draw.draw_frame(&surf, r, 1, pal.edge, 255);
    return surf;
}

// Preferences use truncating RGB interpolation, also for antialiased marks.
pub fn tone_rgb(a: u32, b: u32, alpha: u32) u32 {
    const inv = 255 - alpha;
    const ar = (a >> 16) & 0xFF;
    const ag = (a >> 8) & 0xFF;
    const ab = a & 0xFF;
    const br = (b >> 16) & 0xFF;
    const bg = (b >> 8) & 0xFF;
    const bb = b & 0xFF;
    const r = (ar * inv + br * alpha) / 255;
    const g = (ag * inv + bg * alpha) / 255;
    const bl = (ab * inv + bb * alpha) / 255;
    return (r << 16) | (g << 8) | bl;
}

pub const PrefPalette = struct {
    paper: u32,
    paper_top: u32,
    paper_bottom: u32,
    rail: u32,
    rail_top: u32,
    rail_bottom: u32,
    ink: u32,
    muted: u32,
    disabled_ink: u32,
    selected: u32,
    field: u32,
    field_hover: u32,
    rail_hover: u32,
    paper_hover: u32,
    thumb: u32,
    thumb_drag: u32,
    popup_edge: u32,
    tip_bg: u32,
    accent: u32,
    nav_selected: u32,
    nav_selected_ink: u32,
    nav_top: u32,
    nav_bottom: u32,
    ramp: [3]u32,

    const light = init(.{
        .paper = 0xFFFFFF,
        .paper_top = 0xFFFFFF,
        .paper_bottom = 0xF7FAFF,
        .rail = 0xF4F5F4,
        .rail_top = 0xF9FBFE,
        .rail_bottom = 0xECF2FB,
        .ink = 0x202221,
        .tip_bg = 0x242625,
        .accent = 0x2563EB,
        .nav_ink = 0x1D4ED8,
        .nav_top = 0xD8E6FD,
        .nav_bottom = 0xEAF2FE,
        .ramp = .{ 0x2563EB, 0x06B6D4, 0x7C3AED },
    });
    const dark = init(.{
        .paper = 0x222323,
        .paper_top = 0x252626,
        .paper_bottom = 0x1E1F1F,
        .rail = 0x1B1C1C,
        .rail_top = 0x1E1F1F,
        .rail_bottom = 0x161717,
        .ink = 0xEEEFEE,
        .tip_bg = 0x343535,
        .accent = 0x60A5FA,
        .nav_ink = 0x93C5FD,
        .nav_top = 0x1E3A5F,
        .nav_bottom = 0x19304F,
        .ramp = .{ 0x60A5FA, 0x22D3EE, 0xA78BFA },
    });

    fn init(c: anytype) PrefPalette {
        const field = tone_rgb(c.paper, c.ink, 16);
        const hover = 14;
        return .{
            .paper = c.paper,
            .paper_top = c.paper_top,
            .paper_bottom = c.paper_bottom,
            .rail = c.rail,
            .rail_top = c.rail_top,
            .rail_bottom = c.rail_bottom,
            .ink = c.ink,
            .muted = tone_rgb(c.paper, c.ink, 171),
            .disabled_ink = tone_rgb(c.paper, c.ink, 92),
            .selected = tone_rgb(c.rail, c.ink, 25),
            .field = field,
            .field_hover = tone_rgb(field, c.ink, hover),
            .rail_hover = tone_rgb(c.rail, c.ink, hover),
            .paper_hover = tone_rgb(c.paper, c.ink, hover),
            .thumb = tone_rgb(c.paper, c.ink, 75),
            .thumb_drag = tone_rgb(c.paper, c.ink, 130),
            .popup_edge = tone_rgb(c.paper, c.ink, 45),
            .tip_bg = c.tip_bg,
            .accent = c.accent,
            .nav_selected = tone_rgb(c.rail, c.accent, 30),
            .nav_selected_ink = c.nav_ink,
            .nav_top = c.nav_top,
            .nav_bottom = c.nav_bottom,
            .ramp = c.ramp,
        };
    }

    pub fn from_theme(is_dark: bool) *const PrefPalette {
        return if (is_dark) &dark else &light;
    }

    pub fn field_bg(self: *const PrefPalette, hovered: bool) u32 {
        return if (hovered) self.field_hover else self.field;
    }
};

// The magnifier and text selection keep the same blue in both themes.
pub const selection_rgb: u32 = 0x1A8CFF;

pub const UiPalette = struct {
    bg: u32,
    bg_top: u32,
    bg_bottom: u32,
    edge: u32,
    sep: u32,
    sel_bg: u32,
    sel_top: u32,
    sel_bottom: u32,
    hover_bg: u32,
    down_bg: u32,
    ink: u32,
    accent_ink: u32,
    disabled_ink: u32,
    ok_green: u32,
    swatch_edge: u32,
    tip_bg: u32,
    tip_edge: u32,
    tip_ink: u32,
    frame_blue: u32,
    preview_fallback_rgb: u32,
    record_note: u32,
    record_warning: u32,
    record_stop: u32,

    const light = UiPalette{
        .bg = 0xFFFFFF,
        .bg_top = 0xFFFFFF,
        .bg_bottom = 0xF0F5FD,
        .edge = 0xC5D3E8,
        .sep = 0xDCE5F2,
        .sel_bg = 0xD7E7FF,
        .sel_top = 0xDDEAFF,
        .sel_bottom = 0xC8DEFF,
        .hover_bg = 0xEAF2FD,
        .down_bg = 0xDBE7FA,
        .ink = 0x1F2937,
        .accent_ink = 0x1D4ED8,
        .disabled_ink = 0xB4C0D0,
        .ok_green = 0x0F9D58,
        .swatch_edge = 0xA3B0C2,
        .tip_bg = 0xFFFFFF,
        .tip_edge = 0x8C9BB0,
        .tip_ink = 0x111827,
        .frame_blue = 0x2563EB,
        .preview_fallback_rgb = 0xFFFFFF,
        .record_note = 0x64748B,
        .record_warning = 0x9D5400,
        .record_stop = 0xD93025,
    };

    const dark = UiPalette{
        .bg = 0x2B2B2B,
        .bg_top = 0x2E2F2F,
        .bg_bottom = 0x262727,
        .edge = 0x4F4F4F,
        .sep = 0x4A4A4A,
        .sel_bg = 0x1F4E79,
        .sel_top = 0x235A8C,
        .sel_bottom = 0x1A446B,
        .hover_bg = 0x3D3D3D,
        .down_bg = 0x4A4A4A,
        .ink = 0xE4E4E4,
        .accent_ink = 0x8CC8FF,
        .disabled_ink = 0x6A6A6A,
        .ok_green = 0x6CCB5F,
        .swatch_edge = 0x7A7A7A,
        .tip_bg = 0x2B2B2B,
        .tip_edge = 0x5A5A5A,
        .tip_ink = 0xF0F0F0,
        .frame_blue = 0x60B0FF,
        .preview_fallback_rgb = 0,
        .record_note = 0xB0B0B0,
        .record_warning = 0xFFBB55,
        .record_stop = 0xFF6065,
    };

    pub fn from_theme(is_dark: bool) *const UiPalette {
        return if (is_dark) &dark else &light;
    }

    pub inline fn button_bg(self: *const UiPalette, state: struct {
        hovered: bool,
        selected: bool = false,
        pressed: bool = false,
    }) ?u32 {
        if (state.hovered and state.pressed) return self.down_bg;
        if (state.selected) return self.sel_bg;
        return if (state.hovered) self.hover_bg else null;
    }

    pub inline fn button_ink(self: *const UiPalette, disabled: bool, selected: bool) u32 {
        return if (disabled) self.disabled_ink else if (selected) self.accent_ink else self.ink;
    }
};
