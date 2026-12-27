use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::ui::components::bottom_sheet::show_bottom_sheet;
use crate::ui::components::buttons::{icon_button, primary_button, secondary_button};
use crate::ui::components::category_chip::metadata_chip;
use crate::ui::components::feedback::{empty_state, progress_bar};
use crate::ui::theme::{
    colors, dimens, paint_icon, safe_bottom_inset, show_card, IconKind,
};

pub fn render(ui: &mut Ui, state: &AppState, experience_id: &str, events: &mut Vec<AppEvent>) {
    let Some(exp) = state.repo.get_by_id(experience_id) else {
        ui.add_space(24.0);
        if empty_state(
            ui,
            IconKind::Explore,
            "Actividad no encontrada",
            "No pudimos abrir esta experiencia en curso.",
            "Volver",
        ) {
            events.push(AppEvent::Back);
        }
        return;
    };

    let exp_state = state.repo.state(&exp.id);
    let step_checks = exp_state
        .map(|s| s.step_checks.clone())
        .unwrap_or_else(|| vec![false; exp.steps.len()]);
    let done_count = step_checks.iter().filter(|&&c| c).count();
    let progress = if exp.steps.is_empty() {
        1.0
    } else {
        done_count as f32 / exp.steps.len() as f32
    };

    let viewport_w = ui.available_width().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt(("active_scroll", exp.id.as_str()))
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.set_min_width(viewport_w);
            ui.set_max_width(viewport_w);
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if icon_button(ui, IconKind::Back, "Volver", false, colors::TEXT_PRIMARY).clicked() {
                    events.push(AppEvent::Back);
                }
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Experiencia en curso")
                        .size(16.0)
                        .strong()
                        .color(colors::PRIMARY),
                );
            });
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new(&exp.title)
                    .size(25.0)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                metadata_chip(ui, &exp.duration_label, Some(colors::PRIMARY));
                metadata_chip(ui, exp.category.short_label(), None);
            });
            ui.add_space(12.0);

            show_card(ui, dimens::CARD_RADIUS_SECONDARY, 16, |ui| {
                ui.label(
                    egui::RichText::new("Objetivo")
                        .size(14.0)
                        .strong()
                        .color(colors::ACCENT),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&exp.objective)
                            .size(14.5)
                            .color(colors::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
            });

            ui.add_space(16.0);

            if !exp.steps.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Pasos")
                            .size(17.0)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{done_count}/{} completados", exp.steps.len()))
                                .size(13.0)
                                .color(colors::TEXT_SECONDARY),
                        );
                    });
                });
                ui.add_space(6.0);
                progress_bar(ui, progress, 7.0);
                ui.add_space(12.0);

                for (idx, step_text) in exp.steps.iter().enumerate() {
                    let checked = step_checks.get(idx).copied().unwrap_or(false);
                    if step_toggle_row(ui, idx + 1, step_text, checked).clicked() {
                        events.push(AppEvent::StepCompleted {
                            experience_id: exp.id.clone(),
                            step_index: idx,
                            completed: !checked,
                        });
                    }
                    ui.add_space(8.0);
                }
            } else {
                // La actividad no incluye pasos: mostrar descripción y permitir finalizar sin inventar instrucciones.
                show_card(ui, dimens::CARD_RADIUS_SECONDARY, 16, |ui| {
                    ui.label(
                        egui::RichText::new("Actividad libre")
                            .size(15.5)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&exp.description)
                                .size(14.5)
                                .color(colors::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                });
            }

            ui.add_space(24.0);
            if primary_button(
                ui,
                "Marcar como completada",
                Some(IconKind::Check),
                ui.available_width(),
                true,
            )
            .clicked()
            {
                events.push(AppEvent::OpenCompletionSheet(exp.id.clone()));
            }
            ui.add_space(10.0);
            if secondary_button(
                ui,
                "Salir y volver más tarde",
                None,
                ui.available_width(),
                false,
                true,
            )
            .clicked()
            {
                events.push(AppEvent::Back);
            }

            ui.add_space(safe_bottom_inset() + 28.0);
        });
}

