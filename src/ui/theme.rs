use eframe::egui::{
    self, Color32, CornerRadius, Frame, Margin, Painter, Pos2, Rect, Shadow, Stroke, StrokeKind,
    Vec2,
};

use crate::domain::experience::{CoverPalette, VisualSettings};

/// Tokens centrales de color, forma y espaciado de AVORA (Liquid Glass).
pub mod colors {
    use super::Color32;

    pub const BACKGROUND: Color32 = Color32::from_rgb(0x0B, 0x10, 0x20); // #0B1020
    pub const SURFACE: Color32 = Color32::from_rgb(0x15, 0x1D, 0x30); // #151D30
    pub const SURFACE_ELEVATED: Color32 = Color32::from_rgb(0x1B, 0x25, 0x3C);
    pub const GLASS_TINT_RGB: (u8, u8, u8) = (0x20, 0x2B, 0x43); // #202B43
    pub const PRIMARY: Color32 = Color32::from_rgb(0x8B, 0x9C, 0xFF); // #8B9CFF
    pub const PRIMARY_PRESSED: Color32 = Color32::from_rgb(0x75, 0x87, 0xF0);
    pub const PRIMARY_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0x8B, 0x9C, 0xFF, 42);
    pub const ACCENT: Color32 = Color32::from_rgb(0xB9, 0x9B, 0xFF); // #B99BFF
    pub const ACCENT_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0xB9, 0x9B, 0xFF, 36);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF5, 0xF6, 0xFC); // #F5F6FC
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB6, 0xBE, 0xD0); // #B6BED0
    pub const TEXT_ON_PRIMARY: Color32 = Color32::from_rgb(0x0B, 0x10, 0x20);
    pub const DIVIDER: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 26);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 24);
    pub const BORDER_GLASS: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 48);
    pub const HIGHLIGHT_TOP: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 68);
    pub const SUCCESS: Color32 = Color32::from_rgb(0x72, 0xD6, 0xAD); // #72D6AD
    pub const SUCCESS_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0x72, 0xD6, 0xAD, 38);
    pub const WARNING: Color32 = Color32::from_rgb(0xF5, 0xC4, 0x7A);
    pub const DANGER_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(0xF2, 0x8B, 0x82, 34);
    pub const DANGER_TEXT: Color32 = Color32::from_rgb(0xF6, 0xB2, 0xAC);
    pub const SCRIM: Color32 = Color32::from_rgba_unmultiplied_const(6, 9, 18, 170);
    pub const PHOTO_SCRIM: Color32 = Color32::from_rgba_unmultiplied_const(11, 16, 32, 165);
}

/// Radios de esquina y dimensiones mínimas en unidades lógicas (equivalentes a dp).
pub mod dimens {
    pub const MIN_TOUCH_TARGET: f32 = 48.0;
    pub const CONTROL_GAP: f32 = 8.0;
    pub const SCREEN_PADDING: f32 = 16.0;
    pub const CARD_RADIUS_HERO: u8 = 24;
    pub const CARD_RADIUS_SECONDARY: u8 = 18;
    pub const SHEET_RADIUS: u8 = 26;
    pub const PILL_RADIUS: u8 = 24;
    pub const BOTTOM_BAR_HEIGHT: f32 = 68.0;
    pub const BOTTOM_BAR_SAFE_BOTTOM: f32 = 22.0;
    pub const BOTTOM_SCROLL_CLEARANCE: f32 = 120.0;
    pub const SAFE_TOP_ANDROID: f32 = 40.0;
    pub const SAFE_TOP_DESKTOP: f32 = 14.0;
}

pub fn safe_top_inset() -> f32 {
    if cfg!(target_os = "android") {
        dimens::SAFE_TOP_ANDROID
    } else {
        dimens::SAFE_TOP_DESKTOP
    }
}

pub fn safe_bottom_inset() -> f32 {
    if cfg!(target_os = "android") {
        dimens::BOTTOM_BAR_SAFE_BOTTOM
    } else {
        14.0
    }
}

