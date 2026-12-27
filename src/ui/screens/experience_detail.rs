use eframe::egui::{self, Color32, Pos2, Sense, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::domain::experience::{DismissReason, ExperienceStatus};
use crate::ui::components::bottom_sheet::show_bottom_sheet;
use crate::ui::components::buttons::{ghost_button, icon_button, primary_button, secondary_button};
use crate::ui::components::category_chip::metadata_chip;
use crate::ui::components::feedback::empty_state;
use crate::ui::theme::{
    card_frame, colors, dimens, paint_cover_artwork, paint_icon, safe_bottom_inset, safe_top_inset,
    IconKind,
};

pub fn render(ui: &mut Ui, state: &AppState, experience_id: &str, events: &mut Vec<AppEvent>) {
    let Some(exp) = state.repo.get_by_id(experience_id) else {
        ui.add_space(safe_top_inset() + 24.0);
        if empty_state(
            ui,
            IconKind::Explore,
            "Experiencia no encontrada",
            "Este elemento no está disponible en los datos de prueba.",
            "Volver",
        ) {
            events.push(AppEvent::Back);
        }
        return;
    };

    let exp_state = state.repo.state(&exp.id);
    let is_saved = exp_state.map(|s| s.saved).unwrap_or(false);
    let status = exp_state
        .map(|s| s.status)
        .unwrap_or(ExperienceStatus::Available);
    let dismissed_reason = exp_state.and_then(|s| s.dismissed_reason);

    egui::ScrollArea::vertical()
        .id_salt(("detail_scroll", exp.id.as_str()))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add_space(safe_top_inset() + 6.0);

            // 1. Portada principal con botón Volver superpuesto en estilo cristal.
            let cover_w = ui.available_width();
            let (cover_rect, _) = ui.allocate_exact_size(Vec2::new(cover_w, 210.0), Sense::hover());
            paint_cover_artwork(ui.painter(), cover_rect, exp.cover, dimens::CARD_RADIUS_HERO);

            let back_rect = egui::Rect::from_min_size(
                Pos2::new(cover_rect.left() + 12.0, cover_rect.top() + 12.0),
                Vec2::splat(dimens::MIN_TOUCH_TARGET),
            );
            let mut back_clicked = false;
            ui.scope_builder(egui::UiBuilder::new().max_rect(back_rect), |ui| {
                back_clicked =
                    icon_button(ui, IconKind::Back, "Volver", true, colors::TEXT_PRIMARY).clicked();
            });
            if back_clicked {
                events.push(AppEvent::Back);
            }

            ui.painter().text(
                Pos2::new(cover_rect.left() + 16.0, cover_rect.bottom() - 16.0),
                egui::Align2::LEFT_BOTTOM,
                exp.kind.label(),
                egui::FontId::proportional(12.5),
                colors::TEXT_PRIMARY,
            );

            ui.add_space(16.0);

            // 2. Categoría, título y metadatos.
            ui.label(
                egui::RichText::new(exp.category.label())
                    .size(13.0)
                    .color(colors::ACCENT),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(&exp.title)
                    .size(26.0)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                metadata_chip(ui, &exp.duration_label, Some(colors::PRIMARY));
                metadata_chip(ui, exp.difficulty.label(), None);
                metadata_chip(ui, &exp.cost_label, None);
                metadata_chip(ui, exp.location.label(), None);
                if exp.is_shared {
                    metadata_chip(ui, "Compartida", Some(colors::ACCENT));
                }
            });

            if let Some(reason) = dismissed_reason {
                ui.add_space(12.0);
                card_frame(dimens::CARD_RADIUS_SECONDARY, 12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Descartada: {}", reason.label()))
                                .size(13.0)
                                .color(colors::TEXT_SECONDARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ghost_button(ui, "Recuperar", colors::PRIMARY).clicked() {
                                events.push(AppEvent::RestoreDismissed(exp.id.clone()));
                            }
                        });
                    });
                });
            }

            ui.add_space(16.0);

            // 3. Descripción.
            card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("De qué trata")
                        .size(15.5)
                        .strong()
                        .color(colors::TEXT_PRIMARY),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(&exp.description)
                        .size(14.5)
                        .color(colors::TEXT_SECONDARY),
                );
            });

            // 4. Materiales (si existen).
            if !exp.materials.is_empty() {
                ui.add_space(12.0);
                card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Materiales")
                            .size(15.5)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.add_space(6.0);
                    for mat in &exp.materials {
                        ui.horizontal(|ui| {
                            let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            ui.painter().circle_filled(dot_r.center(), 3.0, colors::PRIMARY);
                            ui.label(
                                egui::RichText::new(mat)
                                    .size(14.0)
                                    .color(colors::TEXT_SECONDARY),
                            );
                        });
                    }
                });
            }

            // 5. Instrucciones o pasos (si existen).
            if !exp.steps.is_empty() {
                ui.add_space(12.0);
                card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Pasos sugeridos")
                            .size(15.5)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.add_space(8.0);
                    for (idx, step) in exp.steps.iter().enumerate() {
                        ui.horizontal_top(|ui| {
                            let (num_rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                            ui.painter().circle_filled(
                                num_rect.center(),
                                11.0,
                                colors::PRIMARY_SOFT,
                            );
                            ui.painter().text(
                                num_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{}", idx + 1),
                                egui::FontId::proportional(12.0),
                                colors::PRIMARY,
                            );
                            ui.label(
                                egui::RichText::new(step)
                                    .size(14.0)
                                    .color(colors::TEXT_SECONDARY),
                            );
                        });
                        ui.add_space(6.0);
                    }
                });
            }

            // 6. Consejos y precauciones (cuando existan).
            if !exp.tips.is_empty() {
                ui.add_space(12.0);
                card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                        paint_icon(ui.painter(), r.center(), 16.0, IconKind::Shield, colors::SUCCESS);
                        ui.label(
                            egui::RichText::new("Consejos y precauciones")
                                .size(15.5)
                                .strong()
                                .color(colors::TEXT_PRIMARY),
                        );
                    });
                    ui.add_space(6.0);
                    for tip in &exp.tips {
                        ui.label(
                            egui::RichText::new(format!("· {tip}"))
                                .size(13.5)
                                .color(colors::TEXT_SECONDARY),
                        );
                    }
                });
            }

            ui.add_space(20.0);

            // 7. Acciones con jerarquía visual clara: Principal "Comenzar", Secundaria "Guardar", Discreta "No me interesa".
            let start_label = match status {
                ExperienceStatus::InProgress => "Continuar actividad",
                ExperienceStatus::Completed => "Volver a hacer",
                ExperienceStatus::Available => "Comenzar",
            };
            if primary_button(ui, start_label, Some(IconKind::Sparkle), ui.available_width(), true)
                .clicked()
            {
                events.push(AppEvent::ExperienceStarted(exp.id.clone()));
            }
            ui.add_space(10.0);
            let save_label = if is_saved { "Guardada" } else { "Guardar" };
            let save_icon = if is_saved {
                IconKind::BookmarkFilled
            } else {
                IconKind::Bookmark
            };
            if secondary_button(
                ui,
                save_label,
                Some(save_icon),
                ui.available_width(),
                is_saved,
                true,
            )
            .clicked()
            {
                events.push(AppEvent::ExperienceSaved(exp.id.clone()));
            }
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                if ghost_button(ui, "No me interesa", colors::TEXT_SECONDARY).clicked() {
                    events.push(AppEvent::OpenDismissSheet(exp.id.clone()));
                }
            });

            ui.add_space(safe_bottom_inset() + 28.0);
        });
}

