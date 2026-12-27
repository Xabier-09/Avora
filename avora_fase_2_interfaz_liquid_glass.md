# AVORA — Fase 2: interfaz, navegación y experiencia de usuario

**Producto:** AVORA  
**Eslogan:** Haz sitio a lo inesperado.  
**Plataforma:** Android  
**Lenguaje del código propio:** Rust  
**Interfaz:** egui + eframe  
**Dirección visual:** Liquid Glass, adaptada a Android  
**Tipo de entrega:** prototipo navegable con datos de prueba

---

## 1. Objetivo de la fase

La fase 2 consiste en construir la interfaz principal de AVORA y conectar sus pantallas para que el usuario pueda recorrer y probar el flujo completo de la aplicación.

Al terminar esta fase deberá existir un prototipo Android que permita:

- Entrar en AVORA y completar el onboarding.
- Seleccionar intereses y preferencias iniciales.
- Consultar una pantalla de inicio con experiencias de ejemplo.
- Descubrir una propuesta mediante «Sorpréndeme».
- Explorar y filtrar el catálogo de prueba.
- Abrir la ficha de una experiencia.
- Guardarla, comenzarla y marcarla como completada.
- Consultar el diario y el perfil.
- Navegar entre pantallas sin bloqueos ni controles decorativos que no hagan nada.

**El alcance de esta fase es la interfaz y su comportamiento con datos de prueba.** No se implementan todavía la conexión real a Supabase, el login con Google, la sincronización, la base de datos local definitiva, el mapa, la IA ni las funciones sociales. La arquitectura debe dejar preparado el camino para incorporar esas funciones en fases posteriores, pero no simular que ya están implementadas.

## 2. Principios de experiencia de usuario

El diseño y el funcionamiento seguirán estas reglas:

1. **Descubrir debe ser inmediato.** Desde Inicio se debe poder abrir una experiencia o recibir otra al pulsar un único botón.
2. **La interfaz debe ser fácil de entender.** Cada pantalla tendrá una acción principal clara y no mostrará demasiadas opciones a la vez.
3. **El contenido manda.** Las fotografías y las propuestas deben destacar más que los efectos visuales.
4. **Liquid Glass se usa con moderación.** Se reservará principalmente para navegación, controles flotantes y paneles superpuestos. Las tarjetas de contenido serán más opacas para conservar la legibilidad.
5. **La navegación debe ser predecible.** El usuario siempre debe reconocer dónde está y cómo volver.
6. **La aplicación no debe presionar.** No se penaliza descartar una propuesta ni dejar una experiencia para más tarde.
7. **Primero móvil y uso con una mano.** Las acciones frecuentes estarán en zonas fáciles de alcanzar y los controles tendrán tamaño suficiente para tocarse cómodamente.

## 3. Dirección visual: Liquid Glass para AVORA

### 3.1 Qué significa Liquid Glass en este proyecto

AVORA utilizará una estética **inspirada en Liquid Glass**, adaptada a Android y dibujada desde Rust con egui. No se pretende reproducir el material nativo de Apple ni depender de APIs exclusivas de iOS.

La apariencia combinará:

- Superficies translúcidas con un tinte oscuro.
- Bordes finos y claros que sugieran el contorno del cristal.
- Reflejos discretos en la parte superior de los paneles.
- Sombras suaves para separar los elementos del fondo.
- Desenfoque del contenido que queda detrás, solo cuando sea técnicamente viable y aporte claridad.
- Transiciones breves y suaves al abrir paneles, cambiar de pestaña o mostrar una experiencia.

El efecto no debe convertir toda la pantalla en cristal. El fondo y las tarjetas de contenido conservarán suficiente opacidad para que los textos sigan siendo cómodos de leer.

### 3.2 Uso de los materiales

Se definirán tres tratamientos visuales:

**Fondo de aplicación**

- Base oscura azulada, limpia y sin textura ruidosa.
- Degradados ambientales azules y violetas muy suaves en zonas concretas.
- Sin elementos decorativos en movimiento constante.
- El fondo no competirá con los títulos, fotografías o controles.

**Superficies de contenido**