/// Dibuja una tarjeta con ancho estrictamente acotado al espacio disponible,
/// evitando que un texto largo expanda la tarjeta más allá del borde de pantalla.
pub fn show_card<R>(
    ui: &mut egui::Ui,
    radius: u8,
    padding: i8,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let outer_w = ui.available_width().max(100.0);
    let inner_w = (outer_w - (padding as f32) * 2.0 - 2.0).max(80.0);
    card_frame(radius, padding).show(ui, |ui| {
        ui.set_min_width(inner_w);
        ui.set_max_width(inner_w);
        add_contents(ui)
    })
}

pub fn glass_fill(visual: &VisualSettings, strong: bool) -> Color32 {
    let (r, g, b) = colors::GLASS_TINT_RGB;
    let alpha = if visual.reduce_transparency {
        244
    } else if strong {
        228
    } else {
        202
    };
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

pub fn card_frame(radius: u8, padding: i8) -> Frame {
    Frame::new()
        .fill(colors::SURFACE)
        .stroke(Stroke::new(1.0, colors::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::same(padding))
        .shadow(Shadow {
            offset: [0, 6],
            blur: 14,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 75),
        })
}

pub fn elevated_card_frame(radius: u8, padding: i8) -> Frame {
    Frame::new()
        .fill(colors::SURFACE_ELEVATED)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::same(padding))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 18,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 90),
        })
}

pub fn glass_frame(visual: &VisualSettings, radius: u8, padding: i8, strong: bool) -> Frame {
    Frame::new()
        .fill(glass_fill(visual, strong))
        .stroke(Stroke::new(1.0, colors::BORDER_GLASS))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::same(padding))
        .shadow(Shadow {
            offset: [0, 10],
            blur: 22,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
        })
}

pub fn sheet_frame(visual: &VisualSettings) -> Frame {
    Frame::new()
        .fill(glass_fill(visual, true))
        .stroke(Stroke::new(1.0, colors::BORDER_GLASS))
        .corner_radius(CornerRadius {
            nw: dimens::SHEET_RADIUS,
            ne: dimens::SHEET_RADIUS,
            sw: 0,
            se: 0,
        })
        .inner_margin(Margin::symmetric(20, 16))
        .shadow(Shadow {
            offset: [0, -6],
            blur: 24,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 140),
        })
}

/// Dibuja un reflejo superior muy sutil en paneles de cristal.
pub fn paint_glass_highlight(painter: &Painter, rect: Rect, inset: f32) {
    let left = rect.left() + inset;
    let right = rect.right() - inset;
    if right <= left {
        return;
    }
    let y = rect.top() + 1.0;
    painter.line_segment(
        [Pos2::new(left, y), Pos2::new(right, y)],
        Stroke::new(1.0, colors::HIGHLIGHT_TOP),
    );
}

/// Aplica los estilos globales de egui coherentes con el tema oscuro de AVORA.
pub fn install_theme(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = colors::BACKGROUND;
    style.visuals.window_fill = colors::SURFACE;
    style.visuals.extreme_bg_color = Color32::from_rgb(0x10, 0x16, 0x28);
    style.visuals.faint_bg_color = colors::SURFACE;
    style.visuals.override_text_color = Some(colors::TEXT_PRIMARY);
    style.visuals.selection.bg_fill = colors::PRIMARY_SOFT;
    style.visuals.selection.stroke = Stroke::new(1.2, colors::PRIMARY);

    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, colors::TEXT_PRIMARY);
    style.visuals.widgets.noninteractive.bg_fill = colors::SURFACE;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, colors::BORDER_SUBTLE);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(14);

    style.visuals.widgets.inactive.bg_fill = colors::SURFACE_ELEVATED;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, colors::TEXT_PRIMARY);
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, colors::BORDER_SUBTLE);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(16);

    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x22, 0x2D, 0x48);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, colors::TEXT_PRIMARY);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, colors::PRIMARY);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(16);

    style.visuals.widgets.active.bg_fill = Color32::from_rgb(0x29, 0x36, 0x56);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, colors::TEXT_PRIMARY);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.4, colors::PRIMARY);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(16);

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 10.0);
    style.spacing.interact_size = Vec2::new(dimens::MIN_TOUCH_TARGET, dimens::MIN_TOUCH_TARGET);
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.scroll.floating = true;

    ctx.set_global_style(style);
}