fn step_toggle_row(ui: &mut Ui, number: usize, text: &str, checked: bool) -> egui::Response {
    let width = ui.available_width();
    let wrap_w = (width - 72.0).max(120.0);
    let galley = ui.painter().layout(
        text.to_string(),
        egui::FontId::proportional(14.5),
        if checked {
            colors::TEXT_SECONDARY
        } else {
            colors::TEXT_PRIMARY
        },
        wrap_w,
    );
    let height = (galley.size().y + 24.0).max(56.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());

    let bg = if checked {
        colors::SUCCESS_SOFT
    } else {
        colors::SURFACE
    };
    let border = if checked {
        Stroke::new(1.3, colors::SUCCESS)
    } else {
        Stroke::new(1.0, colors::BORDER_SUBTLE)
    };
    let cr = CornerRadius::same(16);
    ui.painter().rect_filled(rect, cr, bg);
    ui.painter().rect_stroke(rect, cr, border, StrokeKind::Inside);

    let circle_center = egui::Pos2::new(rect.left() + 26.0, rect.center().y);
    if checked {
        ui.painter().circle_filled(circle_center, 13.0, colors::SUCCESS);
        paint_icon(ui.painter(), circle_center, 14.0, IconKind::Check, colors::TEXT_ON_PRIMARY);
    } else {
        ui.painter().circle_stroke(circle_center, 12.0, Stroke::new(1.4, colors::BORDER_GLASS));
        ui.painter().text(
            circle_center,
            egui::Align2::CENTER_CENTER,
            format!("{number}"),
            egui::FontId::proportional(12.0),
            colors::TEXT_SECONDARY,
        );
    }

    ui.painter().galley(
        egui::Pos2::new(rect.left() + 52.0, rect.center().y - galley.size().y * 0.5),
        galley,
        if checked {
            colors::TEXT_SECONDARY
        } else {
            colors::TEXT_PRIMARY
        },
    );

    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, checked, text));
    resp
}

/// Formulario de cierre al marcar una experiencia como completada (en memoria para fase 2).
pub fn render_completion_sheet(
    ctx: &egui::Context,
    state: &mut AppState,
    events: &mut Vec<AppEvent>,
) {
    if state.completion_draft.is_none() {
        return;
    }

    let mut submit = false;
    let mut cancel = false;

    let visual = state.visual.clone();
    let backdrop_closed = show_bottom_sheet(
        ctx,
        "complete_experience",
        "Cerrar experiencia",
        &visual,
        |ui| {
            let Some(draft) = state.completion_draft.as_mut() else {
                return;
            };

            ui.label(
                egui::RichText::new("¿Qué te ha parecido?")
                    .size(15.0)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for star in 1..=5u8 {
                    let selected = draft.rating.unwrap_or(0) >= star;
                    let (r, resp) =
                        ui.allocate_exact_size(Vec2::splat(dimens::MIN_TOUCH_TARGET), Sense::click());
                    if selected {
                        ui.painter().circle_filled(
                            r.center(),
                            20.0,
                            Color32::from_rgba_unmultiplied(0xF5, 0xC4, 0x7A, 34),
                        );
                    }
                    paint_icon(
                        ui.painter(),
                        r.center(),
                        24.0,
                        if selected {
                            IconKind::StarFilled
                        } else {
                            IconKind::Star
                        },
                        if selected {
                            colors::WARNING
                        } else {
                            colors::TEXT_SECONDARY
                        },
                    );
                    if resp.clicked() {
                        draft.rating = Some(star);
                    }
                }
            });

            ui.add_space(14.0);
            ui.label(
                egui::RichText::new("Nota opcional")
                    .size(14.5)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::multiline(&mut draft.note)
                    .desired_rows(3)
                    .desired_width(ui.available_width())
                    .hint_text("Apunta cómo te fue o qué descubriste..."),
            );

            ui.add_space(14.0);
            let photo_label = if draft.photo_selected {
                "Foto opcional marcada (solo visual)"
            } else {
                "Añadir foto (vista previa sin subida)"
            };
            if secondary_button(
                ui,
                photo_label,
                Some(IconKind::Camera),
                ui.available_width(),
                draft.photo_selected,
                true,
            )
            .clicked()
            {
                draft.photo_selected = !draft.photo_selected;
            }
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "En esta fase el cierre se guarda solo en memoria; la subida real de fotos llegará con Supabase Storage.",
                )
                .size(12.0)
                .color(colors::TEXT_SECONDARY),
            );

            ui.add_space(18.0);
            if primary_button(
                ui,
                "Guardar en el Diario",
                Some(IconKind::Check),
                ui.available_width(),
                true,
            )
            .clicked()
            {
                submit = true;
            }
            ui.add_space(8.0);
            if secondary_button(ui, "Cancelar", None, ui.available_width(), false, true).clicked() {
                cancel = true;
            }
        },
    );

    if submit {
        if let Some(draft) = state.completion_draft.clone() {
            events.push(AppEvent::ExperienceCompleted {
                experience_id: draft.experience_id,
                rating: draft.rating,
                note: draft.note,
                photo_selected: draft.photo_selected,
            });
        }
    } else if cancel || backdrop_closed {
        events.push(AppEvent::CloseCompletionSheet);
    }
}
