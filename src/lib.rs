use eframe::egui;

const APP_NAME: &str = "AVORA";
const CALLBACK_URI: &str = "avora://auth/callback?code=phase2-test";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let deep_link = read_launch_uri(&app);
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);

    if let Err(error) = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |_| Ok(Box::new(AvoraApp::new(deep_link)))),
    ) {
        eprintln!("No se pudo iniciar AVORA: {error}");
    }
}

#[cfg(not(target_os = "android"))]
fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_| Ok(Box::new(AvoraApp::new(Ok(None))))),
    )
}

#[cfg(target_os = "android")]
fn read_launch_uri(
    app: &winit::platform::android::activity::AndroidApp,
) -> Result<Option<String>, String> {
    use jni::{
        JavaVM,
        objects::{JObject, JString},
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Welcome,
    OnboardingStep1,
    OnboardingStep2,
    Home,
    Explore,
    Detail(usize),
    Active(usize),
    Diary,
    Profile,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DiaryTab {
    InProgress,
    Completed,
    Saved,
}

#[derive(Clone)]
struct Experience {
    id: usize,
    title: String,
    category: String,
    duration: String,
    difficulty: String,
    cost: String,
    location: String,
    description: String,
    materials: Vec<String>,
    steps: Vec<String>,
    saved: bool,
    in_progress: bool,
    completed: bool,
}

struct AvoraApp {
    screen: Screen,
    deep_link: Result<Option<String>, String>,
    experiences: Vec<Experience>,
    selected_categories: Vec<String>,
    time_pref: String,
    budget_pref: String,
    search_query: String,
    filters_open: bool,
    diary_tab: DiaryTab,
    user_points: u32,
    active_step_checks: Vec<bool>,
}

impl AvoraApp {
    fn new(deep_link: Result<Option<String>, String>) -> Self {
        let experiences = vec![
            Experience {
                id: 0,
                title: "Fotografía urbana nocturna".to_string(),
                category: "Creatividad y arte".to_string(),
                duration: "1h".to_string(),
                difficulty: "Media".to_string(),
                cost: "Gratis".to_string(),
                location: "Exterior".to_string(),
                description: "Captura la esencia de tu ciudad bajo las luces artificiales y neones utilizando largas exposiciones o el modo noche de tu móvil.".to_string(),
                materials: vec!["Smartphone o cámara".to_string(), "Trípode opcional".to_string()],
                steps: vec![
                    "Busca una calle con escaparates o tráfico dinámico.".to_string(),
                    "Estabiliza el dispositivo apoyándolo o usando trípode.".to_string(),
                    "Realiza al menos 5 tomas probando diferentes ángulos.".to_string(),
                ],
                saved: false,
                in_progress: false,
                completed: false,
            },
            Experience {
                id: 1,
                title: "Ramen casero exprés".to_string(),
                category: "Gastronomía y cocina".to_string(),
                duration: "30m".to_string(),
                difficulty: "Baja".to_string(),
                cost: "Bajo".to_string(),
                location: "Casa".to_string(),
                description: "Prepara un caldo aromático y reconfortante con fideos instantáneos mejorados con ingredientes frescos y un huevo ajitama.".to_string(),
                materials: vec!["Fideos ramen".to_string(), "Caldo de pollo o verdura".to_string(), "Soja, ajo y jengibre".to_string(), "Huevo".to_string()],
                steps: vec![
                    "Hierve el caldo con ajo machacado y jengibre fresco.".to_string(),
                    "Cuece el huevo durante 6 minutos y enfríalo en agua con hielo.".to_string(),
                    "Cocina los fideos en el caldo y sirve con el huevo cortado por la mitad.".to_string(),
                ],
                saved: true,
                in_progress: false,
                completed: false,
            },
            Experience {
                id: 2,
                title: "Script simple de automatización".to_string(),
                category: "Tecnología y aprendizaje".to_string(),
                duration: "45m".to_string(),
                difficulty: "Media".to_string(),
                cost: "Gratis".to_string(),
                location: "Casa".to_string(),
                description: "Crea un pequeño programa o script para organizar automáticamente tus descargas o archivos pendientes.".to_string(),
                materials: vec!["Ordenador".to_string(), "Entorno de desarrollo".to_string()],
                steps: vec![
                    "Identifica una tarea repetitiva en tu equipo.".to_string(),
                    "Escribe un script en tu lenguaje preferido.".to_string(),
                    "Prueba el script con una carpeta de prueba y ejecútalo.".to_string(),
                ],
                saved: false,
                in_progress: false,
                completed: false,
            },
            Experience {
                id: 3,
                title: "Movilidad articular y estiramientos".to_string(),
                category: "Deporte y movimiento".to_string(),
                duration: "15m".to_string(),
                difficulty: "Baja".to_string(),
                cost: "Gratis".to_string(),
                location: "Casa".to_string(),
                description: "Una sesión fluida para liberar tensiones acumuladas en cuello, espalda y caderas tras horas frente a pantallas.".to_string(),
                materials: vec!["Esterilla o alfombra cómoda".to_string()],
                steps: vec![
                    "Realiza círculos suaves con el cuello y hombros.".to_string(),
                    "Moviliza la columna con la postura de gato-vaca.".to_string(),
                    "Estira caderas y piernas manteniendo respiraciones profundas.".to_string(),
                ],
                saved: false,
                in_progress: false,
                completed: false,
            },
            Experience {
                id: 4,
                title: "Paseo consciente de observación".to_string(),
                category: "Exploración y naturaleza".to_string(),
                duration: "40m".to_string(),
                difficulty: "Baja".to_string(),
                cost: "Gratis".to_string(),
                location: "Exterior".to_string(),
                description: "Camina por un parque cercano prestando atención plena a los detalles naturales que sueles pasar por alto.".to_string(),
                materials: vec!["Ropa cómoda".to_string()],
                steps: vec![
                    "Camina sin mirar el móvil durante 20 minutos.".to_string(),
                    "Observa las texturas de árboles, hojas o formaciones rocosas.".to_string(),
                    "Haz una pausa para respirar hondo antes de regresar.".to_string(),
                ],
                saved: false,
                in_progress: false,
                completed: false,
            },
        ];

        Self {
            screen: Screen::Welcome,
            deep_link,
            experiences,
            selected_categories: vec![],
            time_pref: "Cualquiera".to_string(),
            budget_pref: "Bajo".to_string(),
            search_query: "".to_string(),
            filters_open: false,
            diary_tab: DiaryTab::InProgress,
            user_points: 25,
            active_step_checks: vec![],
        }
    }
}

impl eframe::App for AvoraApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        let mut style = (*ctx.style()).clone();
        style.visuals.dark_mode = true;
        style.visuals.window_fill = egui::Color32::from_rgb(11, 16, 32);
        style.visuals.panel_fill = egui::Color32::from_rgb(11, 16, 32);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(21, 29, 48);
        style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(21, 29, 48);
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(32, 43, 67);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(45, 59, 92);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(139, 156, 255);
        ctx.set_style(style);

        egui::CentralPanel::default().show(ui, |ui| {
            match self.screen {
                Screen::Welcome => self.welcome_ui(ui),
                Screen::OnboardingStep1 => self.onboarding_step1_ui(ui),
                Screen::OnboardingStep2 => self.onboarding_step2_ui(ui),
                Screen::Home => self.home_ui(ui),
                Screen::Explore => self.explore_ui(ui),
                Screen::Detail(id) => self.detail_ui(ui, id),
                Screen::Active(id) => self.active_ui(ui, id),
                Screen::Diary => self.diary_ui(ui),
                Screen::Profile => self.profile_ui(ui),
            }
        });

        if matches!(self.screen, Screen::Home | Screen::Explore | Screen::Diary | Screen::Profile) {
            self.bottom_bar_ui(ui);
        }
    }
}

