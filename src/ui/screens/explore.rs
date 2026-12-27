use eframe::egui::{self, Ui};

use crate::app::app_state::{AppEvent, AppState};
use crate::domain::experience::{Category, CostLevel, Difficulty, DurationBucket, LocationType};
use crate::ui::components::bottom_sheet::show_bottom_sheet;
use crate::ui::components::buttons::{primary_button, secondary_button};
use crate::ui::components::category_chip::category_chip;
use crate::ui::components::experience_card::experience_list_card;
use crate::ui::components::feedback::{empty_state, search_field};
use crate::ui::theme::{colors, dimens, IconKind};

pub fn render(ui: &mut Ui, state: &mut AppState, events: &mut Vec<AppEvent>) {
    ui.add_space(8.0);

    // Título y botón de filtros.
    let active_filters = state.explore_filters.active_sheet_filter_count();
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Explorar")
                .size(28.0)
                .strong()
                .color(colors::TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let filter_label = if active_filters > 0 {
                format!("Filtros ({active_filters})")
            } else {
                "Filtros".to_string()
            };
            if secondary_button(
                ui,
                &filter_label,
                Some(IconKind::Filters),
                122.0,
                active_filters > 0,
                true,
            )
            .clicked()
            {
                events.push(AppEvent::OpenFiltersSheet);
            }
        });
    });
    ui.add_space(10.0);

    // Campo de búsqueda (siempre visible arriba para funcionar cómodamente con el teclado Android).
    let mut query_buf = state.explore_filters.query.clone();
    let cleared = search_field(ui, &mut query_buf, "Buscar experiencias o categorías...");
    if cleared {
        events.push(AppEvent::ClearSearch);
    } else if query_buf != state.explore_filters.query {
        events.push(AppEvent::SearchChanged(query_buf));
    }

    ui.add_space(10.0);

    // Fila desplazable de categorías.
    egui::ScrollArea::horizontal()
        .id_salt("explore_categories_row")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let all_selected = state.explore_filters.category.is_none();
                if category_chip(ui, "Todas", all_selected).clicked() {
                    events.push(AppEvent::CategorySelected(None));
                }
                for cat in Category::ALL {
                    let selected = state.explore_filters.category == Some(cat);
                    if category_chip(ui, cat.short_label(), selected).clicked() {
                        events.push(AppEvent::CategorySelected(Some(cat)));
                    }
                }
            });
        });

    ui.add_space(10.0);

    // Lista de experiencias filtradas.
    let viewport_w = ui.available_width().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("explore_results_scroll")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.set_min_width(viewport_w);
            ui.set_max_width(viewport_w);

            if let Some(err) = state.repo.last_error() {
                if empty_state(
                    ui,
                    IconKind::Filters,
                    "No se pudieron cargar los datos de prueba",
                    err,
                    "Reintentar",
                ) {
                    events.push(AppEvent::RetryMockLoad);
                }
                ui.add_space(dimens::BOTTOM_SCROLL_CLEARANCE);
                return;
            }

            let results = state.repo.search_and_filter(&state.explore_filters);
            if results.is_empty() {
                if empty_state(
                    ui,
                    IconKind::Search,
                    "Sin coincidencias",
                    "Ninguna experiencia coincide con la búsqueda o los filtros actuales.",
                    "Limpiar filtros",
                ) {
                    events.push(AppEvent::FiltersCleared);
                }
            } else {
                ui.label(
                    egui::RichText::new(format!(
                        "{} {}",
                        results.len(),
                        if results.len() == 1 {
                            "experiencia"
                        } else {
                            "experiencias"
                        }
                    ))
                    .size(12.5)
                    .color(colors::TEXT_SECONDARY),
                );
                ui.add_space(6.0);

                for exp in results {
                    let st = state.repo.state(&exp.id);
                    if experience_list_card(ui, exp, st) {
                        events.push(AppEvent::OpenExperience(exp.id.clone()));
                    }
                    ui.add_space(10.0);
                }
            }

            ui.add_space(dimens::BOTTOM_SCROLL_CLEARANCE);
        });
}

/// Hoja inferior de filtros combinables (Duración, Dificultad, Coste, Lugar).
pub fn render_filters_sheet(
    ctx: &egui::Context,
    state: &mut AppState,
    events: &mut Vec<AppEvent>,
) {
    if !state.filters_sheet_open {
        return;
    }

    let mut close = false;
    let mut apply = false;
    let mut clear = false;

    let visual = state.visual.clone();
    let backdrop_closed =
        show_bottom_sheet(ctx, "explore_filters", "Filtros", &visual, |ui| {
            // Duración
            ui.label(
                egui::RichText::new("Duración")
                    .size(14.5)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for dur in DurationBucket::ALL {
                    let selected = state.draft_filters.duration == Some(dur);
                    if category_chip(ui, dur.label(), selected).clicked() {
                        state.toggle_draft_duration(dur);
                    }
                }
            });
            ui.add_space(14.0);

            // Dificultad
            ui.label(
                egui::RichText::new("Dificultad")
                    .size(14.5)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for diff in Difficulty::ALL {
                    let selected = state.draft_filters.difficulty == Some(diff);
                    if category_chip(ui, diff.label(), selected).clicked() {
                        state.toggle_draft_difficulty(diff);
                    }
                }
            });
            ui.add_space(14.0);

            // Coste
            ui.label(
                egui::RichText::new("Coste")
                    .size(14.5)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for cost in CostLevel::ALL {
                    let selected = state.draft_filters.cost == Some(cost);
                    if category_chip(ui, cost.label(), selected).clicked() {
                        state.toggle_draft_cost(cost);
                    }
                }
            });
            ui.add_space(14.0);

            // Lugar
            ui.label(
                egui::RichText::new("Lugar")
                    .size(14.5)
                    .strong()
                    .color(colors::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for loc in LocationType::ALL {
                    let selected = state.draft_filters.location == Some(loc);
                    if category_chip(ui, loc.label(), selected).clicked() {
                        state.toggle_draft_location(loc);
                    }
                }
            });
            ui.add_space(14.0);

            // Solo microaventuras
            if category_chip(
                ui,
                "Solo microaventuras",
                state.draft_filters.only_microadventures,
            )
            .clicked()
            {
                state.draft_filters.only_microadventures =
                    !state.draft_filters.only_microadventures;
            }

            ui.add_space(20.0);
            let full_w = ui.available_width();
            ui.horizontal(|ui| {
                let clear_w = (full_w * 0.38).max(112.0);
                let apply_w = (full_w - clear_w - dimens::CONTROL_GAP).max(140.0);
                if secondary_button(ui, "Limpiar", None, clear_w, false, true).clicked() {
                    clear = true;
                }
                if primary_button(ui, "Aplicar", Some(IconKind::Check), apply_w, true).clicked() {
                    apply = true;
                }
            });
            ui.add_space(8.0);
            if secondary_button(ui, "Cerrar", None, full_w, false, true).clicked() {
                close = true;
            }
        });

    if apply {
        events.push(AppEvent::FiltersApplied(state.draft_filters.clone()));
    } else if clear {
        events.push(AppEvent::FiltersCleared);
    } else if close || backdrop_closed {
        events.push(AppEvent::CloseFiltersSheet);
    }
}
