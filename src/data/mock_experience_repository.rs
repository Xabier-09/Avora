use std::collections::HashMap;

use crate::domain::experience::{
    Category, CostLevel, CoverPalette, Difficulty, DismissReason, Experience, ExperienceKind,
    ExperienceStatus, FilterState, JournalTab, LocationType, UserExperienceState, UserPreferences,
};

/// Repositorio en memoria para la fase 2.
///
/// Centraliza el catálogo de prueba y las transiciones de estado para poder
/// sustituirlo en fases posteriores por un repositorio conectado a Supabase y SQLite
/// sin reescribir las pantallas.
pub struct MockExperienceRepository {
    experiences: Vec<Experience>,
    states: HashMap<String, UserExperienceState>,
    simulated_error: Option<String>,
}

impl Default for MockExperienceRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl MockExperienceRepository {
    pub fn new() -> Self {
        let experiences = seed_experiences();
        let mut states = HashMap::new();
        for exp in &experiences {
            states.insert(exp.id.clone(), UserExperienceState::new(exp.steps.len()));
        }

        // Pre-poblar una experiencia guardada para mostrar el Diario desde el inicio,
        // manteniendo "En curso" y "Completadas" vacíos para probar sus estados vacíos.
        if let Some(st) = states.get_mut("ramen-expres") {
            st.saved = true;
            st.last_updated_label = Some("Guardada en datos de prueba".to_string());
        }

        Self {
            experiences,
            states,
            simulated_error: None,
        }
    }

    pub fn last_error(&self) -> Option<&str> {
        self.simulated_error.as_deref()
    }

    pub fn clear_error(&mut self) {
        self.simulated_error = None;
    }

    pub fn reload_fixtures(&mut self) {
        self.simulated_error = None;
        if self.experiences.is_empty() {
            self.experiences = seed_experiences();
            for exp in &self.experiences {
                self.states
                    .entry(exp.id.clone())
                    .or_insert_with(|| UserExperienceState::new(exp.steps.len()));
            }
        }
    }

    pub fn all(&self) -> &[Experience] {
        &self.experiences
    }

    pub fn get_by_id(&self, id: &str) -> Option<&Experience> {
        self.experiences.iter().find(|e| e.id == id)
    }

    pub fn state(&self, id: &str) -> Option<&UserExperienceState> {
        self.states.get(id)
    }

    pub fn state_mut(&mut self, id: &str) -> Option<&mut UserExperienceState> {
        self.states.get_mut(id)
    }

    pub fn search_and_filter(&self, filters: &FilterState) -> Vec<&Experience> {
        let query = filters.query.trim().to_lowercase();
        self.experiences
            .iter()
            .filter(|exp| {
                if !query.is_empty() {
                    let haystack_title = exp.title.to_lowercase();
                    let haystack_desc = exp.description.to_lowercase();
                    let haystack_short = exp.short_description.to_lowercase();
                    let haystack_cat = exp.category.label().to_lowercase();
                    if !haystack_title.contains(&query)
                        && !haystack_desc.contains(&query)
                        && !haystack_short.contains(&query)
                        && !haystack_cat.contains(&query)
                    {
                        return false;
                    }
                }

                if let Some(cat) = filters.category {
                    if exp.category != cat {
                        return false;
                    }
                }

                if let Some(dur) = filters.duration {
                    if exp.duration_bucket() != dur {
                        return false;
                    }
                }

                if let Some(diff) = filters.difficulty {
                    if exp.difficulty != diff {
                        return false;
                    }
                }

                if let Some(cost) = filters.cost {
                    match exp.cost {
                        Some(exp_cost) if exp_cost == cost => {}
                        _ => return false,
                    }
                }

                if let Some(loc) = filters.location {
                    if exp.location != loc {
                        return false;
                    }
                }

                if filters.only_microadventures && exp.kind != ExperienceKind::Microadventure {
                    return false;
                }

                true
            })
            .collect()
    }

