#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainTab {
    Home,
    Explore,
    Journal,
    Profile,
}

impl MainTab {
    pub const ALL: [MainTab; 4] = [
        MainTab::Home,
        MainTab::Explore,
        MainTab::Journal,
        MainTab::Profile,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MainTab::Home => "Inicio",
            MainTab::Explore => "Explorar",
            MainTab::Journal => "Diario",
            MainTab::Profile => "Perfil",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Welcome,
    Onboarding { step: u8 },
    Tab(MainTab),
    Detail { experience_id: String },
    Active { experience_id: String },
}

#[derive(Clone, Debug)]
pub struct NavigationState {
    pub current: Route,
    pub active_tab: MainTab,
    pub back_stack: Vec<Route>,
}

impl Default for NavigationState {
    fn default() -> Self {
        Self {
            current: Route::Welcome,
            active_tab: MainTab::Home,
            back_stack: Vec::new(),
        }
    }
}

impl NavigationState {
    pub fn go_to_tab(&mut self, tab: MainTab) {
        self.active_tab = tab;
        self.current = Route::Tab(tab);
        self.back_stack.clear();
    }

    pub fn push(&mut self, route: Route) {
        if self.current != route {
            self.back_stack.push(self.current.clone());
            if let Route::Tab(tab) = route {
                self.active_tab = tab;
            }
            self.current = route;
        }
    }

    pub fn replace(&mut self, route: Route) {
        if let Route::Tab(tab) = route {
            self.active_tab = tab;
        }
        self.current = route;
    }

    pub fn pop(&mut self) -> bool {
        if let Some(prev) = self.back_stack.pop() {
            if let Route::Tab(tab) = prev {
                self.active_tab = tab;
            }
            self.current = prev;
            true
        } else if !matches!(self.current, Route::Welcome | Route::Tab(MainTab::Home)) {
            self.current = Route::Tab(MainTab::Home);
            self.active_tab = MainTab::Home;
            true
        } else {
            false
        }
    }

    pub fn shows_bottom_bar(&self) -> bool {
        matches!(self.current, Route::Tab(_))
    }
}
