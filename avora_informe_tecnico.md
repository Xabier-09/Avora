# AVORA
## Informe técnico de desarrollo de la aplicación Android

**Eslogan:** Haz sitio a lo inesperado.  
**Plataforma inicial:** Android.  
**Lenguaje del código propio:** Rust.  
**Interfaz propuesta:** egui + eframe.  
**Backend:** Supabase.  
**Autenticación:** uso sin cuenta y opción de iniciar sesión con Google.

---

## 1. Objetivo del proyecto

AVORA será una aplicación Android para descubrir y probar actividades, habilidades, lugares y experiencias nuevas. Su propósito es ayudar a romper la rutina mediante propuestas aleatorias y recomendaciones adaptadas a los intereses y posibilidades de cada usuario.

La aplicación se desarrollará para Android y se utilizará Rust para escribir su interfaz y su lógica. Supabase proporcionará los servicios de backend, incluida la base de datos y la autenticación. El registro será opcional: se podrá empezar como invitado y, más adelante, iniciar sesión con Google para guardar y sincronizar el progreso.

## 2. Funcionalidades de AVORA

### 2.1 Descubrimiento de experiencias

La función principal será presentar actividades que el usuario pueda probar. Habrá dos formas de descubrirlas:

- **Aleatoria:** el usuario pulsa «Sorpréndeme» y recibe una propuesta inesperada, pero compatible con sus restricciones básicas.
- **Personalizada:** la aplicación utiliza sus intereses, actividades completadas, guardadas y descartadas para recomendar nuevas propuestas.

El sistema deberá combinar recomendaciones relacionadas con los gustos conocidos y otras que permitan explorar categorías diferentes. No debe limitarse a repetir siempre el mismo tipo de actividad.

### 2.2 Categorías

El catálogo podrá organizarse en categorías como:

- Creatividad y arte.
- Gastronomía y cocina.
- Tecnología y aprendizaje.
- Deporte y movimiento.
- Exploración y naturaleza.
- Cultura y conocimiento.
- Vida cotidiana.
- Actividades sociales y compartidas.

Cada experiencia podrá clasificarse también por duración, dificultad, coste aproximado y lugar donde puede realizarse.

### 2.3 Tipos de experiencias

AVORA distinguirá entre:

- **Microaventuras:** actividades breves que se pueden realizar en pocos minutos y requieren poca preparación.
- **Experiencias largas:** actividades que necesitan más tiempo o planificación.

Las microaventuras podrán servir como primer paso hacia actividades más amplias. Por ejemplo, una experiencia breve de fotografía podría llevar a otras sobre composición o edición.

### 2.4 Ficha y seguimiento de una experiencia

Cada propuesta tendrá una ficha con su nombre, descripción, categoría, duración estimada, dificultad, coste aproximado, materiales e instrucciones cuando sean necesarios.

El usuario podrá guardarla, aceptarla, descartarla o marcarla como completada. También podrá registrar una valoración, añadir una nota y guardar una fotografía.

### 2.5 Diario y progreso

El diario recogerá las experiencias realizadas y permitirá consultar el historial. AVORA podrá incluir puntos, niveles, insignias, colecciones y estadísticas para mostrar el progreso. Estos elementos servirán de motivación, pero no deberán obligar a utilizar la aplicación todos los días.

### 2.6 Funciones para fases posteriores

Una vez consolidada la primera versión, podrán estudiarse otras funciones ya contempladas en el concepto:

- Mapa y propuestas de lugares cercanos mediante ubicación opcional.
- Rutas sorpresa.
- Asistente de IA para pedir actividades con lenguaje natural.
- Retos compartidos y funciones sociales.
- Planes o experiencias organizadas por establecimientos.
- Posible versión premium y colaboraciones.

Estas funciones no forman parte del alcance imprescindible de la primera versión.

---

## 3. Tecnología y arquitectura

La arquitectura propuesta se divide en tres partes:

1. **Aplicación Android en Rust:** interfaz, navegación, lógica, recomendaciones, almacenamiento local y comunicación con el backend.
2. **Supabase:** autenticación, PostgreSQL, API de datos y almacenamiento de imágenes.
3. **Servicios de Android:** ejecución de la aplicación, permisos, apertura del navegador, enlaces de retorno y distribución.

### 3.1 Rust y la interfaz

Se propone utilizar **egui** para construir la interfaz y **eframe** como entorno de ejecución. El proyecto egui mantiene un ejemplo Android y documenta que eframe puede compilarse para esta plataforma.

