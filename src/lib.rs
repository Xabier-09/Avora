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
    Home,
    Explore,
    Detail(usize),
    Diary,
    Profile,
}

#[derive(Clone)]
struct Experience {
    id: usize,
    title: String,
    category: String,
    duration: String,
    difficulty: String,
    cost: String,
    description: String,
    completed: bool,
    saved: bool,
}

struct AvoraApp {
    screen: Screen,
    onboarding_completed: bool,
    experiences: Vec<Experience>,
    user_points: u32,
}

impl AvoraApp {
    fn new(_deep_link: Result<Option<String>, String>) -> Self {
        Self {
            screen: Screen::Welcome,
            onboarding_completed: false,
            experiences: vec![
                Experience { id: 0, title: "Fotografía urbana nocturna".to_string(), category: "Creatividad".to_string(), duration: "1h".to_string(), difficulty: "Media".to_string(), cost: "Gratis".to_string(), description: "Explora tu ciudad bajo las luces de neón.".to_string(), completed: false, saved: false },
                Experience { id: 1, title: "Ramen casero exprés".to_string(), category: "Gastronomía".to_string(), duration: "30m".to_string(), difficulty: "Baja".to_string(), cost: "Bajo".to_string(), description: "Un plato delicioso y reconfortante.".to_string(), completed: false, saved: false },
            ],
            user_points: 0,
        }
    }
}

impl eframe::App for AvoraApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            match self.screen {
                Screen::Welcome => self.welcome_ui(ui),
                Screen::Home => self.home_ui(ui),
                Screen::Explore => self.explore_ui(ui),
                Screen::Detail(id) => self.detail_ui(ui, id),
                Screen::Diary => self.diary_ui(ui),
                Screen::Profile => self.profile_ui(ui),
            }
        });
        
        if self.onboarding_completed && self.screen != Screen::Welcome {
            self.bottom_nav_ui(ui);
        }
    }
}

impl AvoraApp {
    fn welcome_ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(100.0);
            ui.heading("AVORA");
            ui.label("Haz sitio a lo inesperado.");
            ui.add_space(50.0);
            if ui.button("Comenzar aventura").clicked() {
                self.onboarding_completed = true;
                self.screen = Screen::Home;
            }
        });
    }

    fn home_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Inicio");
        ui.label(format!("Puntos: {}", self.user_points));
        if ui.button("¡Sorpréndeme!").clicked() {
            self.screen = Screen::Detail(0);
        }
    }

    fn explore_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Explorar");
        for exp in &self.experiences {
            if ui.button(&exp.title).clicked() {
                self.screen = Screen::Detail(exp.id);
            }
        }
    }

    fn detail_ui(&mut self, ui: &mut egui::Ui, id: usize) {
        let exp = &mut self.experiences[id];
        ui.heading(&exp.title);
        ui.label(&exp.description);
        if ui.button(if exp.completed { "Completada" } else { "Marcar como completada" }).clicked() {
            if !exp.completed {
                exp.completed = true;
                self.user_points += 10;
            }
        }
        if ui.button("Volver").clicked() {
            self.screen = Screen::Home;
        }
    }

    fn diary_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Diario");
        for exp in self.experiences.iter().filter(|e| e.completed) {
            ui.label(&exp.title);
        }
    }

    fn profile_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Perfil");
        ui.label("Modo invitado");
    }

    fn bottom_nav_ui(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            ui.horizontal(|ui| {
                if ui.button("Inicio").clicked() { self.screen = Screen::Home; }
                if ui.button("Explorar").clicked() { self.screen = Screen::Explore; }
                if ui.button("Diario").clicked() { self.screen = Screen::Diary; }
                if ui.button("Perfil").clicked() { self.screen = Screen::Profile; }
            });
        });
    }
}
