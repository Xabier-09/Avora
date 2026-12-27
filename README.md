# AVORA · Fase 2 (Liquid Glass UI)

**Eslogan:** Haz sitio a lo inesperado.

Prototipo Android de AVORA escrito en **Rust** con **egui + eframe** siguiendo la dirección visual **Liquid Glass** adaptada a Android (descrita en [avora_fase_2_interfaz_liquid_glass.md](avora_fase_2_interfaz_liquid_glass.md)).

## Qué incluye esta fase

- **Bienvenida** sin registro obligatorio.
- **Onboarding** en 2 pasos (8 categorías seleccionables + preferencias de tiempo, presupuesto, lugar y compañía) con progreso y opción de saltar.
- **Inicio** con tarjeta principal de descubrimiento, botón destacado **«Sorpréndeme»** sin repeticiones inmediatas, bloque «Para ti», acceso a microaventuras y categorías.
- **Explorar** con búsqueda en vivo, borrado rápido, chips de categorías desplazables y hoja inferior de filtros combinables (duración, dificultad, coste, lugar y microaventuras).
- **Ficha de experiencia** con materiales, pasos, consejos y jerarquía clara de acciones (**Comenzar**, **Guardar**, **No me interesa** con motivo opcional).
- **Experiencia en curso** con progreso de pasos interactivos, soporte para actividades sin pasos y hoja de cierre (valoración, nota y vista previa de foto).
- **Diario** con pestañas **En curso**, **Completadas** y **Guardadas**, además de estados vacíos útiles.
- **Perfil** en modo invitado con nivel, puntos, categorías exploradas, edición de preferencias, opciones de apariencia/legibilidad (**Reducir transparencias**) y espacio reservado para la futura cuenta de Google.
- **Arquitectura modular** (`app`, `domain`, `data`, `ui`) con `MockExperienceRepository` separado de la presentación.

> Esta fase funciona únicamente con datos de prueba en memoria. No incluye conexión real a Supabase, login con Google, SQLite definitivo ni subida de fotos.

## Compilación Android

```powershell
rustup target add aarch64-linux-android
cargo install cargo-apk
$env:ANDROID_HOME = "C:\Android\Sdk"
cargo apk build --release
```

El APK ARM64 de prueba se genera en `target/release/apk/avora-phase2.apk`.

## Releases

Las builds firmadas de prueba se publican automáticamente mediante GitHub Actions al subir una etiqueta `v*` (Semantic Versioning 2.0.0) en la [página de Releases](https://github.com/Xabier-09/Avora/releases).