La interfaz se diseñará específicamente para AVORA: pantallas, botones, tarjetas, navegación, formularios y estados de carga. No se utilizarán Flutter, React Native ni una interfaz web.

La integración con Android se hará mediante las bibliotecas de la comunidad Rust para esta plataforma, como `android-activity` y las piezas que utilice eframe. Antes de decidir definitivamente entre `NativeActivity` y `GameActivity`, se hará una prueba técnica con el teclado virtual, la navegación y los enlaces profundos.

**Alcance de “100 % Rust”:** todo el código propio de interfaz y funcionalidad de AVORA se escribirá en Rust. Android requiere además manifiestos, configuración y herramientas de empaquetado; las bibliotecas de plataforma también pueden incluir componentes nativos. Por tanto, el objetivo realista es no escribir lógica ni pantallas propias en Kotlin o Java, no afirmar que absolutamente cada componente del paquete Android está escrito en Rust.

### 3.2 Comunicación con Supabase

La aplicación se comunicará con Supabase mediante HTTPS. La propuesta es encapsular sus APIs en módulos Rust propios, utilizando bibliotecas como `reqwest` para HTTP y `serde`/`serde_json` para procesar JSON.

Así se evita acoplar la aplicación a un SDK comunitario cuya compatibilidad o mantenimiento habría que evaluar. El acceso a datos se organizará en funciones independientes para experiencias, perfiles, preferencias, progreso y almacenamiento.

### 3.3 Almacenamiento local

Se propone utilizar SQLite en el dispositivo para mantener una copia local de los datos necesarios: preferencias, experiencias guardadas, progreso e historial. Esto permitirá que las funciones ya descargadas sigan disponibles cuando no haya conexión.

La aplicación guardará las operaciones pendientes y tratará de sincronizarlas cuando vuelva internet. La sincronización deberá evitar duplicados y no sobrescribir datos sin aplicar reglas de resolución de conflictos.

---

## 4. Supabase y modelo de datos

Supabase será el backend principal. PostgreSQL almacenará el catálogo y los datos de las cuentas. Supabase Auth gestionará las sesiones y Supabase Storage podrá guardar las fotografías del diario.

### 4.1 Tablas principales propuestas

| Tabla | Contenido |
|---|---|
| `profiles` | Datos básicos del perfil asociado a la cuenta. |
| `categories` | Categorías del catálogo. |
| `experiences` | Actividades, descripciones, duración, dificultad, coste e instrucciones. |
| `user_preferences` | Intereses y filtros del usuario. |
| `user_experiences` | Experiencias aceptadas, iniciadas o completadas. |
| `saved_experiences` | Experiencias guardadas para más adelante. |
| `experience_reviews` | Valoraciones y comentarios. |
| `achievements` | Definición de insignias. |
| `user_achievements` | Insignias obtenidas por cada usuario. |
| `user_statistics` | Estadísticas de progreso, cuando convenga almacenarlas. |

Los identificadores de usuario estarán relacionados con los usuarios gestionados por Supabase Auth. Las relaciones concretas, índices y restricciones se definirán al crear las migraciones de la base de datos.

### 4.2 Seguridad de los datos

Se habilitará **Row Level Security (RLS)** en las tablas expuestas. Las políticas limitarán la lectura y modificación de los datos personales al usuario propietario. El catálogo publicado podrá ser consultable sin iniciar sesión, según los permisos definidos.

La aplicación incluirá únicamente la URL del proyecto y la clave publicable de Supabase. Nunca incorporará una clave secreta ni una clave `service_role`, ya que permitirían privilegios que no deben distribuirse dentro de una app móvil.

Las fotografías personales se guardarán en almacenamiento privado y el acceso se controlará mediante las políticas correspondientes.

---

## 5. Acceso sin cuenta y login opcional con Google

### 5.1 Modo invitado

Al abrir AVORA, el usuario podrá continuar sin registrarse. En este modo podrá consultar el catálogo, descubrir actividades, guardar experiencias y registrar su progreso. La información personal del invitado se guardará en el dispositivo.

No se creará una cuenta remota obligatoria para utilizar las funciones principales.

### 5.2 Cuenta con Google

El usuario podrá elegir «Continuar con Google». El acceso servirá para guardar su progreso en Supabase y recuperarlo al cambiar de dispositivo o reinstalar la aplicación.

La integración propuesta utilizará **Supabase Auth con Google OAuth**, abriendo el navegador del sistema y regresando a AVORA mediante un enlace profundo de Android. Se utilizará el flujo PKCE, adecuado para aplicaciones públicas que no pueden guardar un secreto de cliente de forma confidencial.

