//! LightCraft-inspired darkroom design tokens (`Charcoal`, `Midnight`, `Silver`).

use egui::epaint::Shadow;
use egui::{Color32, Context, CornerRadius, Stroke, Visuals};
use serde::{Deserialize, Serialize};

/// Interface theme matching LightCraft's layered darkroom palettes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeKind {
    /// Default dark neutral charcoal chrome around a near-black canvas.
    #[default]
    Charcoal,
    /// Deep OLED near-black chrome.
    Midnight,
    /// Light neutral chrome keeping a dark canvas surround for accurate color judgment.
    Silver,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 3] = [ThemeKind::Charcoal, ThemeKind::Midnight, ThemeKind::Silver];

    pub fn next(self) -> Self {
        match self {
            ThemeKind::Charcoal => ThemeKind::Midnight,
            ThemeKind::Midnight => ThemeKind::Silver,
            ThemeKind::Silver => ThemeKind::Charcoal,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Charcoal => "Charcoal",
            ThemeKind::Midnight => "Midnight",
            ThemeKind::Silver => "Silver",
        }
    }

    pub fn is_dark(self) -> bool {
        !matches!(self, ThemeKind::Silver)
    }
}

/// Complete layered color & metric token set modeled after LightCraft (`crates/ui-egui/src/theme.rs`).
#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    pub chrome: Color32,
    pub canvas: Color32,
    pub grid_bg: Color32,
    pub cell: Color32,
    pub cell_selected: Color32,
    pub ring_active: Color32,
    pub ring_inner: Color32,
    pub divider: Color32,
    pub inset: Color32,
    pub scope_plot: Color32,
    pub scope_grid: Color32,
    pub scope_red: Color32,
    pub scope_green: Color32,
    pub scope_blue: Color32,
    pub field: Color32,
    pub field_border: Color32,
    pub button: Color32,
    pub button_border: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub tool_active: Color32,
    pub text: Color32,
    pub text_label: Color32,
    pub text_dim: Color32,
    pub text_disabled: Color32,
    pub track: Color32,
    pub thumb: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub focus: Color32,
    pub ok: Color32,
    pub caution: Color32,
    pub error: Color32,
    pub photo_plate: Color32,
    pub photo_text: Color32,
    // Layout metrics (points)
    pub top_bar_h: f32,
    pub bottom_bar_h: f32,
    pub filmstrip_h: f32,
    pub left_w: f32,
    pub right_w: f32,
    pub strip_w: f32,
}

