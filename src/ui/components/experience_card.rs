use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Ui, Vec2,
};

use crate::domain::experience::{Experience, ExperienceKind, ExperienceStatus, UserExperienceState};
use crate::ui::components::category_chip::metadata_chip;
use crate::ui::theme::{
    colors, dimens, paint_cover_artwork, paint_icon, show_card, IconKind,
};

/// Tarjeta principal destacada de Inicio (con portada visual y acción clara).
/// Devuelve `true` cuando el usuario pulsa para abrir la ficha.
pub fn hero_experience_card(
    ui: &mut Ui,
    exp: &Experience,
    state: Option<&UserExperienceState>,
) -> bool {
    let mut open = false;
    show_card(ui, dimens::CARD_RADIUS_HERO, 14, |ui| {

        let cover_w = ui.available_width();
        let cover_h = 158.0;
        let (cover_rect, cover_resp) = ui.allocate_exact_size(Vec2::new(cover_w, cover_h), Sense::click());
        paint_cover_artwork(ui.painter(), cover_rect, exp.cover, 18);

        // Etiqueta superior tipo cristal sobre la portada.
        let badge_text = if exp.kind == ExperienceKind::Microadventure {
            "MICROAVENTURA"
        } else {
            exp.category.short_label()
        };
        let badge_font = FontId::proportional(11.0);
        let badge_galley = ui
            .painter()
            .layout_no_wrap(badge_text.to_string(), badge_font, colors::TEXT_PRIMARY);
        let badge_rect = Rect::from_min_size(
            Pos2::new(cover_rect.left() + 12.0, cover_rect.top() + 12.0),
            Vec2::new(badge_galley.size().x + 20.0, 26.0),
        );
        ui.painter().rect_filled(
            badge_rect,
            CornerRadius::same(13),
            Color32::from_rgba_unmultiplied(11, 16, 32, 185),
        );
        ui.painter().galley(
            Pos2::new(badge_rect.left() + 10.0, badge_rect.center().y - badge_galley.size().y * 0.5),
            badge_galley,
            colors::TEXT_PRIMARY,
        );

        if let Some(st) = state {
            if st.saved {
                let save_center = Pos2::new(cover_rect.right() - 24.0, cover_rect.top() + 24.0);
                ui.painter().circle_filled(
                    save_center,
                    15.0,
                    Color32::from_rgba_unmultiplied(11, 16, 32, 185),
                );
                paint_icon(ui.painter(), save_center, 16.0, IconKind::BookmarkFilled, colors::PRIMARY);
            }
        }

        // Título breve sobre el velo inferior para reforzar la jerarquía visual.
        ui.painter().text(
            Pos2::new(cover_rect.left() + 14.0, cover_rect.bottom() - 18.0),
            egui::Align2::LEFT_BOTTOM,
            exp.category.label(),
            FontId::proportional(12.0),
            Color32::from_rgba_unmultiplied(245, 246, 252, 215),
        );

        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(&exp.title)
                .size(20.0)
                .strong()
                .color(colors::TEXT_PRIMARY),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(&exp.short_description)
                .size(14.0)
                .color(colors::TEXT_SECONDARY),
        );
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            metadata_chip(ui, &exp.duration_label, Some(colors::PRIMARY));
            metadata_chip(ui, exp.difficulty.label(), None);
            metadata_chip(ui, &exp.cost_label, None);
        });
        ui.add_space(12.0);

        let cta = crate::ui::components::buttons::secondary_button(
            ui,
            "Ver experiencia",
            Some(IconKind::ChevronRight),
            ui.available_width(),
            false,
            true,
        );
        if cta.clicked() || cover_resp.clicked() {
            open = true;
        }
    });
    open
}

