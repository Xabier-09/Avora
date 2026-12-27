use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::app_state::{AppEvent, AppState};
use crate::app::navigation::MainTab;
use crate::domain::experience::{ExperienceStatus, JournalTab};
use crate::ui::components::experience_card::journal_experience_row;
use crate::ui::components::feedback::empty_state;
use crate::ui::theme::{colors, dimens, IconKind};

pub fn render(ui: &mut Ui, state: &AppState, events: &mut Vec<AppEvent>) {
    ui.add_space(8.0);

    ui.label(
        egui::RichText::new("Diario")
            .size(28.0)
            .strong()
            .color(colors::TEXT_PRIMARY),
    );
    ui.label(
        egui::RichText::new("Tu recorrido de experiencias guardadas, en curso y completadas.")
            .size(13.5)
            .color(colors::TEXT_SECONDARY),
    );
    ui.add_space(14.0);

    // Selector segmentado de pestañas (>= 48 dp de altura).
    let bar_w = ui.available_width();
    let tabs = [
        (JournalTab::InProgress, "En curso"),
        (JournalTab::Completed, "Completadas"),
        (JournalTab::Saved, "Guardadas"),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let tab_w = (bar_w - 12.0) / 3.0;
        for (tab, label) in tabs {
            let active = state.journal_tab == tab;
            let count = state.repo.journal_items(tab).len();
            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(tab_w, dimens::MIN_TOUCH_TARGET),
                Sense::click(),
            );
            let cr = CornerRadius::same(18);
            let bg = if active {
                colors::PRIMARY_SOFT
            } else {
                colors::SURFACE
            };
            let border = if active {
                Stroke::new(1.3, colors::PRIMARY)
            } else {
                Stroke::new(1.0, colors::BORDER_SUBTLE)
            };
            ui.painter().rect_filled(rect, cr, bg);
            ui.painter().rect_stroke(rect, cr, border, StrokeKind::Inside);

            let fg = if active {
                colors::TEXT_PRIMARY
            } else {
                colors::TEXT_SECONDARY
            };
            let full_label = format!("{label} ({count})");
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                full_label,
                egui::FontId::proportional(12.5),
                fg,
            );
            if resp.clicked() {
                events.push(AppEvent::SelectJournalTab(tab));
            }
        }
    });

    ui.add_space(14.0);

    let viewport_w = ui.available_width().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt(("journal_scroll", state.journal_tab as u8))
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.set_min_width(viewport_w);
            ui.set_max_width(viewport_w);
            let items = state.repo.journal_items(state.journal_tab);

            if items.is_empty() {
                let (icon, title, desc) = match state.journal_tab {
                    JournalTab::InProgress => (
                        IconKind::Clock,
                        "Ninguna experiencia en curso",
                        "Aquí aparecerán las actividades que comiences y aún no hayas terminado.",
                    ),
                    JournalTab::Completed => (
                        IconKind::Check,
                        "Aún no hay experiencias completadas",
                        "Cuando cierres una actividad con tu valoración y nota, se guardará en esta lista.",
                    ),
                    JournalTab::Saved => (
                        IconKind::Bookmark,
                        "Tu lista de guardadas está vacía",
                        "Reserva las propuestas que te apetezca probar más tarde sin presión.",
                    ),
                };
                if empty_state(ui, icon, title, desc, "Ir a Explorar") {
                    events.push(AppEvent::SelectTab(MainTab::Explore));
                }
            } else {
                for exp in items {
                    if let Some(exp_state) = state.repo.state(&exp.id) {
                        if journal_experience_row(ui, exp, exp_state) {
                            if exp_state.status == ExperienceStatus::InProgress {
                                events.push(AppEvent::ExperienceStarted(exp.id.clone()));
                            } else {
                                events.push(AppEvent::OpenExperience(exp.id.clone()));
                            }
                        }
                        ui.add_space(10.0);
                    }
                }
            }

            let _ = Color32::TRANSPARENT;
            ui.add_space(dimens::BOTTOM_SCROLL_CLEARANCE);
        });
}
