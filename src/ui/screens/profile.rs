use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::ui::components::buttons::secondary_button;
use crate::ui::components::feedback::progress_bar;
use crate::ui::theme::{
    colors, dimens, paint_icon, show_card, IconKind,
};

pub fn render(ui: &mut Ui, state: &AppState, events: &mut Vec<AppEvent>) {
    let completed = state.repo.completed_count();
    let explored_cats = state.repo.explored_categories_count();
    let points = state.repo.total_points();
    let (level, level_title) = state.level_and_title();

    let viewport_w = ui.available_width().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("profile_scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.set_min_width(viewport_w);
            ui.set_max_width(viewport_w);
            ui.add_space(8.0);

            ui.label(
                egui::RichText::new("Perfil")
                    .size(28.0)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(14.0);

            // Cabecera de usuario invitado.
            show_card(ui, dimens::CARD_RADIUS_HERO, 18, |ui| {
                ui.horizontal(|ui| {
                    let (avatar_r, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
                    ui.painter().circle_filled(avatar_r.center(), 28.0, colors::PRIMARY_SOFT);
                    ui.painter().circle_stroke(avatar_r.center(), 28.0, Stroke::new(1.2, colors::PRIMARY));
                    paint_icon(ui.painter(), avatar_r.center(), 24.0, IconKind::Profile, colors::PRIMARY);

                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Usuario invitado")
                                .size(19.0)
                                .strong()
                                .color(colors::TEXT_PRIMARY),
                        );
                        ui.add_space(4.0);
                        let (badge_r, _) = ui.allocate_exact_size(Vec2::new(112.0, 24.0), Sense::hover());
                        ui.painter().rect_filled(
                            badge_r,
                            CornerRadius::same(12),
                            Color32::from_rgba_unmultiplied(185, 155, 255, 36),
                        );
                        ui.painter().text(
                            badge_r.center(),
                            egui::Align2::CENTER_CENTER,
                            "Modo invitado",
                            egui::FontId::proportional(11.5),
                            colors::ACCENT,
                        );
                    });
                });

                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Nivel {level} · {level_title}"))
                            .size(14.0)
                            .strong()
                            .color(colors::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{points} pts"))
                                .size(13.5)
                                .color(colors::WARNING),
                        );
                    });
                });
                ui.add_space(6.0);
                let next_ratio = ((points % 40) as f32) / 40.0;
                progress_bar(ui, if points == 0 { 0.0 } else { next_ratio.max(0.1) }, 6.0);
            });

            ui.add_space(14.0);

            // Resumen de progreso de prueba.
            let full_w = ui.available_width();
            let stat_w = (full_w - 10.0) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                stat_card(ui, stat_w, &completed.to_string(), "Completadas", colors::SUCCESS);
                stat_card(
                    ui,
                    stat_w,
                    &format!("{explored_cats}/8"),
                    "Categorías exploradas",
                    colors::PRIMARY,
                );
            });

            ui.add_space(14.0);

            // Preferencias.
            show_card(ui, dimens::CARD_RADIUS_SECONDARY, 16, |ui| {
                ui.label(
                    egui::RichText::new("Preferencias")
                        .size(16.0)
                        .strong()
                        .color(colors::TEXT_PRIMARY),
                );
                ui.add_space(4.0);
                let interests_summary = if state.prefs.interests.is_empty() {
                    "Sin categorías seleccionadas todavía.".to_string()
                } else {
                    state
                        .prefs
                        .interests
                        .iter()
                        .map(|c| c.short_label())
                        .collect::<Vec<_>>()
                        .join(" · ")
                };
                ui.label(
                    egui::RichText::new(interests_summary)
                        .size(13.0)
                        .color(colors::TEXT_SECONDARY),
                );
                ui.add_space(10.0);
                if secondary_button(
                    ui,
                    "Editar preferencias",
                    Some(IconKind::Filters),
                    ui.available_width(),
                    false,
                    true,
                )
                .clicked()
                {
                    events.push(AppEvent::OpenOnboarding { from_profile: true });
                }
            });

            ui.add_space(14.0);

            // Configuración visual básica (permite reducir transparencias si dificulta la lectura).
            show_card(ui, dimens::CARD_RADIUS_SECONDARY, 16, |ui| {
                ui.label(
                    egui::RichText::new("Apariencia y legibilidad")
                        .size(16.0)
                        .strong()
                        .color(colors::TEXT_PRIMARY),
                );
                ui.add_space(10.0);

                if toggle_row(
                    ui,
                    "Reducir transparencias",
                    "Hace más opacos la barra inferior y los paneles.",
                    state.visual.reduce_transparency,
                )
                .clicked()
                {
                    events.push(AppEvent::SetReduceTransparency(!state.visual.reduce_transparency));
                }

                ui.add_space(10.0);

                if toggle_row(
                    ui,
                    "Degradado ambiental",
                    "Muestra un fondo azulado y violeta muy sutil.",
                    state.visual.show_subtle_glow,
                )
                .clicked()
                {
                    events.push(AppEvent::SetSubtleGlow(!state.visual.show_subtle_glow));
                }
            });

            ui.add_space(14.0);

            // Espacio reservado honesto para la futura conexión con Google (sin fingir sesión real).
            show_card(ui, dimens::CARD_RADIUS_SECONDARY, 16, |ui| {
                let inner_w = ui.available_width();
                ui.horizontal_top(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 18.0, colors::SURFACE_ELEVATED);
                    paint_icon(ui.painter(), r.center(), 18.0, IconKind::Shield, colors::TEXT_SECONDARY);
                    ui.add_space(6.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new((inner_w - 50.0).max(100.0), 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new("Cuenta con Google (próxima fase)")
                                        .size(14.5)
                                        .strong()
                                        .color(colors::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        "La sincronización con Supabase y el inicio de sesión opcional todavía no están activos en este prototipo.",
                                    )
                                    .size(12.5)
                                    .color(colors::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        },
                    );
                });
            });

            ui.add_space(dimens::BOTTOM_SCROLL_CLEARANCE);
        });
}

