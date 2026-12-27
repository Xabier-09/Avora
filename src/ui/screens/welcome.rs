use eframe::egui::{self, Sense, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::ui::components::buttons::primary_button;
use crate::ui::theme::{
    colors, dimens, paint_brand_mark, safe_bottom_inset, show_card, IconKind,
};

pub fn render(ui: &mut Ui, state: &AppState, events: &mut Vec<AppEvent>) {
    let available_h = ui.available_height();
    let viewport_w = ui.available_width().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("welcome_scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.set_min_width(viewport_w);
            ui.set_max_width(viewport_w);
            let top_pad = (available_h * 0.10).clamp(24.0, 84.0);
            ui.add_space(top_pad);

            ui.vertical_centered(|ui| {
                let (mark_rect, _) = ui.allocate_exact_size(Vec2::splat(88.0), Sense::hover());
                paint_brand_mark(ui.painter(), mark_rect.center(), 88.0);

                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new("AVORA")
                        .size(38.0)
                        .strong()
                        .color(colors::TEXT_PRIMARY),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Haz sitio a lo inesperado.")
                        .size(18.5)
                        .color(colors::ACCENT),
                );
                ui.add_space(26.0);

                let card_w = (ui.available_width() - 8.0).min(420.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, 0.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        show_card(ui, dimens::CARD_RADIUS_HERO, 20, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        "Descubre actividades, microaventuras y planes nuevos adaptados a tu ritmo. Puedes explorar todo el prototipo sin crear una cuenta.",
                                    )
                                    .size(15.0)
                                    .color(colors::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        });
                    },
                );

                ui.add_space(32.0);
                let btn_w = (ui.available_width() - 8.0).min(360.0);
                if primary_button(ui, "Empezar", Some(IconKind::ChevronRight), btn_w, true).clicked() {
                    events.push(AppEvent::StartFromWelcome);
                }
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("Sin registro · Datos de prueba en modo invitado")
                        .size(12.5)
                        .color(colors::TEXT_SECONDARY),
                );

                if let Ok(Some(uri)) = &state.deep_link {
                    ui.add_space(20.0);
                    ui.label(
                        egui::RichText::new(format!("Enlace recibido: {uri}"))
                            .size(11.5)
                            .color(colors::TEXT_SECONDARY),
                    );
                }
            });

            ui.add_space(safe_bottom_inset() + 28.0);
        });
}
