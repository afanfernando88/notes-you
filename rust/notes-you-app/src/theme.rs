use egui::{Color32, CornerRadius, Margin, Stroke, Style, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

/// Brand palette anchored on Sage/Teal `#1D6A5B`.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub primary: Color32,
    pub primary_container: Color32,
    pub on_primary: Color32,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_high: Color32,
    pub outline: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub success: Color32,
}

impl Palette {
    pub fn resolve(mode: ThemeMode, amoled: bool, system_dark: bool) -> Self {
        let dark = match mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => system_dark,
        };

        if dark && amoled {
            Self {
                is_dark: true,
                primary: Color32::from_rgb(0x63, 0xDB, 0xBE),
                primary_container: Color32::from_rgb(0x10, 0x45, 0x3A),
                on_primary: Color32::from_rgb(0x00, 0x38, 0x2D),
                bg: Color32::BLACK,
                surface: Color32::from_rgb(0x0E, 0x0E, 0x10),
                surface_high: Color32::from_rgb(0x19, 0x1B, 0x1D),
                outline: Color32::from_rgb(0x2D, 0x31, 0x34),
                text: Color32::from_rgb(0xEE, 0xF2, 0xF0),
                text_muted: Color32::from_rgb(0x98, 0xA6, 0xA1),
                danger: Color32::from_rgb(0xFF, 0x7A, 0x7A),
                warning: Color32::from_rgb(0xFF, 0xC1, 0x5E),
                success: Color32::from_rgb(0x63, 0xDB, 0xBE),
            }
        } else if dark {
            Self {
                is_dark: true,
                primary: Color32::from_rgb(0x63, 0xDB, 0xBE),
                primary_container: Color32::from_rgb(0x18, 0x4E, 0x42),
                on_primary: Color32::from_rgb(0x00, 0x38, 0x2D),
                bg: Color32::from_rgb(0x10, 0x14, 0x13),
                surface: Color32::from_rgb(0x17, 0x1C, 0x1A),
                surface_high: Color32::from_rgb(0x21, 0x28, 0x25),
                outline: Color32::from_rgb(0x36, 0x41, 0x3D),
                text: Color32::from_rgb(0xE6, 0xED, 0xEA),
                text_muted: Color32::from_rgb(0x94, 0xA3, 0x9D),
                danger: Color32::from_rgb(0xFF, 0x7A, 0x7A),
                warning: Color32::from_rgb(0xFF, 0xC1, 0x5E),
                success: Color32::from_rgb(0x63, 0xDB, 0xBE),
            }
        } else {
            Self {
                is_dark: false,
                primary: Color32::from_rgb(0x1D, 0x6A, 0x5B),
                primary_container: Color32::from_rgb(0xD6, 0xEE, 0xE6),
                on_primary: Color32::WHITE,
                bg: Color32::from_rgb(0xF5, 0xF8, 0xF6),
                surface: Color32::WHITE,
                surface_high: Color32::from_rgb(0xEA, 0xF0, 0xED),
                outline: Color32::from_rgb(0xCF, 0xDA, 0xD5),
                text: Color32::from_rgb(0x16, 0x20, 0x1C),
                text_muted: Color32::from_rgb(0x55, 0x66, 0x60),
                danger: Color32::from_rgb(0xC6, 0x28, 0x28),
                warning: Color32::from_rgb(0xC7, 0x77, 0x00),
                success: Color32::from_rgb(0x1D, 0x6A, 0x5B),
            }
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let mut style = Style::default();
        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.panel_fill = self.bg;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = self.surface_high;
        visuals.faint_bg_color = self.surface_high;
        visuals.override_text_color = Some(self.text);

        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.outline);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(14);

        visuals.widgets.inactive.bg_fill = self.surface_high;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.outline);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(14);

        visuals.widgets.hovered.bg_fill = self.primary_container;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2, self.primary);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(14);

        visuals.widgets.active.bg_fill = self.primary;
        visuals.widgets.active.bg_stroke = Stroke::new(1.5, self.primary);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.on_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(14);

        visuals.selection.bg_fill = self.primary_container;
        visuals.selection.stroke = Stroke::new(1.5, self.primary);

        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.spacing.interact_size = egui::vec2(40.0, 38.0);
        style.spacing.window_margin = Margin::same(16);

        let egui_theme = if self.is_dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        ctx.set_style_of(egui_theme, style);
        ctx.set_theme(egui_theme);
    }

    pub fn card_frame(&self) -> egui::Frame {
        egui::Frame::NONE
            .fill(self.surface)
            .stroke(Stroke::new(1.0, self.outline))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(14))
    }

    pub fn pill_frame(&self, active: bool) -> egui::Frame {
        let (fill, stroke_color) = if active {
            (self.primary_container, self.primary)
        } else {
            (self.surface_high, self.outline)
        };
        egui::Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke_color))
            .corner_radius(CornerRadius::same(20))
            .inner_margin(Margin::symmetric(12, 6))
    }
}