fn stat_card(ui: &mut Ui, width: f32, value: &str, label: &str, accent: Color32) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 84.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            show_card(ui, dimens::CARD_RADIUS_SECONDARY, 14, |ui| {
                ui.label(egui::RichText::new(value).size(24.0).strong().color(accent));
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(label)
                            .size(12.0)
                            .color(colors::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            });
        },
    );
}

fn toggle_row(ui: &mut Ui, title: &str, subtitle: &str, enabled: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 54.0), Sense::click());

    let text_max_w = (width - 68.0).max(120.0);
    let title_galley = ui.painter().layout(
        title.to_string(),
        egui::FontId::proportional(14.5),
        colors::TEXT_PRIMARY,
        text_max_w,
    );
    let sub_galley = ui.painter().layout(
        subtitle.to_string(),
        egui::FontId::proportional(12.0),
        colors::TEXT_SECONDARY,
        text_max_w,
    );
    let total_text_h = title_galley.size().y + 2.0 + sub_galley.size().y;
    let start_y = rect.center().y - total_text_h * 0.5;
    ui.painter().galley(egui::Pos2::new(rect.left(), start_y), title_galley, colors::TEXT_PRIMARY);
    ui.painter().galley(
        egui::Pos2::new(rect.left(), start_y + 20.0),
        sub_galley,
        colors::TEXT_SECONDARY,
    );

    // Interruptor táctil claro (borde + relleno + posición del círculo).
    let switch_rect = egui::Rect::from_center_size(
        egui::Pos2::new(rect.right() - 26.0, rect.center().y),
        Vec2::new(46.0, 26.0),
    );
    let bg = if enabled {
        colors::PRIMARY
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
    };
    ui.painter().rect_filled(switch_rect, CornerRadius::same(13), bg);
    ui.painter().rect_stroke(
        switch_rect,
        CornerRadius::same(13),
        Stroke::new(1.0, if enabled { colors::PRIMARY } else { colors::BORDER_GLASS }),
        StrokeKind::Inside,
    );
    let knob_x = if enabled {
        switch_rect.right() - 13.0
    } else {
        switch_rect.left() + 13.0
    };
    ui.painter().circle_filled(
        egui::Pos2::new(knob_x, switch_rect.center().y),
        9.0,
        if enabled { colors::TEXT_ON_PRIMARY } else { colors::TEXT_PRIMARY },
    );

    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, enabled, title));
    resp
}
