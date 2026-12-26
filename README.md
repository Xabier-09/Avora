# AVORA · Fase 1

Prueba técnica para validar egui/eframe sobre Android con `NativeActivity`: renderizado, interacción táctil, teclado virtual, apertura del navegador y recepción de un enlace profundo.

## Requisitos de compilación

- Rust estable y el target `aarch64-linux-android`.
- Android SDK con Platform Tools, Build Tools y Android Platform 35.
- Android NDK instalado y `ANDROID_HOME` apuntando al SDK.
- `cargo-apk` para generar e instalar el APK de prueba.

```powershell
rustup target add aarch64-linux-android
cargo install cargo-apk
$env:ANDROID_HOME = "C:\Android\Sdk"
cargo apk build
```

El APK de prueba se genera para dispositivos Android ARM64 en `target\debug\apk\avora-phase1.apk`.
El APK publicado en GitHub es una compilación optimizada de prueba firmada con una clave persistente; no debe distribuirse como versión de producción.

## Instalar desde GitHub

1. Abre la [página de Releases](https://github.com/Xabier-09/Avora/releases) y descarga `avora-phase1.apk` del release más reciente.
2. Abre el APK descargado desde las notificaciones o desde la carpeta Descargas y confirma la instalación.
3. Si Android lo solicita, permite temporalmente instalar aplicaciones desde el navegador o gestor de archivos que usaste para descargarlo.

La release `v0.1.0-alpha.5` introduce una clave de firma persistente. Si instalaste una versión anterior, desinstálala una última vez antes de instalar esta build: las versiones anteriores se firmaron con claves temporales diferentes y Android no permite cambiar el certificado durante una actualización. A partir de `alpha.5`, las nuevas releases conservarán la misma firma y se podrán instalar como actualización.

## Prueba en un móvil

1. Instala el APK y abre **AVORA**.
2. Pulsa varias veces **Probar interacción táctil** y comprueba que aumenta el contador.
3. Toca el campo de texto, escribe y cierra el teclado virtual.
4. Toca **Abrir example.com** y comprueba que se abre el navegador del sistema.
5. Desde el navegador, abre `avora://auth/callback?code=prueba`. Android debe regresar a AVORA y mostrar la URI recibida.

La prueba usa un código ficticio; no inicia sesión ni se conecta a Supabase.