El flujo general será:

1. El usuario elige iniciar sesión con Google.
2. AVORA inicia el proceso OAuth con Supabase.
3. Se abre el navegador y el usuario elige su cuenta de Google.
4. Tras autorizar, Supabase redirige al enlace registrado para AVORA.
5. Android vuelve a abrir la aplicación.
6. AVORA completa el intercambio del código de autorización y establece la sesión.
7. La aplicación recupera el perfil y los datos remotos.

La configuración requerirá habilitar Google como proveedor en Supabase, configurar las credenciales OAuth en Google Cloud y registrar la URL de retorno permitida. El enlace profundo y el intercambio PKCE deberán probarse en un dispositivo real antes de dar el login por terminado.

No se solicitará acceso a Gmail, Drive ni otros servicios de Google. El login se utilizará para identificar la cuenta y permitir la sincronización.

### 5.3 Pasar de invitado a cuenta

El usuario podrá registrarse después de haber utilizado la aplicación. En ese momento AVORA deberá transferir o combinar con su cuenta los datos locales que se quieran conservar: preferencias, experiencias guardadas, progreso e historial.

La importación se hará con identificadores estables y reglas para evitar duplicados. Si ya hay datos en la cuenta remota, se combinarán de forma controlada en lugar de reemplazarlos sin comprobarlos.

### 5.4 Sesión y cierre de sesión

La sesión se conservará de forma segura para evitar pedir el login cada vez que se abra la aplicación. Los tokens no se escribirán en los registros de diagnóstico. Se estudiará el uso de Android Keystore para proteger el almacenamiento de credenciales.

Cerrar sesión no eliminará los datos que ya estén guardados en la nube. El usuario podrá seguir utilizando AVORA como invitado.

---

## 6. Organización del código Rust

El código se dividirá por responsabilidades para facilitar el mantenimiento:

```text
avora/
├── Cargo.toml
├── Cargo.lock
├── android/
│   └── AndroidManifest.xml
├── assets/
│   ├── images/
│   ├── icons/
│   └── fonts/
├── src/
│   ├── main.rs
│   ├── app/          # Estado general y navegación
│   ├── ui/           # Tema, componentes y pantallas
│   ├── domain/       # Modelos y reglas de negocio
│   ├── data/         # Supabase y almacenamiento local
│   ├── auth/         # Invitado, Google y sesiones
│   ├── recommendations/ # Selección de experiencias
│   ├── sync/         # Sincronización local y remota
│   └── platform/     # Integraciones Android
└── supabase/
    └── migrations/   # Cambios versionados de la base de datos
```

La interfaz no accederá directamente a Supabase. Enviará acciones a la lógica de negocio, que utilizará los repositorios de datos. Las operaciones de red se ejecutarán de forma asíncrona para no bloquear la interfaz.

Las dependencias se mantendrán controladas mediante `Cargo.lock` y se revisarán antes de incorporarlas.

---

## 7. Desarrollo por fases

### Fase 1. Prueba técnica Android

- Crear una aplicación mínima con egui/eframe.
- Compilarla e instalarla en un dispositivo Android.
- Comprobar la interacción táctil y el teclado virtual.
- Probar la apertura del navegador y la recepción de un enlace profundo.

**Resultado:** confirmar que la base técnica es viable antes de construir todas las pantallas.

### Fase 2. Interfaz y navegación

- Crear la identidad visual de AVORA.
- Desarrollar bienvenida y onboarding.
- Crear Inicio, Explorar, detalle de experiencia, Diario y Perfil.
- Conectar los botones y estados principales.

**Resultado:** prototipo navegable con datos de prueba.

### Fase 3. Supabase y datos

- Crear el proyecto Supabase.
- Preparar las tablas y relaciones.
- Configurar RLS.
- Cargar el catálogo inicial.
- Implementar las consultas desde Rust.

**Resultado:** catálogo y datos conectados al backend.

### Fase 4. Modo invitado y almacenamiento local

- Guardar preferencias y progreso en SQLite.
- Permitir aceptar, guardar y completar experiencias.
- Mantener disponibles los datos descargados sin conexión.
- Preparar una cola de operaciones pendientes.

**Resultado:** aplicación utilizable sin crear una cuenta.

### Fase 5. Login con Google y sincronización

- Configurar Google OAuth en Supabase.
- Implementar PKCE y el enlace profundo.
- Guardar y renovar la sesión.
- Importar los datos del invitado a la cuenta.
- Sincronizar cambios con Supabase.

