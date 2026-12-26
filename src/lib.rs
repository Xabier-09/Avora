use eframe::egui;

const APP_NAME: &str = "AVORA";
const CALLBACK_URI: &str = "avora://auth/callback?code=phase1-test";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let deep_link = read_launch_uri(&app);
    let mut options = eframe::NativeOptions::default();
    options.event_loop_builder = Some(Box::new(move |builder| {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        builder.with_android_app(app);
    }));

    if let Err(error) = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |_| Ok(Box::new(PhaseOneApp::new(deep_link)))),
    ) {
        eprintln!("No se pudo iniciar AVORA: {error}");
    }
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

struct PhaseOneApp {
    tap_count: u32,
    keyboard_text: String,
    deep_link: Result<Option<String>, String>,
}

impl PhaseOneApp {
    fn new(deep_link: Result<Option<String>, String>) -> Self {
        Self {
            tap_count: 0,
            keyboard_text: String::new(),
            deep_link,
        }
    }
}

impl eframe::App for PhaseOneApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::default()
            .fill(egui::Color32::from_rgb(22, 24, 31))
            .inner_margin(24.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(24.0);
                    ui.heading(APP_NAME);
                    ui.label("Prueba técnica Android · egui + eframe");
                    ui.add_space(24.0);

                    let button_width = ui.available_width();
                    if ui
                        .add_sized(
                            [button_width, 56.0],
                            egui::Button::new("Probar interacción táctil"),
                        )
                        .clicked()
                    {
                        self.tap_count = self.tap_count.saturating_add(1);
                    }
                    ui.label(format!("Toques registrados: {}", self.tap_count));
                    ui.add_space(20.0);

                    ui.label("Toca el campo para probar el teclado virtual:");
                    ui.add_sized(
                        [ui.available_width(), 48.0],
                        egui::TextEdit::singleline(&mut self.keyboard_text)
                            .hint_text("Escribe aquí"),
                    );
                    ui.add_space(20.0);

                    ui.label("Apertura del navegador:");
                    ui.hyperlink_to("Abrir example.com", "https://example.com");
                    ui.add_space(20.0);

                    ui.label("Enlace profundo recibido:");
                    match &self.deep_link {
                        Ok(Some(uri)) => {
                            ui.label(uri);
                        }
                        Ok(None) => {
                            ui.label("Sin enlace profundo. Abre avora://auth/callback?code=prueba desde el navegador.");
                        }
                        Err(error) => {
                            ui.colored_label(egui::Color32::LIGHT_RED, error);
                        }
                    }
                    ui.add_space(12.0);
                    ui.hyperlink_to("Abrir callback de prueba", CALLBACK_URI);
                });
            });
    }
}
