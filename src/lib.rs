pub mod app;
pub mod data;
pub mod domain;
pub mod ui;

use std::time::Duration;

use eframe::egui;

use crate::app::app_state::{AppEvent, AppState};
use crate::app::navigation::Route;
use crate::ui::components::bottom_bar::{floating_bottom_bar, floating_toast};
use crate::ui::screens;
use crate::ui::theme::{self, colors, dimens};

const APP_NAME: &str = "AVORA";

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let deep_link = read_launch_uri(&app);
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);

    if let Err(error) = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            theme::install_theme(&cc.egui_ctx);
            Ok(Box::new(AvoraApp::new(deep_link)))
        }),
    ) {
        eprintln!("No se pudo iniciar AVORA: {error}");
    }
}

#[cfg(target_os = "android")]
fn read_launch_uri(
    app: &winit::platform::android::activity::AndroidApp,
) -> Result<Option<String>, String> {
    use jni::{
        objects::{JObject, JString},
        JavaVM,
    };

    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }
        .map_err(|error| format!("No se pudo acceder a la VM de Android: {error}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|error| format!("No se pudo conectar con Android: {error}"))?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let intent = env
        .call_method(&activity, "getIntent", "()Landroid/content/Intent;", &[])
        .and_then(|value| value.l())
        .map_err(|error| format!("No se pudo leer el intent de Android: {error}"))?;

    if intent.is_null() {
        return Ok(None);
    }

    let uri = env
        .call_method(intent, "getData", "()Landroid/net/Uri;", &[])
        .and_then(|value| value.l())
        .map_err(|error| format!("No se pudo leer la URI recibida: {error}"))?;

    if uri.is_null() {
        return Ok(None);
    }

    let uri_string = env
        .call_method(uri, "toString", "()Ljava/lang/String;", &[])
        .and_then(|value| value.l())
        .map_err(|error| format!("No se pudo convertir la URI recibida: {error}"))?;
    let uri_string = JString::from(uri_string);
    let uri = env
        .get_string(&uri_string)
        .map_err(|error| format!("No se pudo decodificar la URI recibida: {error}"))?
        .to_string_lossy()
        .into_owned();

    Ok(Some(uri))
}

pub struct AvoraApp {
    state: AppState,
}

impl AvoraApp {
    pub fn new(deep_link: Result<Option<String>, String>) -> Self {
        Self {
            state: AppState::new(deep_link),
        }
    }
}

impl eframe::App for AvoraApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let mut events = Vec::new();

        // Soporte del botón Atrás de Android (y Escape en pruebas de escritorio).
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            events.push(AppEvent::Back);
        }

        // Transición breve al cambiar de pantalla o usar «Sorpréndeme».
        let screen_elapsed = (now - self.state.screen_transition_start) as f32;
        let screen_opacity = if (0.0..0.22).contains(&screen_elapsed) {
            ctx.request_repaint_after(Duration::from_millis(16));
            let t = (screen_elapsed / 0.22).clamp(0.0, 1.0);
            0.78 + 0.22 * (t * t * (3.0 - 2.0 * t))
        } else {
            1.0
        };

        let surprise_elapsed = (now - self.state.surprise_anim_start) as f32;
        if (0.0..0.34).contains(&surprise_elapsed) {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        let current_route = self.state.nav.current.clone();
        let show_bottom_bar = self.state.nav.shows_bottom_bar();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(colors::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(dimens::SCREEN_PADDING as i8, 0)),
            )
            .show(ui, |ui| {
                // Fondo ambiental oscuro con degradados azules y violetas estáticos.
                let full_rect = ui.ctx().content_rect();
                theme::paint_ambient_background(ui.painter(), full_rect, &self.state.visual);

                // Zona segura superior fija FUERA del ScrollArea para que ningún contenido
                // se dibuje debajo de la barra de estado de Android al hacer scroll.
                ui.add_space(theme::safe_top_inset());

                let content_w = ui.available_width().max(120.0);
                ui.set_max_width(content_w);
                ui.set_opacity(screen_opacity);
                match current_route {
                    Route::Welcome => screens::welcome::render(ui, &self.state, &mut events),
                    Route::Onboarding { step } => {
                        screens::onboarding::render(ui, &self.state, step, &mut events)
                    }
                    Route::Tab(crate::app::navigation::MainTab::Home) => {
                        screens::home::render(ui, &self.state, now, &mut events)
                    }
                    Route::Tab(crate::app::navigation::MainTab::Explore) => {
                        screens::explore::render(ui, &mut self.state, &mut events)
                    }
                    Route::Tab(crate::app::navigation::MainTab::Journal) => {
                        screens::journal::render(ui, &self.state, &mut events)
                    }
                    Route::Tab(crate::app::navigation::MainTab::Profile) => {
                        screens::profile::render(ui, &self.state, &mut events)
                    }
                    Route::Detail { experience_id } => {
                        screens::experience_detail::render(ui, &self.state, &experience_id, &mut events)
                    }
                    Route::Active { experience_id } => {
                        screens::active_experience::render(ui, &self.state, &experience_id, &mut events)
                    }
                }
                ui.set_opacity(1.0);
            });

        // Capa funcional Liquid Glass: barra inferior flotante.
        if show_bottom_bar
            && !self.state.filters_sheet_open
            && self.state.completion_draft.is_none()
            && self.state.dismiss_target_id.is_none()
        {
            if let Some(tab) =
                floating_bottom_bar(&ctx, self.state.nav.active_tab, &self.state.visual)
            {
                events.push(AppEvent::SelectTab(tab));
            }
        }

        // Hojas inferiores superpuestas (filtros, motivo de descarte y cierre de experiencia).
        screens::explore::render_filters_sheet(&ctx, &mut self.state, &mut events);
        screens::experience_detail::render_dismiss_sheet(&ctx, &self.state, &mut events);
        screens::active_experience::render_completion_sheet(&ctx, &mut self.state, &mut events);

        // Confirmación temporal flotante (toast).
        if let Some(toast) = self.state.active_toast(now) {
            floating_toast(&ctx, &toast.text, toast.is_success, &self.state.visual);
            let remaining = (3.0 - (now - toast.shown_at)).max(0.05);
            ctx.request_repaint_after(Duration::from_secs_f64(remaining));
        }

        // Procesar eventos en orden al final del fotograma.
        for event in events {
            self.state.apply(event, now);
        }
    }
}