impl Tokens {
    pub fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Charcoal => Self {
                chrome: Color32::from_rgb(0x1D, 0x1D, 0x1D),
                canvas: Color32::from_rgb(0x12, 0x12, 0x12),
                grid_bg: Color32::from_rgb(0x0F, 0x0F, 0x0F),
                cell: Color32::from_rgb(0x1C, 0x1C, 0x1C),
                cell_selected: Color32::from_rgb(0x2D, 0x2D, 0x2D),
                ring_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                ring_inner: Color32::from_rgb(0x00, 0x00, 0x00),
                divider: Color32::from_rgb(0x2C, 0x2C, 0x2C),
                inset: Color32::from_rgb(0x26, 0x26, 0x26),
                scope_plot: Color32::from_rgb(0x10, 0x12, 0x17),
                scope_grid: Color32::from_rgb(0x7A, 0x7E, 0x88),
                scope_red: Color32::from_rgb(255, 70, 56),
                scope_green: Color32::from_rgb(52, 224, 84),
                scope_blue: Color32::from_rgb(60, 96, 255),
                field: Color32::from_rgb(0x16, 0x16, 0x16),
                field_border: Color32::from_rgb(0x3C, 0x3C, 0x3C),
                button: Color32::from_rgb(0x2F, 0x2F, 0x2F),
                button_border: Color32::from_rgb(0x4C, 0x4C, 0x4C),
                hover: Color32::from_rgb(0x3A, 0x3A, 0x3A),
                pressed: Color32::from_rgb(0x48, 0x48, 0x48),
                tool_active: Color32::from_rgb(0x13, 0x36, 0x60),
                text: Color32::from_rgb(0xE2, 0xE2, 0xE2),
                text_label: Color32::from_rgb(0xBC, 0xBC, 0xBC),
                text_dim: Color32::from_rgb(0xA6, 0xA6, 0xA6),
                text_disabled: Color32::from_rgb(0x5C, 0x5C, 0x5C),
                track: Color32::from_rgb(0x5A, 0x5A, 0x5A),
                thumb: Color32::from_rgb(0xD8, 0xD8, 0xD8),
                accent: Color32::from_rgb(0x01, 0x65, 0xDD),
                on_accent: Color32::WHITE,
                focus: Color32::from_rgb(0x5A, 0x9B, 0xFF),
                ok: Color32::from_rgb(0x49, 0xB8, 0x6A),
                caution: Color32::from_rgb(0xE3, 0xA8, 0x3C),
                error: Color32::from_rgb(0xE8, 0x65, 0x5A),
                photo_plate: Color32::from_rgba_unmultiplied(0x24, 0x24, 0x26, 224),
                photo_text: Color32::from_rgb(0xE8, 0xE8, 0xE8),
                top_bar_h: 42.0,
                bottom_bar_h: 42.0,
                filmstrip_h: 92.0,
                left_w: 224.0,
                right_w: 300.0,
                strip_w: 44.0,
            },
            ThemeKind::Midnight => Self {
                chrome: Color32::from_rgb(0x12, 0x12, 0x14),
                canvas: Color32::from_rgb(0x09, 0x09, 0x0B),
                grid_bg: Color32::from_rgb(0x06, 0x06, 0x08),
                cell: Color32::from_rgb(0x15, 0x15, 0x18),
                cell_selected: Color32::from_rgb(0x24, 0x24, 0x2A),
                ring_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                ring_inner: Color32::from_rgb(0x00, 0x00, 0x00),
                divider: Color32::from_rgb(0x22, 0x22, 0x26),
                inset: Color32::from_rgb(0x1A, 0x1A, 0x1E),
                scope_plot: Color32::from_rgb(0x0B, 0x0D, 0x11),
                scope_grid: Color32::from_rgb(0x6D, 0x72, 0x7D),
                scope_red: Color32::from_rgb(255, 70, 56),
                scope_green: Color32::from_rgb(52, 224, 84),
                scope_blue: Color32::from_rgb(60, 96, 255),
                field: Color32::from_rgb(0x0E, 0x0E, 0x11),
                field_border: Color32::from_rgb(0x30, 0x30, 0x36),
                button: Color32::from_rgb(0x22, 0x22, 0x28),
                button_border: Color32::from_rgb(0x3A, 0x3A, 0x42),
                hover: Color32::from_rgb(0x2D, 0x2D, 0x34),
                pressed: Color32::from_rgb(0x3A, 0x3A, 0x44),
                tool_active: Color32::from_rgb(0x10, 0x30, 0x58),
                text: Color32::from_rgb(0xE8, 0xE8, 0xEC),
                text_label: Color32::from_rgb(0xBE, 0xBE, 0xC6),
                text_dim: Color32::from_rgb(0x98, 0x98, 0xA2),
                text_disabled: Color32::from_rgb(0x52, 0x52, 0x5A),
                track: Color32::from_rgb(0x4E, 0x4E, 0x58),
                thumb: Color32::from_rgb(0xDF, 0xDF, 0xE4),
                accent: Color32::from_rgb(0x0A, 0x74, 0xEE),
                on_accent: Color32::WHITE,
                focus: Color32::from_rgb(0x66, 0xA6, 0xFF),
                ok: Color32::from_rgb(0x4D, 0xC4, 0x70),
                caution: Color32::from_rgb(0xE8, 0xB0, 0x42),
                error: Color32::from_rgb(0xEE, 0x6B, 0x60),
                photo_plate: Color32::from_rgba_unmultiplied(0x18, 0x18, 0x1C, 228),
                photo_text: Color32::from_rgb(0xEC, 0xEC, 0xEE),
                top_bar_h: 42.0,
                bottom_bar_h: 42.0,
                filmstrip_h: 92.0,
                left_w: 224.0,
                right_w: 300.0,
                strip_w: 44.0,
            },
            ThemeKind::Silver => Self {
                chrome: Color32::from_rgb(0xE6, 0xE6, 0xE8),
                // Keep photo surround dark for accurate color & contrast judgment, matching LightCraft.
                canvas: Color32::from_rgb(0x1E, 0x1E, 0x20),
                grid_bg: Color32::from_rgb(0x28, 0x28, 0x2B),
                cell: Color32::from_rgb(0x32, 0x32, 0x36),
                cell_selected: Color32::from_rgb(0x45, 0x45, 0x4B),
                ring_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                ring_inner: Color32::from_rgb(0x12, 0x12, 0x14),
                divider: Color32::from_rgb(0xC8, 0xC8, 0xCE),
                inset: Color32::from_rgb(0xDB, 0xDB, 0xDF),
                scope_plot: Color32::from_rgb(0x10, 0x12, 0x17),
                scope_grid: Color32::from_rgb(0x7A, 0x7E, 0x88),
                scope_red: Color32::from_rgb(255, 70, 56),
                scope_green: Color32::from_rgb(52, 224, 84),
                scope_blue: Color32::from_rgb(60, 96, 255),
                field: Color32::from_rgb(0xF6, 0xF6, 0xF8),
                field_border: Color32::from_rgb(0xB8, 0xB8, 0xC0),
                button: Color32::from_rgb(0xD8, 0xD8, 0xDE),
                button_border: Color32::from_rgb(0xB0, 0xB0, 0xB8),
                hover: Color32::from_rgb(0xCC, 0xCC, 0xD4),
                pressed: Color32::from_rgb(0xBE, 0xBE, 0xC6),
                tool_active: Color32::from_rgb(0xC8, 0xDD, 0xFA),
                text: Color32::from_rgb(0x1E, 0x1E, 0x22),
                text_label: Color32::from_rgb(0x36, 0x36, 0x3C),
                text_dim: Color32::from_rgb(0x5E, 0x5E, 0x66),
                text_disabled: Color32::from_rgb(0x98, 0x98, 0xA0),
                track: Color32::from_rgb(0xAE, 0xAE, 0xB6),
                thumb: Color32::from_rgb(0x2E, 0x2E, 0x34),
                accent: Color32::from_rgb(0x01, 0x65, 0xDD),
                on_accent: Color32::WHITE,
                focus: Color32::from_rgb(0x01, 0x65, 0xDD),
                ok: Color32::from_rgb(0x20, 0x8A, 0x42),
                caution: Color32::from_rgb(0xB8, 0x74, 0x0C),
                error: Color32::from_rgb(0xC8, 0x3A, 0x30),
                photo_plate: Color32::from_rgba_unmultiplied(0x24, 0x24, 0x26, 224),
                photo_text: Color32::from_rgb(0xEC, 0xEC, 0xEE),
                top_bar_h: 42.0,
                bottom_bar_h: 42.0,
                filmstrip_h: 92.0,
                left_w: 224.0,
                right_w: 300.0,
                strip_w: 44.0,
            },
        }
    }
}

