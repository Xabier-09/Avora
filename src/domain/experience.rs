#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    CreativityAndArt,
    GastronomyAndCooking,
    TechAndLearning,
    SportAndMovement,
    ExplorationAndNature,
    CultureAndKnowledge,
    DailyLife,
    SocialAndShared,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::CreativityAndArt,
        Category::GastronomyAndCooking,
        Category::TechAndLearning,
        Category::SportAndMovement,
        Category::ExplorationAndNature,
        Category::CultureAndKnowledge,
        Category::DailyLife,
        Category::SocialAndShared,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::CreativityAndArt => "Creatividad y arte",
            Category::GastronomyAndCooking => "Gastronomía y cocina",
            Category::TechAndLearning => "Tecnología y aprendizaje",
            Category::SportAndMovement => "Deporte y movimiento",
            Category::ExplorationAndNature => "Exploración y naturaleza",
            Category::CultureAndKnowledge => "Cultura y conocimiento",
            Category::DailyLife => "Vida cotidiana",
            Category::SocialAndShared => "Actividades sociales y compartidas",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Category::CreativityAndArt => "Creatividad",
            Category::GastronomyAndCooking => "Gastronomía",
            Category::TechAndLearning => "Tecnología",
            Category::SportAndMovement => "Deporte",
            Category::ExplorationAndNature => "Naturaleza",
            Category::CultureAndKnowledge => "Cultura",
            Category::DailyLife => "Cotidiano",
            Category::SocialAndShared => "Social",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DurationBucket {
    Quick,    // <= 20 min
    Medium,   // 25 - 60 min
    Extended, // > 60 min
}