/// Tarjeta secundaria para listas de Explorar e Inicio ("Para ti").
pub fn experience_list_card(
    ui: &mut Ui,
    exp: &Experience,
    state: Option<&UserExperienceState>,
) -> bool {
    let mut clicked = false;
    let resp = show_card(ui, dimens::CARD_RADIUS_SECONDARY, 12, |ui| {
            let inner_w = ui.available_width();
            let inner_resp = ui.horizontal_top(|ui| {
                let thumb_size = Vec2::new(72.0, 72.0);
                let (thumb_rect, _) = ui.allocate_exact_size(thumb_size, Sense::hover());
                paint_cover_artwork(ui.painter(), thumb_rect, exp.cover, 14);
                paint_icon(
                    ui.painter(),
                    thumb_rect.center(),
                    22.0,
                    if exp.kind == ExperienceKind::Microadventure {
                        IconKind::Sparkle
                    } else {
                        IconKind::Explore
                    },
                    Color32::from_rgba_unmultiplied(255, 255, 255, 195),
                );

                ui.add_space(6.0);
                let text_w = (inner_w - 88.0).max(100.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(exp.category.short_label())
                                    .size(11.5)
                                    .color(colors::ACCENT),
                            );
                            if let Some(st) = state {
                                if st.status == ExperienceStatus::Completed {
                                    ui.label(
                                        egui::RichText::new("· Completada")
                                            .size(11.5)
                                            .color(colors::SUCCESS),
                                    );
                                } else if st.status == ExperienceStatus::InProgress {
                                    ui.label(
                                        egui::RichText::new("· En curso")
                                            .size(11.5)
                                            .color(colors::PRIMARY),
                                    );
                                } else if st.saved {
                                    ui.label(
                                        egui::RichText::new("· Guardada")
                                            .size(11.5)
                                            .color(colors::TEXT_SECONDARY),
                                    );
                                }
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&exp.title)
                                    .size(15.5)
                                    .strong()
                                    .color(colors::TEXT_PRIMARY),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&exp.short_description)
                                    .size(12.5)
                                    .color(colors::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    },
                );
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                metadata_chip(ui, &exp.duration_label, Some(colors::PRIMARY));
                metadata_chip(ui, exp.difficulty.label(), None);
                metadata_chip(ui, &exp.cost_label, None);
                metadata_chip(ui, exp.location.label(), None);
            });
            inner_resp.response
        })
        .response;

    let interact = ui.interact(
        resp.rect,
        ui.scope_id().with(("exp_card", exp.id.as_str())),
        Sense::click(),
    );
    if interact.clicked() {
        clicked = true;
    }
    clicked
}

/// Fila compacta para el Diario (miniatura, título, categoría, fecha/estado y valoración).
pub fn journal_experience_row(
    ui: &mut Ui,
    exp: &Experience,
    state: &UserExperienceState,
) -> bool {
    let mut clicked = false;
    let resp = show_card(ui, dimens::CARD_RADIUS_SECONDARY, 12, |ui| {
            let inner_w = ui.available_width();
            ui.horizontal(|ui| {
                let (thumb_rect, _) = ui.allocate_exact_size(Vec2::new(56.0, 56.0), Sense::hover());
                paint_cover_artwork(ui.painter(), thumb_rect, exp.cover, 12);
                paint_icon(
                    ui.painter(),
                    thumb_rect.center(),
                    18.0,
                    match state.status {
                        ExperienceStatus::Completed => IconKind::Check,
                        ExperienceStatus::InProgress => IconKind::Clock,
                        ExperienceStatus::Available => IconKind::BookmarkFilled,
                    },
                    Color32::WHITE,
                );

                ui.add_space(6.0);
                ui.allocate_ui_with_layout(
                    Vec2::new((inner_w - 94.0).max(90.0), 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&exp.title)
                                    .size(15.0)
                                    .strong()
                                    .color(colors::TEXT_PRIMARY),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(exp.category.label())
                                    .size(12.0)
                                    .color(colors::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                        ui.horizontal_wrapped(|ui| {
                            let status_text = state
                                .last_updated_label
                                .as_deref()
                                .unwrap_or(match state.status {
                                    ExperienceStatus::Completed => "Completada",
                                    ExperienceStatus::InProgress => "En curso",
                                    ExperienceStatus::Available => "Guardada",
                                });
                            let status_color = match state.status {
                                ExperienceStatus::Completed => colors::SUCCESS,
                                ExperienceStatus::InProgress => colors::PRIMARY,
                                ExperienceStatus::Available => colors::ACCENT,
                            };
                            ui.label(egui::RichText::new(status_text).size(11.5).color(status_color));
                            if let Some(rating) = state.rating {
                                ui.label(
                                    egui::RichText::new(format!("· {rating}/5"))
                                        .size(11.5)
                                        .color(colors::WARNING),
                                );
                            }
                        });
                    },
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    paint_icon(ui.painter(), icon_rect.center(), 16.0, IconKind::ChevronRight, colors::TEXT_SECONDARY);
                });
            });
        })
        .response;

    let interact = ui.interact(
        resp.rect,
        ui.scope_id().with(("journal_row", exp.id.as_str())),
        Sense::click(),
    );
    if interact.clicked() {
        clicked = true;
    }
    clicked
}