    pub fn recommended(&self, prefs: &UserPreferences, exclude_id: Option<&str>) -> Vec<&Experience> {
        let mut scored: Vec<(i32, &Experience)> = self
            .experiences
            .iter()
            .filter(|exp| {
                if Some(exp.id.as_str()) == exclude_id {
                    return false;
                }
                if let Some(st) = self.states.get(&exp.id) {
                    if st.dismissed_reason.is_some() || st.status == ExperienceStatus::Completed {
                        return false;
                    }
                }
                true
            })
            .map(|exp| {
                let mut score = 0i32;
                if prefs.has_interest(exp.category) {
                    score += 4;
                }
                if let Some(time_pref) = prefs.time_pref {
                    if exp.duration_bucket() == time_pref {
                        score += 2;
                    }
                }
                if let Some(budget_pref) = prefs.budget_pref {
                    if let Some(cost) = exp.cost {
                        if cost_rank(cost) <= cost_rank(budget_pref) {
                            score += 2;
                        }
                    }
                }
                if exp.matches_place_pref(prefs.place_pref) {
                    score += 2;
                }
                if exp.matches_social_pref(prefs.social_pref) {
                    score += 1;
                }
                if exp.kind == ExperienceKind::Microadventure {
                    score += 1;
                }
                (score, exp)
            })
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().map(|(_, exp)| exp).collect()
    }

    pub fn microadventures(&self) -> Vec<&Experience> {
        self.experiences
            .iter()
            .filter(|exp| exp.kind == ExperienceKind::Microadventure)
            .collect()
    }

    pub fn pick_surprise(
        &self,
        prefs: &UserPreferences,
        current_id: Option<&str>,
        recent_ids: &[String],
        seed: usize,
    ) -> Option<&Experience> {
        let not_dismissed = |exp: &&Experience| -> bool {
            self.states
                .get(&exp.id)
                .map(|st| st.dismissed_reason.is_none())
                .unwrap_or(true)
        };

        // Prioridad 1: válidas según preferencias, distintas de la actual y no repetidas recientemente.
        let mut pool: Vec<&Experience> = self
            .experiences
            .iter()
            .filter(not_dismissed)
            .filter(|exp| Some(exp.id.as_str()) != current_id)
            .filter(|exp| !recent_ids.contains(&exp.id))
            .filter(|exp| {
                let interest_ok = prefs.interests.is_empty() || prefs.has_interest(exp.category);
                let place_ok = exp.matches_place_pref(prefs.place_pref);
                let social_ok = exp.matches_social_pref(prefs.social_pref);
                let cost_ok = match (prefs.budget_pref, exp.cost) {
                    (Some(max_c), Some(c)) => cost_rank(c) <= cost_rank(max_c),
                    _ => true,
                };
                let time_ok = match prefs.time_pref {
                    Some(t) => exp.duration_bucket() == t || t == crate::domain::experience::DurationBucket::Extended,
                    None => true,
                };
                interest_ok && place_ok && social_ok && cost_ok && time_ok
            })
            .collect();

        // Prioridad 2: cualquiera no descartada y no reciente distinta de la actual.
        if pool.is_empty() {
            pool = self
                .experiences
                .iter()
                .filter(not_dismissed)
                .filter(|exp| Some(exp.id.as_str()) != current_id)
                .filter(|exp| !recent_ids.contains(&exp.id))
                .collect();
        }

        // Prioridad 3: cualquiera distinta de la actual (evita repetir inmediatamente si hay alternativas).
        if pool.is_empty() {
            pool = self
                .experiences
                .iter()
                .filter(not_dismissed)
                .filter(|exp| Some(exp.id.as_str()) != current_id)
                .collect();
        }

        // Prioridad 4: cualquier experiencia del catálogo.
        if pool.is_empty() {
            pool = self.experiences.iter().collect();
        }

        if pool.is_empty() {
            return None;
        }

        Some(pool[seed % pool.len()])
    }

    pub fn journal_items(&self, tab: JournalTab) -> Vec<&Experience> {
        self.experiences
            .iter()
            .filter(|exp| {
                let Some(st) = self.states.get(&exp.id) else {
                    return false;
                };
                match tab {
                    JournalTab::InProgress => st.status == ExperienceStatus::InProgress,
                    JournalTab::Completed => st.status == ExperienceStatus::Completed,
                    JournalTab::Saved => st.saved,
                }
            })
            .collect()
    }

    pub fn toggle_saved(&mut self, id: &str) -> Option<bool> {
        let st = self.states.get_mut(id)?;
        st.saved = !st.saved;
        if st.saved {
            st.dismissed_reason = None;
            st.last_updated_label = Some("Guardada ahora".to_string());
        }
        Some(st.saved)
    }