/// Dibuja el fondo ambiental oscuro con degradados azules y violetas estáticos y muy discretos.
pub fn paint_ambient_background(painter: &Painter, rect: Rect, visual: &VisualSettings) {
    painter.rect_filled(rect, CornerRadius::ZERO, colors::BACKGROUND);
    if !visual.show_subtle_glow {
        return;
    }

    let blue_center = Pos2::new(rect.left() + rect.width() * 0.16, rect.top() + rect.height() * 0.10);
    let violet_center = Pos2::new(rect.right() - rect.width() * 0.10, rect.top() + rect.height() * 0.34);
    let bottom_center = Pos2::new(rect.center().x, rect.bottom() - rect.height() * 0.08);

    paint_soft_orb(painter, blue_center, rect.width() * 0.65, (72, 108, 240), 22);
    paint_soft_orb(painter, violet_center, rect.width() * 0.58, (152, 108, 245), 18);
    paint_soft_orb(painter, bottom_center, rect.width() * 0.62, (64, 96, 200), 14);
}

fn paint_soft_orb(painter: &Painter, center: Pos2, radius: f32, rgb: (u8, u8, u8), max_alpha: u8) {
    let steps = 5;
    for i in (1..=steps).rev() {
        let t = i as f32 / steps as f32;
        let alpha = ((max_alpha as f32) * (1.0 - t * 0.72) / steps as f32 * 2.0)
            .clamp(2.0, max_alpha as f32) as u8;
        painter.circle_filled(
            center,
            radius * t,
            Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, alpha),
        );
    }
}

/// Colores armónicos para las portadas locales generadas por categoría (sin dependencias externas).
pub fn cover_colors(palette: CoverPalette) -> (Color32, Color32, Color32) {
    match palette {
        CoverPalette::IndigoNight => (
            Color32::from_rgb(0x1D, 0x26, 0x4E),
            Color32::from_rgb(0x4D, 0x62, 0xC8),
            Color32::from_rgb(0x8B, 0x9C, 0xFF),
        ),
        CoverPalette::WarmAmber => (
            Color32::from_rgb(0x36, 0x22, 0x2A),
            Color32::from_rgb(0x9C, 0x57, 0x48),
            Color32::from_rgb(0xE8, 0xA8, 0x7C),
        ),
        CoverPalette::CyanGrid => (
            Color32::from_rgb(0x14, 0x2B, 0x3D),
            Color32::from_rgb(0x2B, 0x79, 0x9E),
            Color32::from_rgb(0x76, 0xC8, 0xDC),
        ),
        CoverPalette::CoralPulse => (
            Color32::from_rgb(0x35, 0x1E, 0x35),
            Color32::from_rgb(0xA3, 0x4C, 0x6F),
            Color32::from_rgb(0xEB, 0x92, 0xA6),
        ),
        CoverPalette::ForestMist => (
            Color32::from_rgb(0x16, 0x2E, 0x30),
            Color32::from_rgb(0x2D, 0x74, 0x68),
            Color32::from_rgb(0x72, 0xD6, 0xAD),
        ),
        CoverPalette::RoyalPlum => (
            Color32::from_rgb(0x29, 0x1E, 0x44),
            Color32::from_rgb(0x6C, 0x4B, 0xA8),
            Color32::from_rgb(0xB9, 0x9B, 0xFF),
        ),
        CoverPalette::SlateCalm => (
            Color32::from_rgb(0x1F, 0x29, 0x3D),
            Color32::from_rgb(0x47, 0x5D, 0x80),
            Color32::from_rgb(0x9D, 0xB4, 0xD4),
        ),
        CoverPalette::VioletSpark => (
            Color32::from_rgb(0x26, 0x1E, 0x47),
            Color32::from_rgb(0x6E, 0x5C, 0xD4),
            Color32::from_rgb(0xC0, 0xA6, 0xFF),
        ),
    }
}

