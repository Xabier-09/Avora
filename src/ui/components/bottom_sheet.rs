use eframe::egui::{self, Color32, CornerRadius, Pos2, Sense, Ui, Vec2};

use crate::domain::experience::VisualSettings;
use crate::ui::components::buttons::icon_button;
use crate::ui::theme::{colors, paint_glass_highlight, sheet_frame, IconKind};

/// Hoja inferior superpuesta de estilo Liquid Glass con fondo oscurecido y botón de cierre.
/// Devuelve `true` si el usuario solicitó cerrar pulsando el fondo o el botón de cierre.
pub fn show_bottom_sheet(
    ctx: &egui::Context,
    id_salt: &str,
    title: &str,
    visual: &VisualSettings,
    add_contents: impl FnOnce(&mut Ui),
) -> bool {
    let mut should_close = false;
    let content_rect = ctx.content_rect();

    // Capa de oscurecimiento detrás de la hoja inferior.
    egui::Area::new(egui::Id::unique((id_salt, "backdrop")))
        .order(egui::Order::Middle)
        .fixed_pos(content_rect.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(content_rect.size(), Sense::click());
            ui.painter().rect_filled(rect, CornerRadius::ZERO, colors::SCRIM);
            if resp.clicked() {
                should_close = true;
            }
        });

    let max_h = (content_rect.height() * 0.80).clamp(260.0, 640.0);
    let sheet_w = content_rect.width().min(540.0);

    egui::Area::new(egui::Id::unique((id_salt, "sheet")))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_BOTTOM, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_width(sheet_w);
            let frame_resp = sheet_frame(visual).show(ui, |ui| {
                ui.set_width(sheet_w - 40.0);

                // Tirador visual superior.
                ui.vertical_centered(|ui| {
                    let (handle_rect, _) = ui.allocate_exact_size(Vec2::new(40.0, 10.0), Sense::hover());
                    ui.painter().rect_filled(
                        egui::Rect::from_center_size(handle_rect.center(), Vec2::new(38.0, 4.0)),
                        CornerRadius::same(2),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 65),
                    );
                });
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .size(19.0)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, IconKind::Close, "Cerrar", false, colors::TEXT_SECONDARY)
                            .clicked()
                        {
                            should_close = true;
                        }
                    });
                });
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt((id_salt, "scroll"))
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .max_height((max_h - 90.0).max(160.0))
                    .show(ui, |ui| {
                        add_contents(ui);
                    });

                ui.add_space(crate::ui::theme::safe_bottom_inset());
            });
            paint_glass_highlight(
                ui.painter(),
                frame_resp.response.rect,
                crate::ui::theme::dimens::SHEET_RADIUS as f32,
            );
            let _ = Pos2::ZERO;
        });

    should_close
}
