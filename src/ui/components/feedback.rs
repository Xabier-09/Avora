use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Pos2, Sense, Stroke, Ui, Vec2};

use crate::ui::components::buttons::{icon_button, secondary_button};
use crate::ui::theme::{colors, dimens, paint_icon, show_card, IconKind};

/// Campo de búsqueda estilizado con foco claro y botón de borrado accesible (>= 48 dp).
pub fn search_field(ui: &mut Ui, query: &mut String, hint: &'static str) -> bool {
    let mut cleared = false;
    Frame::new()
        .fill(colors::SURFACE)
        .stroke(Stroke::new(1.0, colors::BORDER_GLASS))
        .corner_radius(CornerRadius::same(24))
        .inner_margin(Margin::symmetric(12, 2))
        .show(ui, |ui| {
            ui.set_min_height(dimens::MIN_TOUCH_TARGET);
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                paint_icon(ui.painter(), icon_rect.center(), 18.0, IconKind::Search, colors::TEXT_SECONDARY);

                let is_empty = query.is_empty();
                let text_edit = egui::TextEdit::singleline(query)
                    .frame(Frame::NONE)
                    .hint_text(egui::RichText::new(hint).color(colors::TEXT_SECONDARY))
                    .text_color(colors::TEXT_PRIMARY)
                    .font(egui::FontId::proportional(15.0))
                    .desired_width((ui.available_width() - 56.0).max(80.0));
                ui.add_sized([ui.available_width() - if is_empty { 4.0 } else { 52.0 }, 40.0], text_edit);

                if !query.is_empty() {
                    if icon_button(ui, IconKind::Close, "Borrar búsqueda", false, colors::TEXT_SECONDARY)
                        .clicked()
                    {
                        query.clear();
                        cleared = true;
                    }
                }
            });
        });
    cleared
}

/// Estado vacío o sin resultados reutilizable con mensaje claro y acción útil.
pub fn empty_state(
    ui: &mut Ui,
    icon: IconKind,
    title: &str,
    description: &str,
    action_label: &str,
) -> bool {
    let mut clicked = false;
    show_card(ui, dimens::CARD_RADIUS_SECONDARY, 24, |ui| {
        ui.vertical_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
            ui.painter().circle_filled(
                rect.center(),
                26.0,
                Color32::from_rgba_unmultiplied(colors::PRIMARY.r(), colors::PRIMARY.g(), colors::PRIMARY.b(), 26),
            );
            paint_icon(ui.painter(), rect.center(), 24.0, icon, colors::PRIMARY);

            ui.add_space(12.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(title)
                        .size(17.0)
                        .strong()
                        .color(colors::TEXT_PRIMARY),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(description)
                        .size(13.5)
                        .color(colors::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(16.0);
            if secondary_button(ui, action_label, None, 200.0, false, true).clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

/// Barra de progreso horizontal limpia para el onboarding y los pasos de una experiencia.
pub fn progress_bar(ui: &mut Ui, ratio: f32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let cr = CornerRadius::same((height * 0.5).ceil() as u8);
    ui.painter().rect_filled(
        rect,
        cr,
        Color32::from_rgba_unmultiplied(255, 255, 255, 24),
    );
    let clamped = ratio.clamp(0.0, 1.0);
    if clamped > 0.01 {
        let fill_rect = egui::Rect::from_min_size(
            rect.min,
            Vec2::new((rect.width() * clamped).max(height), rect.height()),
        );
        ui.painter().rect_filled(fill_rect, cr, colors::PRIMARY);
    }
    let _ = Pos2::ZERO;
}
