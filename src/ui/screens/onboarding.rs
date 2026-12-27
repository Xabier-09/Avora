use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::domain::experience::{
    Category, CostLevel, DurationBucket, PlacePreference, SocialPreference,
};
use crate::ui::components::buttons::{ghost_button, primary_button, secondary_button};
use crate::ui::components::category_chip::category_chip;
use crate::ui::components::feedback::progress_bar;
use crate::ui::theme::{
    card_frame, colors, dimens, paint_icon, safe_bottom_inset, safe_top_inset, IconKind,
};

pub fn render(ui: &mut Ui, state: &AppState, step: u8, events: &mut Vec<AppEvent>) {
    ui.add_space(safe_top_inset() + 8.0);

    // Cabecera con indicador de progreso y acción "Saltar".
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Paso {} de 2", step.clamp(1, 2)))
                .size(13.0)
                .color(colors::TEXT_SECONDARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ghost_button(ui, "Saltar", colors::TEXT_SECONDARY).clicked() {
                events.push(AppEvent::SkipOnboarding);
            }
        });
    });

    progress_bar(ui, if step <= 1 { 0.5 } else { 1.0 }, 5.0);
    ui.add_space(16.0);

    egui::ScrollArea::vertical()
        .id_salt(("onboarding_scroll", step))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if step <= 1 {
                render_step_1(ui, state, events);
            } else {
                render_step_2(ui, state, events);
            }
            ui.add_space(28.0);

            // Botones de navegación del paso.
            let full_w = ui.available_width();
            if step <= 1 {
                let label = if state.prefs.interests.is_empty() {
                    "Continuar sin elegir"
                } else {
                    "Continuar"
                };
                if primary_button(ui, label, Some(IconKind::ChevronRight), full_w, true).clicked() {
                    events.push(AppEvent::OnboardingNext);
                }
            } else {
                ui.horizontal(|ui| {
                    let back_w = (full_w * 0.36).max(110.0);
                    let finish_w = (full_w - back_w - dimens::CONTROL_GAP).max(140.0);
                    if secondary_button(ui, "Atrás", Some(IconKind::Back), back_w, false, true)
                        .clicked()
                    {
                        events.push(AppEvent::OnboardingBack);
                    }
                    if primary_button(ui, "Finalizar", Some(IconKind::Check), finish_w, true)
                        .clicked()
                    {
                        events.push(AppEvent::FinishOnboarding);
                    }
                });
            }

            ui.add_space(safe_bottom_inset() + 24.0);
        });
}

fn render_step_1(ui: &mut Ui, state: &AppState, events: &mut Vec<AppEvent>) {
    ui.label(
        egui::RichText::new("¿Qué te gustaría descubrir?")
            .size(26.0)
            .strong()
            .color(colors::TEXT_PRIMARY),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(
            "Elige todas las categorías que te llamen la atención. Podrás cambiarlas cuando quieras desde Perfil.",
        )
        .size(14.5)
        .color(colors::TEXT_SECONDARY),
    );
    ui.add_space(18.0);

    for category in Category::ALL {
        let selected = state.prefs.has_interest(category);
        if selectable_category_row(ui, category.label(), selected).clicked() {
            events.push(AppEvent::OnboardingToggleInterest(category));
        }
        ui.add_space(8.0);
    }
}

fn selectable_category_row(ui: &mut Ui, label: &str, selected: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(width, 54.0_f32.max(dimens::MIN_TOUCH_TARGET)),
        Sense::click(),
    );

    let bg = if selected {
        colors::PRIMARY_SOFT
    } else if resp.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 24)
    } else {
        colors::SURFACE
    };
    let border = if selected {
        Stroke::new(1.5, colors::PRIMARY)
    } else {
        Stroke::new(1.0, colors::BORDER_SUBTLE)
    };

    let painter = ui.painter();
    let cr = CornerRadius::same(16);
    painter.rect_filled(rect, cr, bg);
    painter.rect_stroke(rect, cr, border, StrokeKind::Inside);

    painter.text(
        egui::Pos2::new(rect.left() + 16.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(15.0),
        if selected {
            colors::TEXT_PRIMARY
        } else {
            colors::TEXT_SECONDARY
        },
    );

    // Indicador circular de selección con marca de verificación (no depende solo del color).
    let check_center = egui::Pos2::new(rect.right() - 26.0, rect.center().y);
    if selected {
        painter.circle_filled(check_center, 12.0, colors::PRIMARY);
        paint_icon(painter, check_center, 14.0, IconKind::Check, colors::TEXT_ON_PRIMARY);
    } else {
        painter.circle_stroke(check_center, 11.0, Stroke::new(1.4, colors::BORDER_GLASS));
    }

    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    resp
}

fn render_step_2(ui: &mut Ui, state: &AppState, events: &mut Vec<AppEvent>) {
    ui.label(
        egui::RichText::new("¿Qué tipo de planes te encajan?")
            .size(26.0)
            .strong()
            .color(colors::TEXT_PRIMARY),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(
            "Estas preferencias ayudan a afinar las propuestas del prototipo sin pedir datos personales.",
        )
        .size(14.5)
        .color(colors::TEXT_SECONDARY),
    );
    ui.add_space(18.0);

    // Tiempo disponible.
    card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new("Tiempo disponible aproximado")
                .size(15.0)
                .strong()
                .color(colors::TEXT_PRIMARY),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if category_chip(ui, "Indiferente", state.prefs.time_pref.is_none()).clicked() {
                events.push(AppEvent::OnboardingSetTime(None));
            }
            for dur in DurationBucket::ALL {
                if category_chip(ui, dur.label(), state.prefs.time_pref == Some(dur)).clicked() {
                    events.push(AppEvent::OnboardingSetTime(Some(dur)));
                }
            }
        });
    });

    ui.add_space(12.0);

    // Presupuesto.
    card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new("Presupuesto aproximado")
                .size(15.0)
                .strong()
                .color(colors::TEXT_PRIMARY),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if category_chip(ui, "Cualquiera", state.prefs.budget_pref.is_none()).clicked() {
                events.push(AppEvent::OnboardingSetBudget(None));
            }
            for cost in CostLevel::ALL {
                if category_chip(ui, cost.label(), state.prefs.budget_pref == Some(cost)).clicked() {
                    events.push(AppEvent::OnboardingSetBudget(Some(cost)));
                }
            }
        });
    });

    ui.add_space(12.0);

    // Lugar preferido.
    card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new("¿Dónde te apetece más?")
                .size(15.0)
                .strong()
                .color(colors::TEXT_PRIMARY),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for place in PlacePreference::ALL {
                if category_chip(ui, place.label(), state.prefs.place_pref == place).clicked() {
                    events.push(AppEvent::OnboardingSetPlace(place));
                }
            }
        });
    });

    ui.add_space(12.0);

    // Individual o compartida.
    card_frame(dimens::CARD_RADIUS_SECONDARY, 16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new("¿Solo o en compañía?")
                .size(15.0)
                .strong()
                .color(colors::TEXT_PRIMARY),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for social in SocialPreference::ALL {
                if category_chip(ui, social.label(), state.prefs.social_pref == social).clicked() {
                    events.push(AppEvent::OnboardingSetSocial(social));
                }
            }
        });
    });
}
