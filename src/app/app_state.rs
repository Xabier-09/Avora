use crate::app::navigation::{MainTab, NavigationState, Route};
use crate::data::mock_experience_repository::MockExperienceRepository;
use crate::domain::experience::{
    Category, CostLevel, Difficulty, DismissReason, DurationBucket, FilterState, JournalTab,
    LocationType, PlacePreference, SocialPreference, UserPreferences, VisualSettings,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppEvent {
    StartFromWelcome,
    OpenOnboarding { from_profile: bool },
    OnboardingNext,
    OnboardingBack,
    OnboardingToggleInterest(Category),
    OnboardingSetTime(Option<DurationBucket>),
    OnboardingSetBudget(Option<CostLevel>),
    OnboardingSetPlace(PlacePreference),
    OnboardingSetSocial(SocialPreference),
    FinishOnboarding,
    SkipOnboarding,

    SelectTab(MainTab),
    Back,

    SearchChanged(String),
    ClearSearch,
    CategorySelected(Option<Category>),
    OpenFiltersSheet,
    CloseFiltersSheet,
    FiltersApplied(FilterState),
    FiltersCleared,
    ExploreMicroadventures,

    SurpriseRequested,
    OpenExperience(String),
    ExperienceSaved(String),
    ExperienceStarted(String),
    StepCompleted {
        experience_id: String,
        step_index: usize,
        completed: bool,
    },
    OpenCompletionSheet(String),
    CloseCompletionSheet,
    ExperienceCompleted {
        experience_id: String,
        rating: Option<u8>,
        note: String,
        photo_selected: bool,
    },
    OpenDismissSheet(String),
    CloseDismissSheet,
    ExperienceDismissed {
        experience_id: String,
        reason: DismissReason,
    },
    RestoreDismissed(String),

    SelectJournalTab(JournalTab),
    SetReduceTransparency(bool),
    SetSubtleGlow(bool),
    RetryMockLoad,
    DismissToast,
}

#[derive(Clone, Debug)]
pub struct CompletionDraft {
    pub experience_id: String,
    pub rating: Option<u8>,
    pub note: String,
    pub photo_selected: bool,
}

#[derive(Clone, Debug)]
pub struct ToastMessage {
    pub text: String,
    pub is_success: bool,
    pub shown_at: f64,
}

pub struct AppState {
    pub nav: NavigationState,
    pub repo: MockExperienceRepository,
    pub prefs: UserPreferences,
    pub visual: VisualSettings,
    pub explore_filters: FilterState,
    pub draft_filters: FilterState,
    pub filters_sheet_open: bool,
    pub journal_tab: JournalTab,

    pub featured_id: String,
    pub recent_surprise_ids: Vec<String>,
    pub surprise_counter: usize,
    pub surprise_anim_start: f64,
    pub screen_transition_start: f64,

    pub completion_draft: Option<CompletionDraft>,
    pub dismiss_target_id: Option<String>,
    pub onboarding_return_to_profile: bool,
    pub toast: Option<ToastMessage>,
    pub deep_link: Result<Option<String>, String>,
}

impl AppState {
    pub fn new(deep_link: Result<Option<String>, String>) -> Self {
        let repo = MockExperienceRepository::new();
        let featured_id = repo
            .all()
            .first()
            .map(|e| e.id.clone())
            .unwrap_or_default();

        Self {
            nav: NavigationState::default(),
            repo,
            prefs: UserPreferences::default(),
            visual: VisualSettings::default(),
            explore_filters: FilterState::default(),
            draft_filters: FilterState::default(),
            filters_sheet_open: false,
            journal_tab: JournalTab::InProgress,
            featured_id,
            recent_surprise_ids: Vec::new(),
            surprise_counter: 1,
            surprise_anim_start: -10.0,
            screen_transition_start: -10.0,
            completion_draft: None,
            dismiss_target_id: None,
            onboarding_return_to_profile: false,
            toast: None,
            deep_link,
        }
    }

    pub fn level_and_title(&self) -> (u32, &'static str) {
        let pts = self.repo.total_points();
        match pts {
            0..=39 => (1, "Curioso"),
            40..=99 => (2, "Explorador"),
            100..=179 => (3, "Descubridor"),
            _ => (4, "Pionero"),
        }
    }

    pub fn apply(&mut self, event: AppEvent, now: f64) {
        match event {
            AppEvent::StartFromWelcome => {
                self.onboarding_return_to_profile = false;
                self.nav.push(Route::Onboarding { step: 1 });
                self.screen_transition_start = now;
            }
            AppEvent::OpenOnboarding { from_profile } => {
                self.onboarding_return_to_profile = from_profile;
                self.nav.push(Route::Onboarding { step: 1 });
                self.screen_transition_start = now;
            }
            AppEvent::OnboardingNext => {
                self.nav.replace(Route::Onboarding { step: 2 });
                self.screen_transition_start = now;
            }
            AppEvent::OnboardingBack => {
                self.nav.replace(Route::Onboarding { step: 1 });
                self.screen_transition_start = now;
            }
            AppEvent::OnboardingToggleInterest(cat) => {
                self.prefs.toggle_interest(cat);
            }
            AppEvent::OnboardingSetTime(v) => {
                self.prefs.time_pref = v;
            }
            AppEvent::OnboardingSetBudget(v) => {
                self.prefs.budget_pref = v;
            }
            AppEvent::OnboardingSetPlace(v) => {
                self.prefs.place_pref = v;
            }
            AppEvent::OnboardingSetSocial(v) => {
                self.prefs.social_pref = v;
            }
            AppEvent::FinishOnboarding => {
                self.prefs.onboarding_completed = true;
                self.refresh_featured_from_prefs();
                if self.onboarding_return_to_profile {
                    self.onboarding_return_to_profile = false;
                    self.nav.go_to_tab(MainTab::Profile);
                    self.show_toast("Preferencias actualizadas.", true, now);
                } else {
                    self.nav.go_to_tab(MainTab::Home);
                    self.show_toast("Preferencias guardadas en modo de prueba.", true, now);
                }
                self.screen_transition_start = now;
            }
            AppEvent::SkipOnboarding => {
                self.prefs.onboarding_completed = true;
                if self.onboarding_return_to_profile {
                    self.onboarding_return_to_profile = false;
                    self.nav.go_to_tab(MainTab::Profile);
                } else {
                    self.nav.go_to_tab(MainTab::Home);
                }
                self.screen_transition_start = now;
            }
            AppEvent::SelectTab(tab) => {
                if self.nav.current != Route::Tab(tab) {
                    self.nav.go_to_tab(tab);
                    self.screen_transition_start = now;
                }
            }
            AppEvent::Back => {
                if self.filters_sheet_open {
                    self.filters_sheet_open = false;
                } else if self.completion_draft.is_some() {
                    self.completion_draft = None;
                } else if self.dismiss_target_id.is_some() {
                    self.dismiss_target_id = None;
                } else if self.nav.pop() {
                    self.screen_transition_start = now;
                }
            }
            AppEvent::SearchChanged(q) => {
                self.explore_filters.query = q;
            }
            AppEvent::ClearSearch => {
                self.explore_filters.query.clear();
            }
            AppEvent::CategorySelected(cat) => {
                self.explore_filters.category = cat;
                if !matches!(self.nav.current, Route::Tab(MainTab::Explore)) {
                    self.nav.go_to_tab(MainTab::Explore);
                    self.screen_transition_start = now;
                }
            }
            AppEvent::ExploreMicroadventures => {
                self.explore_filters.only_microadventures = true;
                self.explore_filters.category = None;
                self.nav.go_to_tab(MainTab::Explore);
                self.screen_transition_start = now;
            }
            AppEvent::OpenFiltersSheet => {
                self.draft_filters = self.explore_filters.clone();
                self.filters_sheet_open = true;
            }
            AppEvent::CloseFiltersSheet => {
                self.filters_sheet_open = false;
            }
            AppEvent::FiltersApplied(new_filters) => {
                self.explore_filters = new_filters;
                self.filters_sheet_open = false;
                self.show_toast("Filtros aplicados.", true, now);
            }
            AppEvent::FiltersCleared => {
                self.explore_filters.clear_all();
                self.draft_filters = self.explore_filters.clone();
                self.filters_sheet_open = false;
            }
            AppEvent::SurpriseRequested => {
                self.surprise_counter = self.surprise_counter.wrapping_add(1);
                let seed = self.surprise_counter.wrapping_add((now * 13.0) as usize);
                if let Some(exp) = self.repo.pick_surprise(
                    &self.prefs,
                    Some(self.featured_id.as_str()),
                    &self.recent_surprise_ids,
                    seed,
                ) {
                    let next_id = exp.id.clone();
                    self.recent_surprise_ids.push(self.featured_id.clone());
                    if self.recent_surprise_ids.len() > 4 {
                        self.recent_surprise_ids.remove(0);
                    }
                    self.featured_id = next_id;
                    self.surprise_anim_start = now;
                }
            }
            AppEvent::OpenExperience(id) => {
                self.nav.push(Route::Detail { experience_id: id });
                self.screen_transition_start = now;
            }
            AppEvent::ExperienceSaved(id) => {
                if let Some(saved) = self.repo.toggle_saved(&id) {
                    let msg = if saved {
                        "Guardada en tu Diario."
                    } else {
                        "Retirada de Guardadas."
                    };
                    self.show_toast(msg, saved, now);
                }
            }
            AppEvent::ExperienceStarted(id) => {
                if self.repo.start_experience(&id) {
                    self.nav.push(Route::Active { experience_id: id });
                    self.screen_transition_start = now;
                    self.show_toast("Experiencia iniciada.", true, now);
                }
            }
            AppEvent::StepCompleted {
                experience_id,
                step_index,
                completed,
            } => {
                self.repo
                    .set_step_completed(&experience_id, step_index, completed);
            }
            AppEvent::OpenCompletionSheet(id) => {
                self.completion_draft = Some(CompletionDraft {
                    experience_id: id,
                    rating: Some(4),
                    note: String::new(),
                    photo_selected: false,
                });
            }
            AppEvent::CloseCompletionSheet => {
                self.completion_draft = None;
            }
            AppEvent::ExperienceCompleted {
                experience_id,
                rating,
                note,
                photo_selected,
            } => {
                if self
                    .repo
                    .complete_experience(&experience_id, rating, note, photo_selected)
                {
                    self.completion_draft = None;
                    self.journal_tab = JournalTab::Completed;
                    self.nav.go_to_tab(MainTab::Journal);
                    self.screen_transition_start = now;
                    self.show_toast("Experiencia completada y añadida al Diario.", true, now);
                }
            }
            AppEvent::OpenDismissSheet(id) => {
                self.dismiss_target_id = Some(id);
            }
            AppEvent::CloseDismissSheet => {
                self.dismiss_target_id = None;
            }
            AppEvent::ExperienceDismissed {
                experience_id,
                reason,
            } => {
                if self.repo.dismiss_experience(&experience_id, reason) {
                    self.dismiss_target_id = None;
                    if self.featured_id == experience_id {
                        self.refresh_featured_from_prefs();
                    }
                    self.nav.pop();
                    self.screen_transition_start = now;
                    self.show_toast("Propuesta descartada sin penalización.", false, now);
                }
            }
            AppEvent::RestoreDismissed(id) => {
                if self.repo.restore_dismissed(&id) {
                    self.show_toast("Propuesta disponible de nuevo.", true, now);
                }
            }
            AppEvent::SelectJournalTab(tab) => {
                self.journal_tab = tab;
            }
            AppEvent::SetReduceTransparency(val) => {
                self.visual.reduce_transparency = val;
            }
            AppEvent::SetSubtleGlow(val) => {
                self.visual.show_subtle_glow = val;
            }
            AppEvent::RetryMockLoad => {
                self.repo.reload_fixtures();
                self.show_toast("Datos de prueba recargados.", true, now);
            }
            AppEvent::DismissToast => {
                self.toast = None;
            }
        }
    }

    pub fn active_toast(&self, now: f64) -> Option<&ToastMessage> {
        self.toast
            .as_ref()
            .filter(|t| (now - t.shown_at) < 3.0)
    }

    pub fn toggle_draft_duration(&mut self, value: DurationBucket) {
        self.draft_filters.duration = if self.draft_filters.duration == Some(value) {
            None
        } else {
            Some(value)
        };
    }

    pub fn toggle_draft_difficulty(&mut self, value: Difficulty) {
        self.draft_filters.difficulty = if self.draft_filters.difficulty == Some(value) {
            None
        } else {
            Some(value)
        };
    }

    pub fn toggle_draft_cost(&mut self, value: CostLevel) {
        self.draft_filters.cost = if self.draft_filters.cost == Some(value) {
            None
        } else {
            Some(value)
        };
    }

    pub fn toggle_draft_location(&mut self, value: LocationType) {
        self.draft_filters.location = if self.draft_filters.location == Some(value) {
            None
        } else {
            Some(value)
        };
    }

    fn show_toast(&mut self, text: &str, is_success: bool, now: f64) {
        self.toast = Some(ToastMessage {
            text: text.to_string(),
            is_success,
            shown_at: now,
        });
    }

    fn refresh_featured_from_prefs(&mut self) {
        let recs = self.repo.recommended(&self.prefs, None);
        if let Some(first) = recs.first() {
            self.featured_id = first.id.clone();
        }
    }
}