impl DurationBucket {
    pub const ALL: [DurationBucket; 3] = [
        DurationBucket::Quick,
        DurationBucket::Medium,
        DurationBucket::Extended,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DurationBucket::Quick => "Corta (≤ 20 min)",
            DurationBucket::Medium => "Media (25–60 min)",
            DurationBucket::Extended => "Larga (> 1 h)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Easy => "Baja",
            Difficulty::Medium => "Media",
            Difficulty::Hard => "Alta",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostLevel {
    Free,
    Low,
    Moderate,
    High,
}

impl CostLevel {
    pub const ALL: [CostLevel; 4] = [
        CostLevel::Free,
        CostLevel::Low,
        CostLevel::Moderate,
        CostLevel::High,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CostLevel::Free => "Gratis",
            CostLevel::Low => "Bajo",
            CostLevel::Moderate => "Medio",
            CostLevel::High => "Alto",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocationType {
    Home,
    Outdoor,
    Anywhere,
    Venue,
}

impl LocationType {
    pub const ALL: [LocationType; 4] = [
        LocationType::Home,
        LocationType::Outdoor,
        LocationType::Anywhere,
        LocationType::Venue,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LocationType::Home => "Casa",
            LocationType::Outdoor => "Exterior",
            LocationType::Anywhere => "Cualquier lugar",
            LocationType::Venue => "Establecimiento",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialPreference {
    Solo,
    Shared,
    Both,
}

impl SocialPreference {
    pub const ALL: [SocialPreference; 3] = [
        SocialPreference::Solo,
        SocialPreference::Shared,
        SocialPreference::Both,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SocialPreference::Solo => "Individual",
            SocialPreference::Shared => "Compartida",
            SocialPreference::Both => "Indiferente",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacePreference {
    Home,
    Outdoor,
    Both,
}

impl PlacePreference {
    pub const ALL: [PlacePreference; 3] = [
        PlacePreference::Home,
        PlacePreference::Outdoor,
        PlacePreference::Both,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PlacePreference::Home => "En casa",
            PlacePreference::Outdoor => "Fuera",
            PlacePreference::Both => "Ambos",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExperienceKind {
    Microadventure,
    LongExperience,
}

impl ExperienceKind {
    pub fn label(self) -> &'static str {
        match self {
            ExperienceKind::Microadventure => "Microaventura",
            ExperienceKind::LongExperience => "Experiencia larga",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DismissReason {
    NotInterested,
    NoTime,
    TooExpensive,
    NotMyPlace,
}

impl DismissReason {
    pub const ALL: [DismissReason; 4] = [
        DismissReason::NotInterested,
        DismissReason::NoTime,
        DismissReason::TooExpensive,
        DismissReason::NotMyPlace,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DismissReason::NotInterested => "No me atrae ahora",
            DismissReason::NoTime => "No tengo tiempo suficiente",
            DismissReason::TooExpensive => "No encaja en mi presupuesto",
            DismissReason::NotMyPlace => "No puedo hacerlo aquí",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExperienceStatus {
    Available,
    InProgress,
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverPalette {
    IndigoNight,
    WarmAmber,
    CyanGrid,
    CoralPulse,
    ForestMist,
    RoyalPlum,
    SlateCalm,
    VioletSpark,
}

#[derive(Clone, Debug)]
pub struct Experience {
    pub id: String,
    pub title: String,
    pub short_description: String,
    pub description: String,
    pub objective: String,
    pub category: Category,
    pub kind: ExperienceKind,
    pub duration_minutes: u16,
    pub duration_label: String,
    pub difficulty: Difficulty,
    pub cost: Option<CostLevel>,
    pub cost_label: String,
    pub location: LocationType,
    pub is_shared: bool,
    pub materials: Vec<String>,
    pub steps: Vec<String>,
    pub tips: Vec<String>,
    pub dismiss_reasons: Vec<DismissReason>,
    pub cover: CoverPalette,
    pub points: u32,
}

impl Experience {
    pub fn duration_bucket(&self) -> DurationBucket {
        if self.duration_minutes <= 20 {
            DurationBucket::Quick
        } else if self.duration_minutes <= 60 {
            DurationBucket::Medium
        } else {
            DurationBucket::Extended
        }
    }

    pub fn matches_place_pref(&self, pref: PlacePreference) -> bool {
        match pref {
            PlacePreference::Both => true,
            PlacePreference::Home => {
                matches!(self.location, LocationType::Home | LocationType::Anywhere)
            }
            PlacePreference::Outdoor => matches!(
                self.location,
                LocationType::Outdoor | LocationType::Venue | LocationType::Anywhere
            ),
        }
    }

    pub fn matches_social_pref(&self, pref: SocialPreference) -> bool {
        match pref {
            SocialPreference::Both => true,
            SocialPreference::Solo => !self.is_shared,
            SocialPreference::Shared => self.is_shared,
        }
    }
}

#[derive(Clone, Debug)]
pub struct UserExperienceState {
    pub saved: bool,
    pub status: ExperienceStatus,
    pub dismissed_reason: Option<DismissReason>,
    pub step_checks: Vec<bool>,
    pub rating: Option<u8>,
    pub note: String,
    pub photo_placeholder_selected: bool,
    pub last_updated_label: Option<String>,
}

impl UserExperienceState {
    pub fn new(step_count: usize) -> Self {
        Self {
            saved: false,
            status: ExperienceStatus::Available,
            dismissed_reason: None,
            step_checks: vec![false; step_count],
            rating: None,
            note: String::new(),
            photo_placeholder_selected: false,
            last_updated_label: None,
        }
    }

    pub fn completed_steps(&self) -> usize {
        self.step_checks.iter().filter(|&&done| done).count()
    }

    pub fn progress_ratio(&self) -> f32 {
        if self.step_checks.is_empty() {
            if self.status == ExperienceStatus::Completed {
                1.0
            } else {
                0.0
            }
        } else {
            self.completed_steps() as f32 / self.step_checks.len() as f32
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterState {
    pub query: String,
    pub category: Option<Category>,
    pub duration: Option<DurationBucket>,
    pub difficulty: Option<Difficulty>,
    pub cost: Option<CostLevel>,
    pub location: Option<LocationType>,
    pub only_microadventures: bool,
}

impl FilterState {
    pub fn active_sheet_filter_count(&self) -> usize {
        usize::from(self.duration.is_some())
            + usize::from(self.difficulty.is_some())
            + usize::from(self.cost.is_some())
            + usize::from(self.location.is_some())
            + usize::from(self.only_microadventures)
    }

    pub fn has_any_filter(&self) -> bool {
        !self.query.trim().is_empty()
            || self.category.is_some()
            || self.active_sheet_filter_count() > 0
    }

    pub fn clear_sheet_filters(&mut self) {
        self.duration = None;
        self.difficulty = None;
        self.cost = None;
        self.location = None;
        self.only_microadventures = false;
    }

    pub fn clear_all(&mut self) {
        self.query.clear();
        self.category = None;
        self.clear_sheet_filters();
    }
}

#[derive(Clone, Debug)]
pub struct UserPreferences {
    pub interests: Vec<Category>,
    pub time_pref: Option<DurationBucket>,
    pub budget_pref: Option<CostLevel>,
    pub place_pref: PlacePreference,
    pub social_pref: SocialPreference,
    pub onboarding_completed: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            interests: Vec::new(),
            time_pref: None,
            budget_pref: None,
            place_pref: PlacePreference::Both,
            social_pref: SocialPreference::Both,
            onboarding_completed: false,
        }
    }
}

impl UserPreferences {
    pub fn toggle_interest(&mut self, category: Category) {
        if let Some(pos) = self.interests.iter().position(|&c| c == category) {
            self.interests.remove(pos);
        } else {
            self.interests.push(category);
        }
    }

    pub fn has_interest(&self, category: Category) -> bool {
        self.interests.contains(&category)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalTab {
    InProgress,
    Completed,
    Saved,
}

#[derive(Clone, Debug)]
pub struct VisualSettings {
    pub reduce_transparency: bool,
    pub show_subtle_glow: bool,
}

impl Default for VisualSettings {
    fn default() -> Self {
        Self {
            reduce_transparency: false,
            show_subtle_glow: true,
        }
    }
}