impl AvoraApp {
    fn welcome_ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading(egui::RichText::new(APP_NAME).size(36.0).color(egui::Color32::from_rgb(245, 246, 252)));
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Haz sitio a lo inesperado.").size(18.0).color(egui::Color32::from_rgb(182, 190, 208)));
            ui.add_space(30.0);

            let frame = egui::Frame::none()
                .fill(egui::Color32::from_rgb(21, 29, 48))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 30)))
                .rounding(16.0)
                .inner_margin(20.0);

            frame.show(ui, |ui| {
                ui.set_max_width(280.0);
                ui.label("AVORA te propone actividades, microaventuras y experiencias nuevas adaptadas a tus gustos para romper la rutina diaria sin complicaciones.");
            });

            ui.add_space(40.0);
            if ui.add_sized([220.0, 50.0], egui::Button::new(egui::RichText::new("Empezar").size(16.0))).clicked() {
                self.screen = Screen::OnboardingStep1;
            }

            if let Ok(Some(uri)) = &self.deep_link {
                ui.add_space(20.0);
                ui.label(format!("Enlace profundo: {uri}"));
            }
        });
    }

    fn onboarding_step1_ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            ui.heading("¿Qué te gustaría descubrir?");
            ui.label("Selecciona una o varias categorías de interés:");
            ui.add_space(15.0);

            let categories = vec![
                "Creatividad y arte",
                "Gastronomía y cocina",
                "Tecnología y aprendizaje",
                "Deporte y movimiento",
                "Exploración y naturaleza",
                "Cultura y conocimiento",
                "Vida cotidiana",
                "Actividades sociales y compartidas",
            ];

            egui::ScrollArea::vertical().max_height(350.0).show(ui, |ui| {
                for cat in categories {
                    let selected = self.selected_categories.iter().any(|c| c == cat);
                    let text = if selected { format!("✓ {cat}") } else { cat.to_string() };
                    if ui.add_sized([280.0, 44.0], egui::Button::new(text)).clicked() {
                        if selected {
                            self.selected_categories.retain(|c| c != cat);
                        } else {
                            self.selected_categories.push(cat.to_string());
                        }
                    }
                    ui.add_space(6.0);
                }
            });

            ui.add_space(20.0);
            ui.horizontal(|ui| {
                if ui.button("Saltar").clicked() {
                    self.screen = Screen::Home;
                }
                if ui.button("Continuar ->").clicked() {
                    self.screen = Screen::OnboardingStep2;
                }
            });
        });
    }

    fn onboarding_step2_ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.heading("¿Qué tipo de planes prefieres?");
            ui.label("Configura tus preferencias iniciales:");
            ui.add_space(20.0);

            ui.label("Tiempo disponible:");
            ui.horizontal(|ui| {
                for t in ["Corto (<30m)", "Medio (1h)", "Cualquiera"] {
                    if ui.radio(&mut self.time_pref, t.to_string()).clicked() {}
                }
            });

            ui.add_space(20.0);
            ui.label("Presupuesto:");
            ui.horizontal(|ui| {
                for b in ["Gratis", "Bajo", "Cualquiera"] {
                    if ui.radio(&mut self.budget_pref, b.to_string()).clicked() {}
                }
            });

            ui.add_space(40.0);
            ui.horizontal(|ui| {
                if ui.button("<- Atrás").clicked() {
                    self.screen = Screen::OnboardingStep1;
                }
                if ui.add_sized([140.0, 44.0], egui::Button::new("Finalizar")).clicked() {
                    self.screen = Screen::Home;
                }
            });
        });
    }

    fn home_ui(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.heading("Hola, Explorador");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("⭐ {} pts", self.user_points));
                });
            });
            ui.add_space(15.0);

            let surprise_btn = egui::Button::new(egui::RichText::new("✨ ¡Sorpréndeme!").size(16.0).color(egui::Color32::WHITE))
                .fill(egui::Color32::from_rgb(139, 156, 255));
            if ui.add_sized([ui.available_width(), 52.0], surprise_btn).clicked() {
                if !self.experiences.is_empty() {
                    let random_id = (ui.input(|i| i.time) * 10.0) as usize % self.experiences.len();
                    self.screen = Screen::Detail(random_id);
                }
            }
            ui.add_space(20.0);

            ui.label(egui::RichText::new("Destacado para ti").strong());
            ui.add_space(8.0);

            if let Some(exp) = self.experiences.first() {
                let frame = egui::Frame::none()
                    .fill(egui::Color32::from_rgb(21, 29, 48))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20)))
                    .rounding(16.0)
                    .inner_margin(16.0);

                frame.show(ui, |ui| {
                    ui.heading(&exp.title);
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&exp.category).color(egui::Color32::from_rgb(182, 190, 208)));
                    ui.add_space(8.0);
                    ui.label(&exp.description);
                    ui.add_space(12.0);
                    if ui.button("Ver experiencia").clicked() {
                        self.screen = Screen::Detail(exp.id);
                    }
                });
            }

            ui.add_space(60.0);
        });
    }

    fn explore_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(20.0);
        ui.heading("Explorar");
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search_query).hint_text("Buscar actividades..."));
            if ui.button("Filtros").clicked() {
                self.filters_open = !self.filters_open;
            }
        });

        if self.filters_open {
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(21, 29, 48))
                .rounding(12.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.label("Filtros rápidos:");
                    if ui.button("Limpiar filtros").clicked() {}
                });
        }

        ui.add_space(10.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let query = self.search_query.to_lowercase();
            let filtered: Vec<&Experience> = self.experiences.iter()
                .filter(|e| query.is_empty() || e.title.to_lowercase().contains(&query) || e.description.to_lowercase().contains(&query))
                .collect();

            if filtered.is_empty() {
                ui.label("No se encontraron experiencias.");
            } else {
                for exp in filtered {
                    let frame = egui::Frame::none()
                        .fill(egui::Color32::from_rgb(21, 29, 48))
                        .rounding(12.0)
                        .inner_margin(12.0);

                    frame.show(ui, |ui| {
                        ui.heading(&exp.title);
                        ui.label(format!("{} · {} · {}", exp.category, exp.duration, exp.difficulty));
                        ui.add_space(8.0);
                        if ui.button("Ver detalles").clicked() {
                            self.screen = Screen::Detail(exp.id);
                        }
                    });
                    ui.add_space(8.0);
                }
            }
            ui.add_space(60.0);
        });
    }

    fn detail_ui(&mut self, ui: &mut egui::Ui, id: usize) {
        let exp = &mut self.experiences[id];
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(10.0);
            if ui.button("<- Volver").clicked() {
                self.screen = Screen::Home;
            }
            ui.add_space(10.0);

            ui.heading(&exp.title);
            ui.label(egui::RichText::new(&exp.category).color(egui::Color32::from_rgb(182, 190, 208)));
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label(format!("⏱ {}", exp.duration));
                ui.label(format!("⚡ {}", exp.difficulty));
                ui.label(format!("💰 {}", exp.cost));
            });
            ui.add_space(15.0);

            ui.label(&exp.description);
            ui.add_space(15.0);

            ui.heading("Materiales necesarios:");
            for mat in &exp.materials {
                ui.label(format!("• {mat}"));
            }
            ui.add_space(15.0);

            ui.heading("Pasos:");
            for (idx, step) in exp.steps.iter().enumerate() {
                ui.label(format!("{}. {}", idx + 1, step));
            }
            ui.add_space(30.0);

            ui.horizontal(|ui| {
                let saved_label = if exp.saved { "★ Guardado" } else { "☆ Guardar" };
                if ui.button(saved_label).clicked() {
                    exp.saved = !exp.saved;
                }

                let start_btn = egui::Button::new("Comenzar actividad")
                    .fill(egui::Color32::from_rgb(139, 156, 255));
                if ui.add(start_btn).clicked() {
                    exp.in_progress = true;
                    self.active_step_checks = vec![false; exp.steps.len()];
                    self.screen = Screen::Active(exp.id);
                }
            });
            ui.add_space(40.0);
        });
    }

    fn active_ui(&mut self, ui: &mut egui::Ui, id: usize) {
        let exp = &mut self.experiences[id];
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(10.0);
            if ui.button("<- Salir al detalle").clicked() {
                self.screen = Screen::Detail(id);
            }
            ui.add_space(10.0);

            ui.heading(format!("En curso: {}", exp.title));
            ui.label("Marca los pasos a medida que los completes:");
            ui.add_space(15.0);

            for (idx, step) in exp.steps.iter().enumerate() {
                if idx >= self.active_step_checks.len() {
                    self.active_step_checks.push(false);
                }
                ui.checkbox(&mut self.active_step_checks[idx], step);
                ui.add_space(6.0);
            }

            ui.add_space(30.0);
            let all_checked = self.active_step_checks.iter().all(|&c| c);
            if ui.add_enabled(all_checked, egui::Button::new("Marcar como completada")).clicked() {
                exp.completed = true;
                exp.in_progress = false;
                self.user_points += 15;
                self.screen = Screen::Diary;
            }
            if !all_checked {
                ui.label(egui::RichText::new("Completa todos los pasos para finalizar.").size(12.0).color(egui::Color32::from_rgb(182, 190, 208)));
            }
            ui.add_space(40.0);
        });
    }

    fn diary_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(20.0);
        ui.heading("Diario de experiencias");
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            if ui.radio(self.diary_tab == DiaryTab::InProgress, "En curso").clicked() { self.diary_tab = DiaryTab::InProgress; }
            if ui.radio(self.diary_tab == DiaryTab::Completed, "Completadas").clicked() { self.diary_tab = DiaryTab::Completed; }
            if ui.radio(self.diary_tab == DiaryTab::Saved, "Guardadas").clicked() { self.diary_tab = DiaryTab::Saved; }
        });
        ui.add_space(15.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            let list: Vec<&Experience> = match self.diary_tab {
                DiaryTab::InProgress => self.experiences.iter().filter(|e| e.in_progress && !e.completed).collect(),
                DiaryTab::Completed => self.experiences.iter().filter(|e| e.completed).collect(),
                DiaryTab::Saved => self.experiences.iter().filter(|e| e.saved).collect(),
            };

            if list.is_empty() {
                ui.label("No hay experiencias en esta sección.");
            } else {
                for exp in list {
                    let frame = egui::Frame::none()
                        .fill(egui::Color32::from_rgb(21, 29, 48))
                        .rounding(12.0)
                        .inner_margin(12.0);

                    frame.show(ui, |ui| {
                        ui.heading(&exp.title);
                        ui.label(&exp.category);
                        ui.add_space(8.0);
                        if ui.button("Ver").clicked() {
                            self.screen = Screen::Detail(exp.id);
                        }
                    });
                    ui.add_space(8.0);
                }
            }
            ui.add_space(60.0);
        });
    }

    fn profile_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(20.0);
        ui.heading("Perfil");
        ui.add_space(15.0);

        let frame = egui::Frame::none()
            .fill(egui::Color32::from_rgb(21, 29, 48))
            .rounding(16.0)
            .inner_margin(16.0);

        frame.show(ui, |ui| {
            ui.heading("Modo Invitado");
            ui.label("Estás usando AVORA sin cuenta. Tu progreso se guarda localmente.");
            ui.add_space(10.0);
            ui.label(format!("Puntos acumulados: {}", self.user_points));
            ui.label(format!("Intereses seleccionados: {}", self.selected_categories.join(", ")));
        });

        ui.add_space(20.0);
        if ui.button("Editar preferencias iniciales").clicked() {
            self.screen = Screen::OnboardingStep1;
        }

        ui.add_space(60.0);
    }

    fn bottom_bar_ui(&mut self, ui: &mut egui::Ui) {
        let screen = self.screen;
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            let frame = egui::Frame::none()
                .fill(egui::Color32::from_rgb(17, 24, 39))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20)))
                .rounding(egui::Rounding { nw: 16.0, ne: 16.0, sw: 0.0, se: 0.0 })
                .inner_margin(10.0);

            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let total_width = ui.available_width();
                    let btn_width = total_width / 4.0 - 8.0;

                    let home_btn = egui::Button::new(if screen == Screen::Home { "🏠 Inicio" } else { "Inicio" });
                    if ui.add_sized([btn_width, 36.0], home_btn).clicked() { self.screen = Screen::Home; }

                    let explore_btn = egui::Button::new(if screen == Screen::Explore { "🔍 Explorar" } else { "Explorar" });
                    if ui.add_sized([btn_width, 36.0], explore_btn).clicked() { self.screen = Screen::Explore; }

                    let diary_btn = egui::Button::new(if screen == Screen::Diary { "📖 Diario" } else { "Diario" });
                    if ui.add_sized([btn_width, 36.0], diary_btn).clicked() { self.screen = Screen::Diary; }

                    let profile_btn = egui::Button::new(if screen == Screen::Profile { "👤 Perfil" } else { "Perfil" });
                    if ui.add_sized([btn_width, 36.0], profile_btn).clicked() { self.screen = Screen::Profile; }
                });
            });
        });
    }
}