/// Applies LightCraft-inspired visuals and spacing tokens to the given [`egui::Context`].
pub fn apply_theme(ctx: &Context, kind: ThemeKind) {
    let t = Tokens::for_kind(kind);
    let mut visuals = if kind.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = t.chrome;
    visuals.window_fill = t.chrome;
    visuals.faint_bg_color = t.inset;
    visuals.extreme_bg_color = t.field;
    visuals.window_stroke = Stroke::new(1.0, t.divider);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    visuals.selection.bg_fill = t.accent;
    visuals.selection.stroke = Stroke::new(1.0, t.focus);
    visuals.override_text_color = Some(t.text);

    visuals.widgets.noninteractive.bg_fill = t.chrome;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.divider);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text_label);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(5);

    visuals.widgets.inactive.bg_fill = t.button;
    visuals.widgets.inactive.weak_bg_fill = t.button;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, t.button_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(5);

    visuals.widgets.hovered.bg_fill = t.hover;
    visuals.widgets.hovered.weak_bg_fill = t.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, t.focus);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, t.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(5);

    visuals.widgets.active.bg_fill = t.pressed;
    visuals.widgets.active.weak_bg_fill = t.pressed;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, t.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, t.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(5);

    visuals.widgets.open.bg_fill = t.hover;
    visuals.widgets.open.weak_bg_fill = t.hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, t.button_border);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, t.text);
    visuals.widgets.open.corner_radius = CornerRadius::same(5);

    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style.spacing.indent = 12.0;
        style.spacing.slider_width = 140.0;
        style.interaction.selectable_labels = false;
    });
}