- Tarjetas de experiencia con fondo oscuro casi opaco.
- Separación mediante borde sutil, sombra corta y esquinas redondeadas.
- Las fotografías pueden aportar color y profundidad.
- No se aplicará desenfoque intenso a cada tarjeta.

**Capa funcional de cristal**

- Barra inferior de navegación.
- Botones flotantes importantes, cuando proceda.
- Paneles de filtros, diálogos y hojas inferiores.
- Pequeños controles superpuestos a fotografías.

Esta separación evita el efecto de «cristal sobre cristal» y mantiene una jerarquía clara. La recomendación coincide con las pautas de materiales de Apple: reservar Liquid Glass principalmente para controles y navegación, y evitar aplicarlo a toda la capa de contenido ([guía de materiales](https://developer.apple.com/design/human-interface-guidelines/materials)).

### 3.3 Tratamiento técnico en egui

`egui::Frame` permite definir relleno, borde, radio de esquinas, márgenes y sombra, por lo que servirá para construir las superficies principales del estilo ([documentación de Frame](https://docs.rs/egui/latest/egui/containers/frame/struct.Frame.html)).

Un `Frame` translúcido, por sí solo, **no equivale a un desenfoque real del fondo**. Por eso se plantea este orden:

1. Implementar primero el material visual base con relleno semitransparente, borde, reflejo y sombra.
2. Probar el desenfoque real en un prototipo separado, especialmente en la barra inferior y las hojas de filtros.
3. Evaluar `egui_bg_layer` como posible solución: su documentación describe desenfoque de lo que ya se ha dibujado detrás y muestra una integración mediante el backend Glow ([egui_bg_layer](https://docs.rs/egui_bg_layer/latest/egui_bg_layer/)).
4. Incorporarlo solo si es compatible con las versiones de egui/eframe elegidas, funciona en Android y mantiene una buena tasa de fotogramas.

El desenfoque será una mejora visual, no un requisito del que dependa la navegación. Si reduce demasiado el rendimiento o complica la compilación, se conservará el cristal simulado mediante transparencias y capas.

### 3.4 Paleta inicial

La propuesta inicial será un tema oscuro. Los valores son tokens de diseño orientativos y se ajustarán en el dispositivo real:

| Token | Color orientativo | Uso |
|---|---|---|
| `background` | `#0B1020` | Fondo principal |
| `surface` | `#151D30` | Tarjetas y paneles de contenido |
| `glass_tint` | `#202B43` con transparencia | Barra inferior y paneles flotantes |
| `primary` | `#8B9CFF` | Acción principal y selección |
| `accent` | `#B99BFF` | Acentos secundarios |
| `text_primary` | `#F5F6FC` | Títulos y texto principal |
| `text_secondary` | `#B6BED0` | Descripciones y metadatos |
| `divider` | Blanco con baja opacidad | Separadores |
| `success` | `#72D6AD` | Confirmaciones y estados completados |

Los colores se centralizarán en un módulo de tema Rust. No se escribirán colores arbitrarios en cada pantalla.

### 3.5 Forma, profundidad y movimiento

- Tarjeta principal: radio aproximado de 24 dp.
- Tarjetas secundarias: 18–20 dp.
- Hojas y diálogos: 24–28 dp en las esquinas superiores.
- Botones tipo cápsula: radio completo.
- Bordes: finos y de bajo contraste.
- Sombras: suaves, sin halos excesivos.
- Animaciones de interacción: breves; no deben retrasar la respuesta al toque.
- Transiciones: desvanecimiento o desplazamiento corto, sin movimientos bruscos.

No se usarán reflejos fuertes, brillos permanentes, transparencias que reduzcan la lectura ni animaciones ornamentales continuas.

## 4. Estructura de navegación

La navegación principal tendrá cuatro apartados:

1. **Inicio:** recomendaciones y acceso directo al descubrimiento.
2. **Explorar:** catálogo, búsqueda, categorías y filtros.
3. **Diario:** experiencias en curso y completadas.
4. **Perfil:** progreso y preferencias.

El mapa no se incluirá como sección funcional en esta fase, porque su desarrollo pertenece a una fase posterior.

La navegación inferior será una barra flotante de estilo cristal. Tendrá icono y etiqueta en cada opción. La opción activa se distinguirá mediante un fondo o cápsula de selección y un color de acento; no dependerá únicamente del color del icono.

La barra permanecerá en una posición estable y respetará las zonas seguras del sistema. El contenido desplazable terminará antes de quedar oculto tras ella.

Las pantallas secundarias —detalle de experiencia y experiencia en curso— se abrirán dentro de la navegación principal y ofrecerán una acción de volver claramente visible. El botón Atrás de Android tendrá el mismo comportamiento que la flecha de retorno de la interfaz.

## 5. Pantallas y funcionamiento

### 5.1 Bienvenida

**Objetivo:** presentar AVORA y permitir que el usuario empiece sin registro.

**Composición visual:**

- Logotipo o nombre AVORA en la parte superior o centrada.
- Eslogan «Haz sitio a lo inesperado».
- Texto breve que explique que la aplicación propone actividades para probar cosas nuevas.
- Botón principal: **Empezar**.
- No se exigirá crear una cuenta.

En esta fase el botón llevará al onboarding. El acceso real con Google se añadirá junto con la autenticación en una fase posterior; no se mostrará un botón de Google que aparente funcionar cuando todavía no está conectado.

### 5.2 Onboarding

**Objetivo:** obtener unas preferencias iniciales sin convertir el primer uso en un formulario largo.

El onboarding tendrá dos pasos y una opción para saltarlo:

**Paso 1 — ¿Qué te gustaría descubrir?**

Se mostrarán las categorías acordadas:

- Creatividad y arte.
- Gastronomía y cocina.
- Tecnología y aprendizaje.
- Deporte y movimiento.
- Exploración y naturaleza.
- Cultura y conocimiento.
- Vida cotidiana.
- Actividades sociales y compartidas.

Las categorías se presentarán como tarjetas o chips seleccionables. Se permitirá escoger varias. El estado seleccionado tendrá un borde y fondo de acento claros.

**Paso 2 — ¿Qué tipo de planes te encajan?**

Se recogerán las preferencias ya previstas para las recomendaciones:

- Tiempo disponible aproximado.
- Presupuesto aproximado.
- Preferencia por actividades en casa o fuera.
- Preferencia por actividades individuales o compartidas.

No se solicitarán datos personales. Las preferencias podrán editarse más tarde en Perfil.

**Comportamiento:**

- Indicador sencillo de progreso entre pasos.
- Botón «Continuar».
- Botón «Atrás» en el segundo paso.
- Acción «Saltar» disponible.
- Al finalizar, se guardan las selecciones en el estado de prueba de la aplicación y se abre Inicio.

### 5.3 Inicio

**Objetivo:** que el usuario encuentre rápidamente algo que hacer.

**Orden de contenido recomendado:**

1. Encabezado corto con saludo y una frase de AVORA.
2. Tarjeta principal de descubrimiento.
3. Botón destacado «Sorpréndeme».
4. Bloque «Para ti» con algunas experiencias.
5. Acceso a microaventuras.
6. Acceso a categorías.

**Tarjeta principal:**

- Fotografía horizontal o panorámica.
- Nombre de la experiencia.
- Descripción de una o dos líneas.
- Etiquetas de duración, dificultad y coste.
- Acción «Ver experiencia».

**Botón «Sorpréndeme»:**

- Debe ser una de las acciones más visibles de Inicio.
- Al tocarlo, selecciona una experiencia distinta de la que se está mostrando.
- La selección se hará a partir del catálogo de prueba y de las preferencias disponibles en el prototipo.
- No debe devolver repetidamente la misma actividad mientras existan alternativas válidas.
- Se mostrará una transición corta y se actualizará la tarjeta de propuesta.

En esta fase la aleatoriedad se ejecutará localmente sobre los datos de prueba. No será todavía el motor personalizado definitivo.

### 5.4 Explorar

**Objetivo:** permitir encontrar una actividad concreta sin depender de la recomendación de Inicio.

**Elementos de la pantalla:**

- Título «Explorar».
- Campo de búsqueda.
- Fila desplazable de categorías.
- Botón «Filtros».
- Lista de experiencias.

**Búsqueda:**

- Buscará por nombre y descripción en los datos de prueba.
- La búsqueda se actualizará al escribir o al confirmar, según el comportamiento que resulte más fluido.
- Tendrá una acción visible para borrar el texto.
- Al abrirse el teclado, el campo permanecerá visible y el contenido se reajustará.

**Categorías:**

- Una opción «Todas» seleccionada por defecto.
- Las categorías acordadas como filtros.
- La selección filtrará la lista sin cambiar de pantalla.

**Filtros:**

Se abrirán en una hoja inferior de estilo cristal, con fondo suficientemente opaco para leerlos. Incluirán:

- Duración.
- Dificultad.
- Coste.
- Lugar donde se realiza: casa, exterior, cualquier lugar o establecimiento, cuando ese dato exista en la experiencia.

Acciones de la hoja:

- «Aplicar».
- «Limpiar».
- Cerrar.

Los filtros se combinarán entre sí. Si no hay resultados, se mostrará un estado vacío con una acción para limpiar los filtros.

### 5.5 Ficha de experiencia

**Objetivo:** explicar la actividad y ayudar a decidir si se quiere realizar.

**Composición:**

1. Imagen principal.
2. Flecha para volver.
3. Título de la experiencia.
4. Categoría.
5. Metadatos de duración, dificultad y coste.
6. Descripción.
7. Materiales, si son necesarios.
8. Instrucciones o pasos.
9. Consejos y precauciones, cuando existan.
10. Acciones principales.

**Acciones:**

- **Guardar:** añade o retira la experiencia de la lista guardada. El icono y su estado deben cambiar de forma visible.
- **Comenzar:** cambia el estado de la experiencia y abre la pantalla de actividad en curso.
- **No me interesa:** descarta la propuesta en el estado de prueba y permite registrar el motivo si se ha definido para esa experiencia.

La acción principal será «Comenzar». Guardar será secundaria. No se mostrarán varias llamadas a la acción con el mismo peso visual.

### 5.6 Experiencia en curso

**Objetivo:** acompañar al usuario mientras realiza la actividad.

La pantalla incluirá:

- Nombre de la experiencia.
- Descripción breve del objetivo.
- Duración estimada.
- Lista de pasos, si la actividad tiene instrucciones.
- Indicador de progreso de los pasos.
- Acción para salir y volver más tarde.
- Acción para marcar como completada.

Los pasos podrán marcarse individualmente. Al completarlos, el indicador de progreso se actualizará.

La pantalla no debe inventar instrucciones: mostrará las que estén incluidas en los datos de la experiencia. Si una actividad no necesita pasos, se mostrará su descripción y la acción de finalizar.

Al marcarla como completada, se abrirá un pequeño formulario de cierre con:

- Valoración personal.
- Nota opcional.
- Fotografía opcional como elemento visual del diseño, sin implementar todavía subida real a Storage.

En esta fase la información solo actualizará el estado de prueba en memoria.

### 5.7 Diario

**Objetivo:** mostrar el historial de experiencias del usuario.

Se organizará mediante filtros o pestañas:

- **En curso:** experiencias empezadas que aún no se han completado.
- **Completadas:** experiencias terminadas.
- **Guardadas:** experiencias reservadas para más adelante.

Cada elemento mostrará:

- Imagen pequeña.
- Nombre.
- Categoría.
- Fecha o estado, cuando corresponda.
- Valoración, si ya está completada y tiene una.

Al tocar una experiencia se abrirá su ficha o su vista de progreso según el estado.

**Estados vacíos:** si una lista no contiene elementos, se explicará qué significa y se ofrecerá una acción útil, por ejemplo ir a Explorar.

### 5.8 Perfil

**Objetivo:** reunir el resumen personal y las preferencias.

En esta fase mostrará:

- Nombre o etiqueta de usuario invitado.
- Indicador de modo invitado.
- Experiencias completadas.
- Categorías exploradas.
- Puntos o nivel, si el sistema visual de gamificación ya está representado en el prototipo.
- Acceso a preferencias.
- Acceso a configuración visual básica.

El perfil debe dejar espacio para incorporar en una fase posterior la opción de conectar una cuenta con Google. No debe fingir que existe una sesión real ni mostrar información de cuenta inventada.

## 6. Componentes reutilizables

Los elementos comunes se implementarán una sola vez en `ui/components` y se reutilizarán en las pantallas.

| Componente | Comportamiento |
|---|---|
| Botón principal | Acción prioritaria; estado normal, pulsado y deshabilitado. |
| Botón secundario | Acción complementaria sin competir con la principal. |
| Botón de icono | Acción breve, con etiqueta accesible y área táctil amplia. |
| Tarjeta de experiencia | Imagen, título, descripción corta y metadatos. |
| Chip de categoría | Seleccionable y con estado visual claro. |
| Chip de metadato | Muestra duración, dificultad o coste; no parece un botón si no es interactivo. |
| Barra inferior | Navegación entre Inicio, Explorar, Diario y Perfil. |
| Hoja inferior | Filtros y acciones contextuales, con fondo de cristal. |
| Campo de búsqueda | Texto, foco, borrado y teclado del sistema. |
| Estado vacío | Mensaje claro y acción para continuar. |
| Diálogo | Confirmaciones o avisos que requieren atención. |

Todos los componentes interactivos tendrán estados visibles: normal, pulsado, seleccionado, deshabilitado y, cuando corresponda, cargando o error.

## 7. Reglas de comodidad y accesibilidad

La estética no debe perjudicar el uso diario.

- Objetivo mínimo de área táctil: **48 × 48 dp** para controles interactivos, con separación aproximada de 8 dp cuando sea posible. Es la recomendación publicada por Android para facilitar la interacción táctil ([guía de tamaños táctiles](https://support.google.com/accessibility/android/answer/7101858)).
- No colocar botones pequeños muy juntos.
- No usar solo color para indicar selección, error o finalización; acompañarlo con icono, borde o texto.
- Mantener contraste alto entre texto y superficies translúcidas.
- Texto principal suficientemente grande; las descripciones no deben caer a tamaños diminutos.
- No colocar texto importante sobre fotografías sin una capa de contraste.
- Permitir desplazamiento vertical natural y evitar pantallas con exceso de contenido comprimido.
- Mantener las acciones principales en zonas alcanzables con una mano.
- La barra inferior no debe tapar el contenido ni los botones.
- Los efectos de transparencia deberán poder sustituirse por superficies más opacas si dificultan la lectura.

Como referencia de diseño, se priorizará la legibilidad de los materiales translúcidos y se evitará usar el tratamiento más transparente sobre fondos visualmente cargados. La guía de Liquid Glass recomienda el material regular cuando el fondo puede dificultar la lectura y reservar el tratamiento más claro para contenido multimedia con suficiente contraste ([Apple HIG: Materials](https://developer.apple.com/design/human-interface-guidelines/materials)).

### 7.1 Android: zonas seguras y teclado

La interfaz deberá respetar las barras del sistema, el recorte de cámara y los gestos de navegación. En versiones recientes de Android, el diseño edge-to-edge requiere aplicar correctamente los insets para que los controles no queden debajo de las barras del sistema ([guía Android de insets](https://developer.android.com/develop/ui/compose/system/insets)).

La búsqueda y cualquier campo de texto deberán probarse con el teclado real de Android. El contenido se reajustará cuando aparezca el teclado y el campo activo seguirá visible. Esta integración es un punto de validación importante para egui en Android; no debe darse por resuelta solo porque funcione en escritorio.

## 8. Arquitectura de la fase 2 en Rust

La interfaz utilizará datos de prueba mediante un repositorio simulado. Así se podrá cambiar más adelante la fuente de datos sin reescribir las pantallas.

Estructura sugerida para esta fase:

```text
src/
├── app/
│   ├── app_state.rs
│   └── navigation.rs
├── ui/
│   ├── theme.rs
│   ├── components/
│   │   ├── buttons.rs
│   │   ├── experience_card.rs
│   │   ├── category_chip.rs
│   │   ├── bottom_bar.rs
│   │   └── bottom_sheet.rs
│   └── screens/
│       ├── welcome.rs
│       ├── onboarding.rs
│       ├── home.rs
│       ├── explore.rs
│       ├── experience_detail.rs
│       ├── active_experience.rs
│       ├── journal.rs
│       └── profile.rs
├── domain/
│   └── experience.rs
└── data/
    └── mock_experience_repository.rs
```

### 8.1 Estado de navegación

El estado indicará la pantalla actual y, cuando sea necesario, el identificador de la experiencia abierta. Las pantallas principales conservarán su estado de búsqueda, filtros y desplazamiento al cambiar de pestaña, siempre que resulte sencillo y estable.

### 8.2 Modelo de experiencia de prueba

Cada experiencia de ejemplo contendrá, como mínimo:

- Identificador estable.
- Título.
- Descripción.
- Categoría.
- Duración.
- Dificultad.
- Coste aproximado, si se conoce.
- Tipo de ubicación.
- Materiales, cuando existan.
- Pasos, cuando existan.
- Imagen local o recurso de prueba.

Los datos se cargarán desde fixtures locales o estructuras Rust. No se consultará Supabase en esta fase.

### 8.3 Repositorio simulado

Las pantallas no contendrán listas de experiencias escritas directamente dentro del código de presentación. Solicitarán los datos a un `MockExperienceRepository`.

Este repositorio ofrecerá operaciones de prueba como:

- Obtener experiencias.
- Buscar por texto.
- Filtrar por categoría y metadatos.
- Obtener una experiencia por identificador.
- Cambiar estado a guardada, en curso o completada.
- Recuperar listas para Diario.

Cuando llegue la fase de Supabase, se podrá crear otro repositorio con la misma interfaz y sustituir el simulado.

### 8.4 Estado y eventos

Las acciones de usuario se representarán como eventos claros, por ejemplo:

- `SelectTab`.
- `FinishOnboarding`.
- `SearchChanged`.
- `CategorySelected`.
- `FiltersApplied`.
- `SurpriseRequested`.
- `ExperienceSaved`.
- `ExperienceStarted`.
- `StepCompleted`.
- `ExperienceCompleted`.
- `ExperienceDismissed`.

El estado de la aplicación cambiará como consecuencia de estos eventos. La interfaz se volverá a dibujar con el estado actualizado.

## 9. Estados que deben diseñarse y probarse

No basta con diseñar las pantallas cuando todo va bien. Cada pantalla debe contemplar sus estados básicos.

| Estado | Comportamiento esperado |
|---|---|
| Normal | Muestra contenido y acciones habituales. |
| Sin resultados | Explica que no hay coincidencias y permite limpiar búsqueda o filtros. |
| Lista vacía | Explica qué aparecerá en esa sección y ofrece ir a Explorar. |
| Seleccionado | Destaca la categoría o filtro activo sin depender solo del color. |
| Pulsado | Respuesta visual inmediata al toque. |
| Deshabilitado | Aspecto claramente inactivo y sin aceptar pulsaciones. |
| Confirmación | Informa de que la experiencia se ha guardado, comenzado o completado. |
| Error de datos de prueba | Muestra un mensaje comprensible y una forma de volver a intentarlo. |

No se implementarán en esta fase estados de error reales de servidor porque todavía no hay conexión con Supabase.

## 10. Criterios de aceptación de la fase

La fase 2 se considerará terminada cuando se cumpla lo siguiente:

### Funcionamiento

- [ ] La app abre en Android y permite llegar a Inicio.
- [ ] El onboarding permite seleccionar varias categorías y saltarse el proceso.
- [ ] Las cuatro secciones principales son accesibles desde la barra inferior.
- [ ] «Sorpréndeme» muestra una experiencia distinta cuando hay alternativas.
- [ ] Explorar permite buscar y filtrar datos de prueba.
- [ ] Una tarjeta abre la ficha correcta.
- [ ] Guardar cambia el estado de la experiencia.
- [ ] Comenzar abre la vista de actividad en curso.
- [ ] Los pasos pueden marcarse como realizados.
- [ ] Completar mueve la experiencia al apartado correspondiente del Diario.
- [ ] El perfil muestra el estado de invitado y el progreso de prueba.
- [ ] Atrás vuelve a la pantalla anterior sin perder el contexto de forma inesperada.

### Interfaz

- [ ] El estilo Liquid Glass se aplica principalmente a navegación y elementos flotantes.
- [ ] Las tarjetas de contenido conservan contraste y legibilidad.
- [ ] Ningún control importante queda debajo de las barras del sistema.
- [ ] Los objetivos táctiles principales alcanzan al menos 48 × 48 dp.
- [ ] La barra inferior no tapa el contenido.
- [ ] Las pantallas se ven correctamente en al menos un móvil pequeño y uno de tamaño habitual.
- [ ] La búsqueda se puede utilizar con el teclado Android.
- [ ] Los estados vacíos, seleccionados y pulsados tienen diseño propio.
- [ ] No hay botones visibles que no realicen ninguna acción dentro del prototipo.

### Calidad técnica

- [ ] El código propio de la fase está escrito en Rust.
- [ ] Las pantallas utilizan componentes reutilizables.
- [ ] Los datos de prueba están separados de la presentación.
- [ ] Las operaciones de interfaz no bloquean el hilo de renderizado.
- [ ] No se han introducido claves, credenciales ni conexiones reales a Supabase.

## 11. Fuera del alcance de esta fase

Para mantener la fase enfocada, no se implementarán todavía:

- Supabase real ni PostgreSQL.
- Login de Google ni gestión real de sesiones.
- Sincronización entre dispositivos.
- Persistencia definitiva de invitado mediante SQLite.
- Subida real de fotografías.
- Mapa y geolocalización.
- Asistente de inteligencia artificial.
- Funciones sociales.
- Suscripción o pagos.
- Notificaciones.

La interfaz podrá dejar preparada la estructura para estas funciones, pero no las presentará como terminadas.

## 12. Riesgos y validaciones técnicas

1. **Desenfoque real:** egui permite construir marcos, bordes y sombras, pero el desenfoque del contenido de fondo requiere una solución de renderizado adicional. Se probará de forma aislada y solo se adoptará si es estable en Android.
2. **Teclado Android:** debe verificarse la entrada de texto con el teclado virtual y el reajuste de la pantalla en el dispositivo real.
3. **Accesibilidad:** se probarán contraste, escalado de texto, navegación táctil y compatibilidad con TalkBack. No se asumirá que la accesibilidad de escritorio de egui se comporta igual en Android.
4. **Rendimiento gráfico:** las transparencias, sombras, fotografías y desenfoques se medirán en un dispositivo de gama media. Si hay caídas de rendimiento, se reducirá el número de superficies con efectos.
5. **Densidad y unidades:** las medidas de diseño se definirán en unidades lógicas equivalentes a dp y se validarán en distintas densidades.

## 13. Entrega final de la fase 2

La entrega será un prototipo Android de AVORA, desarrollado en Rust, con una interfaz Liquid Glass adaptada a Android y navegación funcional entre Bienvenida, Onboarding, Inicio, Explorar, Ficha de experiencia, Actividad en curso, Diario y Perfil.

El prototipo utilizará datos de prueba, permitirá recorrer el flujo completo de una experiencia y demostrará la identidad visual y la comodidad de uso antes de conectar Supabase y la autenticación real.

**Resultado esperado:** una versión visualmente convincente y funcional para probar el diseño y los flujos principales de AVORA en un dispositivo Android real.

---

## Referencias técnicas

- [Apple Human Interface Guidelines — Materials](https://developer.apple.com/design/human-interface-guidelines/materials): principios de uso moderado de Liquid Glass, jerarquía y legibilidad.
- [egui — Frame](https://docs.rs/egui/latest/egui/containers/frame/struct.Frame.html): relleno, borde, esquinas, márgenes y sombras.
- [egui_bg_layer](https://docs.rs/egui_bg_layer/latest/egui_bg_layer/): posibilidad técnica de filtrar y desenfocar contenido ya dibujado detrás de un panel.
- [Android — Touch target size](https://support.google.com/accessibility/android/answer/7101858): referencia de 48 × 48 dp y separación de controles.
- [Android — Window insets](https://developer.android.com/develop/ui/compose/system/insets): referencia para respetar barras del sistema, recortes y contenido edge-to-edge.
- [Android — Software keyboard](https://developer.android.com/develop/ui/views/layout/sw-keyboard): referencia sobre el comportamiento del teclado virtual.