/// Hoja inferior para descartar una propuesta y elegir un motivo opcional.
pub fn render_dismiss_sheet(
    ctx: &egui::Context,
    state: &AppState,
    events: &mut Vec<AppEvent>,
) {
    let Some(target_id) = state.dismiss_target_id.clone() else {
        return;
    };

    let reasons = state
        .repo
        .get_by_id(&target_id)
        .filter(|e| !e.dismiss_reasons.is_empty())
        .map(|e| e.dismiss_reasons.clone())
        .unwrap_or_else(|| DismissReason::ALL.to_vec());

    let mut chosen: Option<DismissReason> = None;
    let backdrop_closed = show_bottom_sheet(
        ctx,
        "dismiss_reason",
        "No me interesa",
        &state.visual,
        |ui| {
            ui.label(
                egui::RichText::new(
                    "No pasa nada por descartar una propuesta. Si quieres, indica el motivo para mejorar el prototipo:",
                )
                .size(14.0)
                .color(colors::TEXT_SECONDARY),
            );
            ui.add_space(14.0);
            for reason in &reasons {
                if secondary_button(ui, reason.label(), None, ui.available_width(), false, true)
                    .clicked()
                {
                    chosen = Some(*reason);
                }
                ui.add_space(8.0);
            }
            ui.add_space(4.0);
            ui.vertical_centered(|ui| {
                if ghost_button(ui, "Cancelar", Color32::from_rgb(182, 190, 208)).clicked() {
                    events.push(AppEvent::CloseDismissSheet);
                }
            });
        },
    );

    if let Some(reason) = chosen {
        events.push(AppEvent::ExperienceDismissed {
            experience_id: target_id,
            reason,
        });
    } else if backdrop_closed {
        events.push(AppEvent::CloseDismissSheet);
    }
}
