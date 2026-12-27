use eframe::egui::{self, Color32, Sense, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::domain::experience::Category;
use crate::ui::components::buttons::{ghost_button, primary_button};
use crate::ui::components::category_chip::category_chip;
use crate::ui::components::experience_card::{experience_list_card, hero_experience_card};
use crate::ui::theme::{
    colors, dimens, paint_icon, show_card, IconKind,
};

pub fn render(ui: &mut Ui, state: &AppState, now: f64, events: &mut Vec<AppEvent>) {
    let elapsed_surprise = (now - state.surprise_anim_start) as f32;
    let surprise_anim = if (0.0..0.32).contains(&elapsed_surprise) {
        let t = (elapsed_surprise / 0.32).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else {
        1.0
    };

    let viewport_w = ui.available_width().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("home_scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.set_min_width(viewport_w);
            ui.set_max_width(viewport_w);
            ui.add_space(8.0);

            // 1. Encabezado corto con saludo y frase de AVORA.
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Hola, Explorador")
                            .size(26.0)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new("Haz sitio a lo inesperado.")
                            .size(14.0)
                            .color(colors::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (badge_rect, _) = ui.allocate_exact_size(Vec2::new(82.0, 34.0), Sense::hover());
                    ui.painter().rect_filled(
                        badge_rect,
                        egui::CornerRadius::same(17),
                        colors::SURFACE,
                    );
                    ui.painter().rect_stroke(
                        badge_rect,
                        egui::CornerRadius::same(17),
                        egui::Stroke::new(1.0, colors::BORDER_SUBTLE),
                        egui::StrokeKind::Inside,
                    );
                    paint_icon(
                        ui.painter(),
                        egui::Pos2::new(badge_rect.left() + 18.0, badge_rect.center().y),
                        15.0,
                        IconKind::StarFilled,
                        colors::WARNING,
                    );
                    ui.painter().text(
                        egui::Pos2::new(badge_rect.left() + 32.0, badge_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("{} pts", state.repo.total_points()),
                        egui::FontId::proportional(13.0),
                        colors::TEXT_PRIMARY,
                    );
                });
            });

            ui.add_space(16.0);

            // 2. Tarjeta principal de descubrimiento.
            if let Some(featured) = state
                .repo
                .get_by_id(&state.featured_id)
                .or_else(|| state.repo.all().first())
            {
                let featured_state = state.repo.state(&featured.id);
                let top_offset = (1.0 - surprise_anim) * 10.0;
                if top_offset > 0.2 {
                    ui.add_space(top_offset);
                }
                ui.set_opacity(0.65 + 0.35 * surprise_anim);
                if hero_experience_card(ui, featured, featured_state) {
                    events.push(AppEvent::OpenExperience(featured.id.clone()));
                }
                ui.set_opacity(1.0);
            }

            ui.add_space(14.0);

            // 3. Botón destacado «Sorpréndeme».
            if primary_button(
                ui,
                "Sorpréndeme",
                Some(IconKind::Sparkle),
                ui.available_width(),
                true,
            )
            .clicked()
            {
                events.push(AppEvent::SurpriseRequested);
            }

            ui.add_space(24.0);

            // 4. Bloque «Para ti».
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Para ti")
                        .size(19.0)
                        .strong()
                        .color(colors::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_button(ui, "Ver todo", colors::PRIMARY).clicked() {
                        events.push(AppEvent::CategorySelected(None));
                    }
                });
            });
            ui.add_space(8.0);

            let for_you = state.repo.recommended(&state.prefs, Some(&state.featured_id));
            for exp in for_you.into_iter().take(3) {
                let st = state.repo.state(&exp.id);
                if experience_list_card(ui, exp, st) {
                    events.push(AppEvent::OpenExperience(exp.id.clone()));
                }
                ui.add_space(10.0);
            }

            ui.add_space(16.0);

            // 5. Acceso a microaventuras.
            let micro_count = state.repo.microadventures().len();
            let micro_resp = show_card(ui, dimens::CARD_RADIUS_SECONDARY, 16, |ui| {
                    let inner_w = ui.available_width();
                    ui.horizontal(|ui| {
                        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                        ui.painter().circle_filled(
                            icon_rect.center(),
                            22.0,
                            Color32::from_rgba_unmultiplied(
                                colors::ACCENT.r(),
                                colors::ACCENT.g(),
                                colors::ACCENT.b(),
                                36,
                            ),
                        );
                        paint_icon(ui.painter(), icon_rect.center(), 20.0, IconKind::Clock, colors::ACCENT);
                        ui.add_space(8.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new((inner_w - 88.0).max(100.0), 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.label(
                                    egui::RichText::new("Microaventuras")
                                        .size(16.0)
                                        .strong()
                                        .color(colors::TEXT_PRIMARY),
                                );
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format!(
                                            "{micro_count} planes breves de 5 a 20 minutos"
                                        ))
                                        .size(13.0)
                                        .color(colors::TEXT_SECONDARY),
                                    )
                                    .wrap(),
                                );
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                            paint_icon(ui.painter(), r.center(), 16.0, IconKind::ChevronRight, colors::PRIMARY);
                        });
                    });
                })
                .response;

            if ui
                .interact(micro_resp.rect, ui.scope_id().with("home_micro_cta"), Sense::click())
                .clicked()
            {
                events.push(AppEvent::ExploreMicroadventures);
            }

            ui.add_space(22.0);

            // 6. Acceso rápido a categorías.
            ui.label(
                egui::RichText::new("Explora por categoría")
                    .size(19.0)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for cat in Category::ALL {
                    let selected = state.prefs.has_interest(cat);
                    if category_chip(ui, cat.short_label(), selected).clicked() {
                        events.push(AppEvent::CategorySelected(Some(cat)));
                    }
                }
            });

            ui.add_space(dimens::BOTTOM_SCROLL_CLEARANCE);
        });
}