    pub fn start_experience(&mut self, id: &str) -> bool {
        let Some(exp) = self.experiences.iter().find(|e| e.id == id) else {
            return false;
        };
        let step_len = exp.steps.len();
        let Some(st) = self.states.get_mut(id) else {
            return false;
        };
        st.dismissed_reason = None;
        st.status = ExperienceStatus::InProgress;
        if st.step_checks.len() != step_len {
            st.step_checks = vec![false; step_len];
        }
        st.last_updated_label = Some("En curso".to_string());
        true
    }

    pub fn set_step_completed(&mut self, id: &str, index: usize, done: bool) -> bool {
        let Some(st) = self.states.get_mut(id) else {
            return false;
        };
        if let Some(cell) = st.step_checks.get_mut(index) {
            *cell = done;
            true
        } else {
            false
        }
    }

    pub fn complete_experience(
        &mut self,
        id: &str,
        rating: Option<u8>,
        note: String,
        photo_placeholder_selected: bool,
    ) -> bool {
        let Some(st) = self.states.get_mut(id) else {
            return false;
        };
        st.status = ExperienceStatus::Completed;
        for done in &mut st.step_checks {
            *done = true;
        }
        st.rating = rating;
        st.note = note.trim().to_string();
        st.photo_placeholder_selected = photo_placeholder_selected;
        st.last_updated_label = Some("Completada hoy (prueba)".to_string());
        true
    }

    pub fn dismiss_experience(&mut self, id: &str, reason: DismissReason) -> bool {
        let Some(st) = self.states.get_mut(id) else {
            return false;
        };
        st.dismissed_reason = Some(reason);
        if st.status == ExperienceStatus::InProgress {
            st.status = ExperienceStatus::Available;
        }
        st.last_updated_label = Some("Descartada".to_string());
        true
    }

    pub fn restore_dismissed(&mut self, id: &str) -> bool {
        let Some(st) = self.states.get_mut(id) else {
            return false;
        };
        st.dismissed_reason = None;
        true
    }

    pub fn completed_count(&self) -> usize {
        self.states
            .values()
            .filter(|st| st.status == ExperienceStatus::Completed)
            .count()
    }

    pub fn explored_categories_count(&self) -> usize {
        let mut cats = Vec::new();
        for exp in &self.experiences {
            if let Some(st) = self.states.get(&exp.id) {
                if (st.status == ExperienceStatus::Completed
                    || st.status == ExperienceStatus::InProgress)
                    && !cats.contains(&exp.category)
                {
                    cats.push(exp.category);
                }
            }
        }
        cats.len()
    }

    pub fn total_points(&self) -> u32 {
        self.experiences
            .iter()
            .filter(|exp| {
                self.states
                    .get(&exp.id)
                    .map(|st| st.status == ExperienceStatus::Completed)
                    .unwrap_or(false)
            })
            .map(|exp| exp.points)
            .sum()
    }
}

fn cost_rank(cost: CostLevel) -> u8 {
    match cost {
        CostLevel::Free => 0,
        CostLevel::Low => 1,
        CostLevel::Moderate => 2,
        CostLevel::High => 3,
    }
}

