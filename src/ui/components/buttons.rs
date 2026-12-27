use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};

use crate::ui::theme::{colors, dimens, paint_icon, IconKind};

/// Botón principal tipo cápsula (>= 48 dp), con estados normal, pulsado y deshabilitado.
pub fn primary_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<IconKind>,
    width: f32,
    enabled: bool,
) -> Response {
    let height = 52.0_f32.max(dimens::MIN_TOUCH_TARGET);
    let desired = Vec2::new(width.max(dimens::MIN_TOUCH_TARGET), height);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let bg = if !enabled {
        Color32::from_rgba_unmultiplied(colors::PRIMARY.r(), colors::PRIMARY.g(), colors::PRIMARY.b(), 75)
    } else if response.is_pointer_button_down_on() {
        colors::PRIMARY_PRESSED
    } else if response.hovered() {
        Color32::from_rgb(0x9A, 0xA9, 0xFF)
    } else {
        colors::PRIMARY
    };

    let fg = if enabled {
        colors::TEXT_ON_PRIMARY
    } else {
        Color32::from_rgba_unmultiplied(245, 246, 252, 130)
    };

    let painter = ui.painter();
    let cr = CornerRadius::same(dimens::PILL_RADIUS);
    painter.rect_filled(rect, cr, bg);
    if enabled {
        // Sutil reflejo superior para sensación táctil cuidada.
        painter.line_segment(
            [Pos2::new(rect.left() + 18.0, rect.top() + 1.5), Pos2::new(rect.right() - 18.0, rect.top() + 1.5)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 95)),
        );
    }

    let font = FontId::proportional(16.0);
    let center = rect.center();
    if let Some(kind) = icon {
        let galley = painter.layout_no_wrap(label.to_string(), font.clone(), fg);
        let total_w = 18.0 + 8.0 + galley.size().x;
        let start_x = center.x - total_w * 0.5;
        paint_icon(painter, Pos2::new(start_x + 9.0, center.y), 18.0, kind, fg);
        painter.galley(
            Pos2::new(start_x + 26.0, center.y - galley.size().y * 0.5),
            galley,
            fg,
        );
    } else {
        painter.text(center, Align2::CENTER_CENTER, label, font, fg);
    }

    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response
}

/// Botón secundario con borde fino y fondo discreto (>= 48 dp).
pub fn secondary_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<IconKind>,
    width: f32,
    selected: bool,
    enabled: bool,
) -> Response {
    let height = 48.0_f32.max(dimens::MIN_TOUCH_TARGET);
    let desired = Vec2::new(width.max(dimens::MIN_TOUCH_TARGET), height);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let bg = if !enabled {
        Color32::from_rgba_unmultiplied(255, 255, 255, 10)
    } else if selected {
        colors::PRIMARY_SOFT
    } else if response.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 34)
    } else if response.hovered() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 24)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 16)
    };

    let border = if selected {
        Stroke::new(1.3, colors::PRIMARY)
    } else {
        Stroke::new(1.0, colors::BORDER_GLASS)
    };

    let fg = if !enabled {
        Color32::from_rgba_unmultiplied(182, 190, 208, 120)
    } else if selected {
        colors::PRIMARY
    } else {
        colors::TEXT_PRIMARY
    };

    let painter = ui.painter();
    let cr = CornerRadius::same(dimens::PILL_RADIUS);
    painter.rect_filled(rect, cr, bg);
    painter.rect_stroke(rect, cr, border, StrokeKind::Inside);

    let font = FontId::proportional(15.0);
    let center = rect.center();
    if let Some(kind) = icon {
        let galley = painter.layout_no_wrap(label.to_string(), font.clone(), fg);
        let total_w = 18.0 + 8.0 + galley.size().x;
        let start_x = center.x - total_w * 0.5;
        paint_icon(painter, Pos2::new(start_x + 9.0, center.y), 18.0, kind, fg);
        painter.galley(
            Pos2::new(start_x + 26.0, center.y - galley.size().y * 0.5),
            galley,
            fg,
        );
    } else {
        painter.text(center, Align2::CENTER_CENTER, label, font, fg);
    }

    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response
}

/// Botón de texto simple con área táctil mínima de 48 × 48 dp.
pub fn ghost_button(ui: &mut Ui, label: &str, color: Color32) -> Response {
    let font = FontId::proportional(14.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), color);
    let width = (galley.size().x + 24.0).max(dimens::MIN_TOUCH_TARGET);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, dimens::MIN_TOUCH_TARGET), Sense::click());

    if response.is_pointer_button_down_on() || response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(14),
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        );
    }

    ui.painter().galley(
        Pos2::new(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    response
}

/// Botón de icono circular de 48 × 48 dp (estilo cristal sobre fotografías o cabeceras).
pub fn icon_button(
    ui: &mut Ui,
    icon: IconKind,
    accessible_label: &str,
    glass_overlay: bool,
    tint: Color32,
) -> Response {
    let size = Vec2::splat(dimens::MIN_TOUCH_TARGET);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let bg = if response.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(46, 58, 92, 230)
    } else if glass_overlay {
        Color32::from_rgba_unmultiplied(20, 28, 48, 200)
    } else if response.hovered() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 12)
    };

    let painter = ui.painter();
    let radius = rect.width() * 0.5;
    painter.circle_filled(rect.center(), radius, bg);
    painter.circle_stroke(rect.center(), radius, Stroke::new(1.0, colors::BORDER_GLASS));
    paint_icon(painter, rect.center(), 20.0, icon, tint);

    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, accessible_label));
    response
}