/// Dibuja una portada visual estilizada dentro de `rect` (sustituye temporalmente a fotografías
/// reales en fase 2, garantizando nitidez en Android sin red).
pub fn paint_cover_artwork(painter: &Painter, rect: Rect, palette: CoverPalette, radius: u8) {
    let (base, mid, accent) = cover_colors(palette);
    let cr = CornerRadius::same(radius);

    painter.rect_filled(rect, cr, base);

    let clipped = painter.with_clip_rect(rect);
    let orb1 = Pos2::new(rect.right() - rect.width() * 0.22, rect.top() + rect.height() * 0.24);
    let orb2 = Pos2::new(rect.left() + rect.width() * 0.18, rect.bottom() - rect.height() * 0.12);
    clipped.circle_filled(
        orb1,
        rect.height() * 0.72,
        Color32::from_rgba_unmultiplied(mid.r(), mid.g(), mid.b(), 120),
    );
    clipped.circle_filled(
        orb2,
        rect.height() * 0.56,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 72),
    );

    // Anillos finos y líneas geométricas sutiles para dar profundidad fotográfica.
    let ring_center = Pos2::new(rect.right() - rect.width() * 0.18, rect.center().y - rect.height() * 0.08);
    clipped.circle_stroke(
        ring_center,
        rect.height() * 0.36,
        Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
    );
    clipped.circle_stroke(
        ring_center,
        rect.height() * 0.58,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
    );

    // Velo inferior de contraste para cualquier etiqueta superpuesta.
    let scrim_rect = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + rect.height() * 0.45),
        rect.max,
    );
    clipped.rect_filled(
        scrim_rect,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: radius,
            se: radius,
        },
        Color32::from_rgba_unmultiplied(11, 16, 32, 130),
    );
    clipped.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
        StrokeKind::Inside,
    );
}

/// Iconos vectoriales propios para evitar cajas vacías (`□`) por glifos de emoji no incluidos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Home,
    Explore,
    Journal,
    Profile,
    Sparkle,
    Back,
    Close,
    Search,
    Filters,
    Bookmark,
    BookmarkFilled,
    Check,
    Clock,
    Star,
    StarFilled,
    ChevronRight,
    Camera,
    Shield,
}