fn seed_experiences() -> Vec<Experience> {
    vec![
        Experience {
            id: "foto-nocturna".to_string(),
            title: "Fotografía urbana de luces".to_string(),
            short_description: "Descubre reflejos y siluetas en tu barrio con el modo noche del móvil.".to_string(),
            description: "Sal sin un destino fijo y busca cómo la luz de farolas, escaparates o el tráfico cambia una calle conocida. Es una forma sencilla de mirar el entorno con otros ojos sin necesitar equipo profesional.".to_string(),
            objective: "Volver con tres fotos distintas que capturen un juego de luces o reflejos.".to_string(),
            category: Category::CreativityAndArt,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 50,
            duration_label: "50 min".to_string(),
            difficulty: Difficulty::Medium,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Outdoor,
            is_shared: false,
            materials: vec![
                "Móvil con cámara o modo noche".to_string(),
                "Opcional: pequeño apoyo o trípode".to_string(),
            ],
            steps: vec![
                "Elige una calle con escaparates, farolas o suelo húmedo.".to_string(),
                "Busca tres encuadres distintos: plano bajo, reflejo y silueta.".to_string(),
                "Estabiliza el móvil al disparar y compara cómo cambia la escena.".to_string(),
                "Guarda tu foto favorita como cierre de la salida.".to_string(),
            ],
            tips: vec![
                "Muévete por zonas bien iluminadas y cómodas.".to_string(),
                "Limpia la lente del móvil antes de empezar para evitar halos.".to_string(),
            ],
            dismiss_reasons: vec![
                DismissReason::NotInterested,
                DismissReason::NoTime,
                DismissReason::NotMyPlace,
            ],
            cover: CoverPalette::IndigoNight,
            points: 30,
        },
        Experience {
            id: "micro-boceto-ciegas".to_string(),
            title: "Boceto a ciegas de 5 minutos".to_string(),
            short_description: "Dibuja un objeto cercano sin levantar el lápiz ni mirar el papel.".to_string(),
            description: "Un ejercicio clásico para soltar la mano y dejar de buscar la perfección. Al dibujar mirando solo el objeto real, prestas más atención a sus líneas y descubres resultados sorprendentes.".to_string(),
            objective: "Completar dos dibujos rápidos priorizando la observación frente al resultado.".to_string(),
            category: Category::CreativityAndArt,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 10,
            duration_label: "10 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Anywhere,
            is_shared: false,
            materials: vec!["Una hoja de papel".to_string(), "Lápiz o bolígrafo".to_string()],
            steps: vec![
                "Elige una taza, planta o zapato frente a ti.".to_string(),
                "Dibuja su contorno sin mirar el papel durante dos minutos.".to_string(),
                "Repite el ejercicio una segunda vez cambiando de objeto.".to_string(),
            ],
            tips: vec!["No busques que quede bonito: el reto es observar.".to_string()],
            dismiss_reasons: vec![DismissReason::NotInterested, DismissReason::NoTime],
            cover: CoverPalette::VioletSpark,
            points: 15,
        },
        Experience {
            id: "ramen-expres".to_string(),
            title: "Ramen casero exprés".to_string(),
            short_description: "Eleva unos fideos rápidos con caldo aromático y huevo de 6 minutos.".to_string(),
            description: "Convierte un plato cotidiano en una comida reconfortante en poco tiempo. Combinando ajo, jengibre, salsa de soja y un toque crujiente puedes crear una versión propia en casa.".to_string(),
            objective: "Preparar un bol equilibrado con caldo sabroso y al menos dos extras frescos.".to_string(),
            category: Category::GastronomyAndCooking,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 20,
            duration_label: "20 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Low),
            cost_label: "Bajo".to_string(),
            location: LocationType::Home,
            is_shared: false,
            materials: vec![
                "Fideos ramen o tallarines finos".to_string(),
                "Caldo de verduras o pollo".to_string(),
                "Ajo, jengibre y salsa de soja".to_string(),
                "1 huevo y cebollino (opcional)".to_string(),
            ],
            steps: vec![
                "Infusiona el caldo 8 minutos con ajo, jengibre y un chorrito de soja.".to_string(),
                "Cuece el huevo 6 minutos exactos y pásalo a agua fría.".to_string(),
                "Cocina los fideos y sírvelos con el huevo partido por la mitad.".to_string(),
            ],
            tips: vec!["Unas semillas de sésamo o unas gotas de limón realzan el aroma.".to_string()],
            dismiss_reasons: vec![
                DismissReason::NotInterested,
                DismissReason::TooExpensive,
                DismissReason::NotMyPlace,
            ],
            cover: CoverPalette::WarmAmber,
            points: 20,
        },
        Experience {
            id: "cata-cafe-tes".to_string(),
            title: "Cata comparada en cafetería".to_string(),
            short_description: "Prueba dos variedades de café o té y anota qué notas percibes.".to_string(),
            description: "Elige una cafetería local tranquila y compara dos orígenes o métodos de infusión distintos. Prestar atención al aroma, la acidez y el dulzor entrena el paladar sin complicaciones.".to_string(),
            objective: "Identificar al menos dos diferencias de sabor o aroma entre ambas tazas.".to_string(),
            category: Category::GastronomyAndCooking,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 45,
            duration_label: "45 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Low),
            cost_label: "Bajo".to_string(),
            location: LocationType::Venue,
            is_shared: true,
            materials: vec!["Ganas de probar un origen nuevo".to_string()],
            steps: vec![
                "Pide recomendación de dos opciones con perfiles diferentes.".to_string(),
                "Huélelas antes del primer sorbo y anota tu primera impresión.".to_string(),
                "Compáralas cuando se templen un poco para apreciar nuevos matices.".to_string(),
            ],
            tips: vec!["Bebe un sorbo de agua entre una muestra y otra.".to_string()],
            dismiss_reasons: vec![
                DismissReason::TooExpensive,
                DismissReason::NoTime,
                DismissReason::NotMyPlace,
            ],
            cover: CoverPalette::WarmAmber,
            points: 25,
        },
        Experience {
            id: "automatizacion-carpeta".to_string(),
            title: "Mini script útil para tu ordenador".to_string(),
            short_description: "Crea un pequeño flujo para ordenar tus descargas en minutos.".to_string(),
            description: "Aprende haciendo: escoge una tarea repetitiva pequeña y resuélvela con un script básico o un atajo. Te llevará poco tiempo y te dejará una herramienta práctica.".to_string(),
            objective: "Dejar funcionando una pequeña automatización en una carpeta de prueba.".to_string(),
            category: Category::TechAndLearning,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 45,
            duration_label: "45 min".to_string(),
            difficulty: Difficulty::Medium,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Home,
            is_shared: false,
            materials: vec!["Ordenador".to_string(), "Editor de texto o terminal".to_string()],
            steps: vec![
                "Crea una carpeta temporal con 5 archivos de distintos tipos.".to_string(),
                "Escribe un script breve que los agrupe por extensión.".to_string(),
                "Ejecútalo en la carpeta de prueba y comprueba el resultado.".to_string(),
            ],
            tips: vec!["Prueba siempre con copias antes de mover archivos importantes.".to_string()],
            dismiss_reasons: vec![DismissReason::NotInterested, DismissReason::NoTime],
            cover: CoverPalette::CyanGrid,
            points: 30,
        },
        Experience {
            id: "micro-atajo-digital".to_string(),
            title: "Descubre tres atajos nuevos".to_string(),
            short_description: "Aprende tres gestos o combinaciones útiles en una app que usas a diario.".to_string(),
            description: "Muchas aplicaciones esconden funciones sencillas que ahorran tiempo y frustración. Dedica unos minutos a explorar una sola herramienta y pon en práctica lo que aprendas.".to_string(),
            objective: "Memorizar tres atajos reales y usarlos hoy al menos una vez.".to_string(),
            category: Category::TechAndLearning,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 10,
            duration_label: "10 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Anywhere,
            is_shared: false,
            materials: vec!["Móvil u ordenador".to_string()],
            steps: vec![
                "Elige una aplicación que uses casi todos los días.".to_string(),
                "Revisa su lista de atajos o trucos básicos.".to_string(),
                "Pon en práctica tres de ellos en una tarea real.".to_string(),
            ],
            tips: Vec::new(),
            dismiss_reasons: vec![DismissReason::NotInterested],
            cover: CoverPalette::CyanGrid,
            points: 15,
        },
        Experience {
            id: "movilidad-15".to_string(),
            title: "Pausa de movilidad articular".to_string(),
            short_description: "Libera cuello, hombros y cadera tras horas de pantalla.".to_string(),
            description: "Una secuencia suave y sin impacto para recuperar sensación de movimiento y energía. No requiere equipamiento especial ni mucha ropa deportiva.".to_string(),
            objective: "Mover las principales articulaciones con respiración tranquila durante 15 minutos.".to_string(),
            category: Category::SportAndMovement,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 15,
            duration_label: "15 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Home,
            is_shared: false,
            materials: vec!["Espacio despejado o esterilla opcional".to_string()],
            steps: vec![
                "Realiza círculos amplios y lentos con cuello y hombros.".to_string(),
                "Haz 8 repeticiones suaves de movilidad de columna.".to_string(),
                "Estira caderas y tobillos respirando despacio.".to_string(),
            ],
            tips: vec!["Detente si notas cualquier molestia aguda; busca fluidez, no fuerza.".to_string()],
            dismiss_reasons: vec![DismissReason::NotInterested, DismissReason::NoTime],
            cover: CoverPalette::CoralPulse,
            points: 15,
        },
        Experience {
            id: "ruta-escaleras-parque".to_string(),
            title: "Paseo activo con reto de ritmo".to_string(),
            short_description: "Combina caminatas rápidas con descansos de observación al aire libre.".to_string(),
            description: "Una salida pensada para activar el cuerpo sin necesitar correr. Alterna tramos cortos a paso ligero con pausas suaves para recuperar el aliento y disfrutar del entorno.".to_string(),
            objective: "Completar tres intervalos de paso ligero al aire libre.".to_string(),
            category: Category::SportAndMovement,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 35,
            duration_label: "35 min".to_string(),
            difficulty: Difficulty::Medium,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Outdoor,
            is_shared: false,
            materials: vec!["Calzado cómodo".to_string(), "Botella de agua".to_string()],
            steps: vec![
                "Calienta caminando 5 minutos a ritmo normal.".to_string(),
                "Realiza 3 tramos de 4 minutos a paso rápido con 2 minutos suaves.".to_string(),
                "Termina con 5 minutos de calma y estiramientos ligeros.".to_string(),
            ],
            tips: vec!["Adapta el ritmo a cómo te sientas hoy.".to_string()],
            dismiss_reasons: vec![DismissReason::NoTime, DismissReason::NotMyPlace],
            cover: CoverPalette::CoralPulse,
            points: 25,
        },
        Experience {
            id: "paseo-sin-mapa".to_string(),
            title: "Paseo de observación sin prisa".to_string(),
            short_description: "Camina por una zona verde fijándote en cinco detalles nuevos.".to_string(),
            description: "Una actividad sencilla sin instrucciones rígidas: sal a caminar sin mirar la pantalla durante un rato, cambia de esquina cuando te apetezca y deja que el entorno marque el ritmo.".to_string(),
            objective: "Desconectar durante media hora y fijarte en algo que nunca habías visto.".to_string(),
            category: Category::ExplorationAndNature,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 35,
            duration_label: "35 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Outdoor,
            is_shared: false,
            materials: Vec::new(),
            // Sin pasos deliberadamente para validar la pantalla de experiencia en curso sin instrucciones.
            steps: Vec::new(),
            tips: vec!["Lleva ropa cómoda y el móvil en silencio si te apetece.".to_string()],
            dismiss_reasons: vec![DismissReason::NoTime, DismissReason::NotMyPlace],
            cover: CoverPalette::ForestMist,
            points: 20,
        },
        Experience {
            id: "micro-cielo".to_string(),
            title: "Cinco minutos mirando el cielo".to_string(),
            short_description: "Identifica formas de nubes, colores o aves desde una ventana o balcón.".to_string(),
            description: "No hace falta ir al monte para conectar con algo más amplio. Hacer una pausa real mirando hacia arriba corta la rutina de pantallas y te devuelve un instante de calma.".to_string(),
            objective: "Parar 5 minutos seguidos observando el cielo sin consultar el móvil.".to_string(),
            category: Category::ExplorationAndNature,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 5,
            duration_label: "5 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Anywhere,
            is_shared: false,
            materials: Vec::new(),
            steps: vec![
                "Asómate a una ventana, terraza o plaza abierta.".to_string(),
                "Observa los colores, nubes y sonidos lejanos durante cinco minutos.".to_string(),
            ],
            tips: vec!["Al atardecer el cambio de tonos suele ser especialmente llamativo.".to_string()],
            dismiss_reasons: vec![DismissReason::NotInterested],
            cover: CoverPalette::ForestMist,
            points: 10,
        },
        Experience {
            id: "sala-desconocida".to_string(),
            title: "Visita una sala que no conozcas".to_string(),
            short_description: "Explora una librería, galería o museo local durante una hora.".to_string(),
            description: "Elige un espacio cultural cercano en el que nunca hayas entrado y recórrelo sin intentar verlo todo. Quédate con una obra, libro o idea que te despierte curiosidad.".to_string(),
            objective: "Descubrir una pieza, autor o tema que antes no conocías.".to_string(),
            category: Category::CultureAndKnowledge,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 75,
            duration_label: "1 h 15 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Low),
            cost_label: "Bajo".to_string(),
            location: LocationType::Venue,
            is_shared: false,
            materials: Vec::new(),
            steps: vec![
                "Busca una sala, librería independiente o exposición cercana.".to_string(),
                "Recorre el espacio con calma y detente en lo que te llame la atención.".to_string(),
                "Anota un nombre o concepto para investigar otro día.".to_string(),
            ],
            tips: vec!["Muchos museos tienen franjas gratuitas durante la semana.".to_string()],
            dismiss_reasons: vec![
                DismissReason::NoTime,
                DismissReason::TooExpensive,
                DismissReason::NotMyPlace,
            ],
            cover: CoverPalette::RoyalPlum,
            points: 35,
        },
        Experience {
            id: "rincon-nuevo".to_string(),
            title: "Cambia un rincón de tu casa".to_string(),
            short_description: "Reorganiza una balda o escritorio para renovar la sensación del espacio.".to_string(),
            description: "Un cambio pequeño en un lugar cotidiano puede aportar aire fresco sin gastar nada. Quita lo que sobra, agrupa por uso y deja un detalle que te resulte agradable.".to_string(),
            objective: "Simplificar y mejorar un único espacio pequeño de tu entorno diario.".to_string(),
            category: Category::DailyLife,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 20,
            duration_label: "20 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Home,
            is_shared: false,
            materials: vec!["Un trapo húmedo".to_string()],
            steps: vec![
                "Vacía por completo la superficie elegida.".to_string(),
                "Límpiala y selecciona solo lo que realmente usas o disfrutas.".to_string(),
                "Vuelve a colocarlo dejando algo de espacio libre.".to_string(),
            ],
            tips: vec!["Empieza por una mesilla o esquina pequeña para acabarlo hoy.".to_string()],
            dismiss_reasons: vec![DismissReason::NotInterested, DismissReason::NoTime],
            cover: CoverPalette::SlateCalm,
            points: 15,
        },
        Experience {
            id: "mensaje-inesperado".to_string(),
            title: "Plan improvisado con alguien".to_string(),
            short_description: "Propón un café, paseo o llamada breve a alguien con quien hace tiempo no hablas.".to_string(),
            description: "Muchas veces esperamos a la ocasión perfecta y perdemos oportunidades sencillas de reconectar. Un mensaje honesto abre la puerta a una conversación distinta.".to_string(),
            objective: "Enviar una invitación sencilla sin presión y compartir un rato.".to_string(),
            category: Category::SocialAndShared,
            kind: ExperienceKind::Microadventure,
            duration_minutes: 15,
            duration_label: "15 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Anywhere,
            is_shared: true,
            materials: vec!["Tu móvil".to_string()],
            steps: vec![
                "Piensa en una persona con la que te apetezca ponerte al día.".to_string(),
                "Escríbele proponiendo un café o una llamada breve.".to_string(),
                "Disfruta de la conversación sin mirar el reloj.".to_string(),
            ],
            tips: vec!["Si no puede hoy, deja la puerta abierta para la próxima semana.".to_string()],
            dismiss_reasons: vec![DismissReason::NotInterested, DismissReason::NoTime],
            cover: CoverPalette::VioletSpark,
            points: 20,
        },
        Experience {
            id: "noche-juegos-mesa".to_string(),
            title: "Tarde de juego o reto en grupo".to_string(),
            short_description: "Organiza una partida rápida de cartas, trivia o dibujo compartido.".to_string(),
            description: "Comparte un rato sin pantallas buscando un juego sencillo que cualquiera entienda en tres minutos. Funciona igual de bien con amigos o en familia.".to_string(),
            objective: "Completar al menos una partida con risas y sin prisas.".to_string(),
            category: Category::SocialAndShared,
            kind: ExperienceKind::LongExperience,
            duration_minutes: 80,
            duration_label: "1 h 20 min".to_string(),
            difficulty: Difficulty::Easy,
            cost: Some(CostLevel::Free),
            cost_label: "Gratis".to_string(),
            location: LocationType::Home,
            is_shared: true,
            materials: vec!["Baraja de cartas, papel y lápiz o un juego de mesa".to_string()],
            steps: vec![
                "Invita a una o más personas y elegid un juego sencillo.".to_string(),
                "Explicad las reglas en menos de cinco minutos.".to_string(),
                "Haced una partida de prueba y luego otra con puntuación.".to_string(),
            ],
            tips: vec!["Algo sencillo para picar hace el ambiente aún más cómodo.".to_string()],
            dismiss_reasons: vec![
                DismissReason::NoTime,
                DismissReason::NotMyPlace,
                DismissReason::NotInterested,
            ],
            cover: CoverPalette::RoyalPlum,
            points: 35,
        },
    ]
}