**Resultado:** cuenta opcional con progreso recuperable en otros dispositivos.

### Fase 6. Recomendaciones y progreso

- Implementar filtros por preferencias, duración, coste y dificultad.
- Crear el botón «Sorpréndeme».
- Ajustar las propuestas para evitar repeticiones.
- Añadir diario, valoraciones, puntos e insignias.

**Resultado:** primera versión funcional del concepto completo.

### Fase 7. Funciones posteriores

Una vez validada la primera versión, se podrá estudiar la incorporación de mapas, rutas sorpresa, asistente de IA y funciones sociales.

### Fase 8. Pruebas y publicación

- Probar diferentes dispositivos Android.
- Revisar errores, rendimiento y consumo de recursos.
- Comprobar las políticas de seguridad y el acceso a datos.
- Generar APKs de prueba y el Android App Bundle de publicación.
- Firmar y preparar la distribución en Google Play.

---

## 8. Alcance de la primera versión (MVP)

La primera versión debe centrarse en que el usuario encuentre y complete experiencias nuevas. No es necesario desarrollar desde el principio todas las funciones futuras.

**Incluido en el MVP:**

- Aplicación Android con interfaz en Rust.
- Catálogo de experiencias y categorías.
- Descubrimiento aleatorio.
- Filtros básicos.
- Fichas e instrucciones de actividades.
- Guardar, aceptar y completar experiencias.
- Diario e historial básico.
- Modo invitado con almacenamiento local.
- Supabase como backend.
- Login opcional con Google.
- Sincronización del progreso al iniciar sesión.

**Para fases posteriores:** mapas y rutas, IA generativa, funciones sociales, colaboraciones y posible suscripción premium.

El catálogo inicial se preparará con experiencias variadas y revisadas. Su tamaño definitivo se decidirá durante el desarrollo; no es necesario fijar una cifra antes de comprobar cómo funciona el producto.

---

## 9. Criterios de calidad

Antes de considerar lista una versión, habrá que comprobar:

- Que la aplicación funciona en dispositivos Android reales.
- Que la interfaz responde sin bloquearse durante las peticiones de red.
- Que el modo invitado conserva su información local.
- Que el login de Google regresa correctamente a AVORA.
- Que el usuario puede cerrar sesión y seguir como invitado.
- Que la sincronización no crea duplicados ni pierde el progreso.
- Que RLS impide acceder a los datos privados de otras cuentas.
- Que no hay claves secretas dentro del paquete de la aplicación.
- Que la aplicación se comporta correctamente sin conexión con los datos ya descargados.

---

## 10. Referencias técnicas

- [egui y eframe](https://github.com/emilk/egui): interfaz gráfica y ejemplo Android.
- [android-activity](https://github.com/rust-mobile/android-activity): integración de aplicaciones Rust con Android.
- [Supabase Docs](https://supabase.com/docs): documentación general de Supabase.
- [Google OAuth en Supabase](https://supabase.com/docs/guides/auth/social-login/auth-google): configuración del proveedor Google.
- [Flujo PKCE de Supabase](https://supabase.com/docs/guides/auth/sessions/pkce-flow): autenticación mediante código de autorización.
- [Deep Linking nativo](https://supabase.com/docs/guides/auth/native-mobile-deep-linking): retorno desde el navegador a la aplicación.
- [Claves API de Supabase](https://supabase.com/docs/guides/getting-started/api-keys): uso de claves publicables y secretas.
- [Row Level Security](https://supabase.com/docs/guides/database/postgres/row-level-security): control de acceso a los datos.
- [Android Keystore](https://developer.android.com/privacy-and-security/keystore): protección de credenciales en Android.
- [Sistema de versiones Semantic Versioning 2.0.0](https://semver.org/)

---

## 11. Definición técnica final

AVORA será una aplicación Android cuyo código propio de interfaz y funcionalidad estará escrito en Rust, utilizando egui/eframe como propuesta de interfaz y las integraciones necesarias para ejecutarse en Android. Supabase será el backend, con PostgreSQL, autenticación y almacenamiento. La aplicación ofrecerá un modo invitado con datos locales y permitirá iniciar sesión opcionalmente con Google mediante Supabase Auth y OAuth con PKCE.

La primera versión se centrará en descubrir, guardar y completar experiencias, con catálogo, filtros, diario básico y sincronización de progreso para quienes decidan crear una cuenta.

Por último se usara el sistema de version de semantic versioning 2.0.0

**AVORA: Haz sitio a lo inesperado.**