pub fn paint_icon(painter: &Painter, center: Pos2, size: f32, kind: IconKind, color: Color32) {
    let r = size * 0.42;
    let stroke = Stroke::new((size * 0.085).clamp(1.4, 2.2), color);

    match kind {
        IconKind::Home => {
            let roof_top = Pos2::new(center.x, center.y - r * 0.92);
            let roof_l = Pos2::new(center.x - r, center.y - r * 0.05);
            let roof_r = Pos2::new(center.x + r, center.y - r * 0.05);
            painter.line_segment([roof_l, roof_top], stroke);
            painter.line_segment([roof_top, roof_r], stroke);
            let base_rect = Rect::from_min_max(
                Pos2::new(center.x - r * 0.68, center.y - r * 0.12),
                Pos2::new(center.x + r * 0.68, center.y + r * 0.85),
            );
            painter.line_segment([Pos2::new(base_rect.left(), base_rect.top()), Pos2::new(base_rect.left(), base_rect.bottom())], stroke);
            painter.line_segment([Pos2::new(base_rect.right(), base_rect.top()), Pos2::new(base_rect.right(), base_rect.bottom())], stroke);
            painter.line_segment([Pos2::new(base_rect.left(), base_rect.bottom()), Pos2::new(base_rect.right(), base_rect.bottom())], stroke);
        }
        IconKind::Explore => {
            painter.circle_stroke(center, r * 0.88, stroke);
            let p1 = Pos2::new(center.x - r * 0.34, center.y + r * 0.34);
            let p2 = Pos2::new(center.x + r * 0.36, center.y - r * 0.36);
            painter.line_segment([p1, p2], stroke);
            painter.circle_filled(center, r * 0.16, color);
        }
        IconKind::Journal => {
            let book = Rect::from_center_size(center, Vec2::new(r * 1.48, r * 1.66));
            painter.rect_stroke(book, CornerRadius::same(3), stroke, StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(book.left() + r * 0.42, book.top()), Pos2::new(book.left() + r * 0.42, book.bottom())],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(book.left() + r * 0.68, center.y - r * 0.25), Pos2::new(book.right() - r * 0.26, center.y - r * 0.25)],
                Stroke::new(stroke.width * 0.85, color),
            );
            painter.line_segment(
                [Pos2::new(book.left() + r * 0.68, center.y + r * 0.20), Pos2::new(book.right() - r * 0.36, center.y + r * 0.20)],
                Stroke::new(stroke.width * 0.85, color),
            );
        }
        IconKind::Profile => {
            painter.circle_stroke(Pos2::new(center.x, center.y - r * 0.34), r * 0.40, stroke);
            let shoulder_y = center.y + r * 0.72;
            let l = Pos2::new(center.x - r * 0.76, shoulder_y);
            let ml = Pos2::new(center.x - r * 0.42, center.y + r * 0.22);
            let mr = Pos2::new(center.x + r * 0.42, center.y + r * 0.22);
            let ri = Pos2::new(center.x + r * 0.76, shoulder_y);
            painter.line_segment([l, ml], stroke);
            painter.line_segment([ml, mr], stroke);
            painter.line_segment([mr, ri], stroke);
        }
        IconKind::Sparkle => {
            // Dos rombos convexos cruzados para evitar artefactos de polígonos cóncavos.
            let v_diamond = vec![
                Pos2::new(center.x, center.y - r),
                Pos2::new(center.x + r * 0.28, center.y),
                Pos2::new(center.x, center.y + r),
                Pos2::new(center.x - r * 0.28, center.y),
            ];
            let h_diamond = vec![
                Pos2::new(center.x - r, center.y),
                Pos2::new(center.x, center.y - r * 0.28),
                Pos2::new(center.x + r, center.y),
                Pos2::new(center.x, center.y + r * 0.28),
            ];
            painter.add(egui::Shape::convex_polygon(v_diamond, color, Stroke::NONE));
            painter.add(egui::Shape::convex_polygon(h_diamond, color, Stroke::NONE));
        }
        IconKind::Back => {
            let tip = Pos2::new(center.x - r * 0.56, center.y);
            painter.line_segment([Pos2::new(center.x + r * 0.12, center.y - r * 0.62), tip], stroke);
            painter.line_segment([tip, Pos2::new(center.x + r * 0.12, center.y + r * 0.62)], stroke);
            painter.line_segment([tip, Pos2::new(center.x + r * 0.72, center.y)], stroke);
        }
        IconKind::Close => {
            let d = r * 0.58;
            painter.line_segment([Pos2::new(center.x - d, center.y - d), Pos2::new(center.x + d, center.y + d)], stroke);
            painter.line_segment([Pos2::new(center.x + d, center.y - d), Pos2::new(center.x - d, center.y + d)], stroke);
        }
        IconKind::Search => {
            let lens = Pos2::new(center.x - r * 0.18, center.y - r * 0.18);
            painter.circle_stroke(lens, r * 0.58, stroke);
            painter.line_segment(
                [Pos2::new(lens.x + r * 0.42, lens.y + r * 0.42), Pos2::new(center.x + r * 0.80, center.y + r * 0.80)],
                stroke,
            );
        }
        IconKind::Filters => {
            for (dy, knob_x) in [(-0.55f32, -0.25f32), (0.0, 0.30), (0.55, -0.10)] {
                let y = center.y + r * dy;
                painter.line_segment([Pos2::new(center.x - r * 0.82, y), Pos2::new(center.x + r * 0.82, y)], stroke);
                painter.circle_filled(Pos2::new(center.x + r * knob_x, y), r * 0.22, color);
            }
        }
        IconKind::Bookmark | IconKind::BookmarkFilled => {
            let tl = Pos2::new(center.x - r * 0.56, center.y - r * 0.84);
            let tr = Pos2::new(center.x + r * 0.56, center.y - r * 0.84);
            let br = Pos2::new(center.x + r * 0.56, center.y + r * 0.82);
            let notch = Pos2::new(center.x, center.y + r * 0.34);
            let bl = Pos2::new(center.x - r * 0.56, center.y + r * 0.82);
            if kind == IconKind::BookmarkFilled {
                // Tres triángulos convexos alrededor de la muesca inferior.
                painter.add(egui::Shape::convex_polygon(vec![tl, tr, notch], color, Stroke::NONE));
                painter.add(egui::Shape::convex_polygon(vec![tl, notch, bl], color, Stroke::NONE));
                painter.add(egui::Shape::convex_polygon(vec![tr, br, notch], color, Stroke::NONE));
            } else {
                let pts = [tl, tr, br, notch, bl];
                for i in 0..pts.len() {
                    painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
                }
            }
        }
        IconKind::Check => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.65, center.y + r * 0.04), Pos2::new(center.x - r * 0.14, center.y + r * 0.54)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.14, center.y + r * 0.54), Pos2::new(center.x + r * 0.72, center.y - r * 0.48)],
                stroke,
            );
        }
        IconKind::Clock => {
            painter.circle_stroke(center, r * 0.82, stroke);
            painter.line_segment([center, Pos2::new(center.x, center.y - r * 0.44)], stroke);
            painter.line_segment([center, Pos2::new(center.x + r * 0.34, center.y + r * 0.16)], stroke);
        }
        IconKind::Star | IconKind::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { r * 0.92 } else { r * 0.42 };
                pts.push(Pos2::new(center.x + angle.cos() * rad, center.y + angle.sin() * rad));
            }
            if kind == IconKind::StarFilled {
                for i in 0..pts.len() {
                    let tri = vec![center, pts[i], pts[(i + 1) % pts.len()]];
                    painter.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
                }
            } else {
                for i in 0..pts.len() {
                    painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
                }
            }
        }
        IconKind::ChevronRight => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.25, center.y - r * 0.52), Pos2::new(center.x + r * 0.32, center.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(center.x + r * 0.32, center.y), Pos2::new(center.x - r * 0.25, center.y + r * 0.52)],
                stroke,
            );
        }
        IconKind::Camera => {
            let body = Rect::from_center_size(Pos2::new(center.x, center.y + r * 0.10), Vec2::new(r * 1.65, r * 1.15));
            painter.rect_stroke(body, CornerRadius::same(3), stroke, StrokeKind::Middle);
            painter.circle_stroke(body.center(), r * 0.32, stroke);
            painter.line_segment(
                [Pos2::new(center.x - r * 0.34, body.top() - r * 0.24), Pos2::new(center.x + r * 0.34, body.top() - r * 0.24)],
                stroke,
            );
        }
        IconKind::Shield => {
            let top_l = Pos2::new(center.x - r * 0.65, center.y - r * 0.58);
            let top_r = Pos2::new(center.x + r * 0.65, center.y - r * 0.58);
            let mid_l = Pos2::new(center.x - r * 0.65, center.y + r * 0.08);
            let mid_r = Pos2::new(center.x + r * 0.65, center.y + r * 0.08);
            let bot = Pos2::new(center.x, center.y + r * 0.86);
            painter.line_segment([top_l, top_r], stroke);
            painter.line_segment([top_l, mid_l], stroke);
            painter.line_segment([top_r, mid_r], stroke);
            painter.line_segment([mid_l, bot], stroke);
            painter.line_segment([mid_r, bot], stroke);
        }
    }
}

/// Dibuja el emblema minimalista de AVORA (dos órbitas suaves y destello central).
pub fn paint_brand_mark(painter: &Painter, center: Pos2, size: f32) {
    let r = size * 0.48;
    painter.circle_filled(
        center,
        r,
        Color32::from_rgba_unmultiplied(colors::PRIMARY.r(), colors::PRIMARY.g(), colors::PRIMARY.b(), 34),
    );
    painter.circle_stroke(center, r, Stroke::new(1.5, colors::BORDER_GLASS));
    painter.circle_stroke(
        center,
        r * 0.68,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(colors::ACCENT.r(), colors::ACCENT.g(), colors::ACCENT.b(), 95)),
    );
    paint_icon(painter, center, size * 0.44, IconKind::Sparkle, colors::TEXT_PRIMARY);
}
