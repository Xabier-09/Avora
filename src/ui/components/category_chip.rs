use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::ui::theme::{colors, dimens, paint_icon, IconKind};

/// Chip de categoría interactivo (48 dp de altura mínima).
/// Nunca depende solo del color: combina borde, fondo y marca de verificación.
pub fn category_chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let font = FontId::proportional(13.5);
    let fg = if selected {
        colors::TEXT_PRIMARY
    } else {
        colors::TEXT_SECONDARY
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let check_space = if selected { 22.0 } else { 0.0 };
    let desired = Vec2::new(
        (galley.size().x + 28.0 + check_space).max(dimens::MIN_TOUCH_TARGET),
        dimens::MIN_TOUCH_TARGET,
    );
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    let bg = if selected {
        colors::PRIMARY_SOFT
    } else if response.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
    } else {
        colors::SURFACE
    };
    let border = if selected {
        Stroke::new(1.4, colors::PRIMARY)
    } else {
        Stroke::new(1.0, colors::BORDER_SUBTLE)
    };

    let painter = ui.painter();
    let visual_rect = rect.shrink2(Vec2::new(0.0, 4.0));
    let cr = CornerRadius::same(20);
    painter.rect_filled(visual_rect, cr, bg);
    painter.rect_stroke(visual_rect, cr, border, StrokeKind::Inside);

    let mut x = visual_rect.left() + 14.0;
    if selected {
        paint_icon(
            painter,
            Pos2::new(x + 7.0, visual_rect.center().y),
            15.0,
            IconKind::Check,
            colors::PRIMARY,
        );
        x += 22.0;
    }
    painter.galley(
        Pos2::new(x, visual_rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );

    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    response
}

/// Chip de metadato no interactivo (duración, dificultad, coste, ubicación).
/// Visualmente plano para distinguirse claramente de los botones.
pub fn metadata_chip(ui: &mut Ui, text: &str, accent: Option<Color32>) {
    let fg = accent.unwrap_or(colors::TEXT_SECONDARY);
    let bg = match accent {
        Some(c) => Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 30),
        None => Color32::from_rgba_unmultiplied(255, 255, 255, 14),
    };
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = Vec2::new(galley.size().x + 16.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().galley(
        Pos2::new(rect.left() + 8.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
}
