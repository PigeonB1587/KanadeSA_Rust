//! Projects.

use super::*;

impl BoothUi {
    pub fn set_project_font(&mut self, font: Font) {
        self.project_font = Some(font);
    }
    pub fn select_project_ratio(&mut self, booth: &Booth) {
        if let Some(project) = &booth.project {
            self.ratio = RATIOS
                .iter()
                .position(|(name, _, _)| *name == project.canvas_ratio)
                .unwrap_or(0);
        }
        self.actor_drag = None;
        self.slider = None;
        self.slider_start = None;
        self.content_tap = None;
        self.scroll_drag.cancel();
        self.scroll = 0.0;
    }
    pub fn open_projects(&mut self) {
        self.projects.open();
    }
    pub(super) fn save_project(&mut self, booth: &mut Booth) -> bool {
        if booth.project.is_none() {
            self.projects.open();
            return false;
        }
        let result = booth.save_project(RATIOS[self.ratio].0);
        crate::gui::layout::begin();
        let success = self
            .result(result, "Project saved · overview updated")
            .is_some();
        if success {
            self.projects.refresh();
        }
        success
    }
    pub(super) fn project_action(
        &mut self,
        booth: &mut Booth,
        action: crate::gui::projects::Action,
        save_first: bool,
    ) {
        if save_first && !self.save_project(booth) {
            return;
        }
        let switched = matches!(
            &action,
            crate::gui::projects::Action::Create(_)
                | crate::gui::projects::Action::Open(_)
                | crate::gui::projects::Action::Import(_)
        );
        let result = match action {
            crate::gui::projects::Action::Create(name) => booth.create_project(&name),
            crate::gui::projects::Action::Open(id) => booth.open_project(&id),
            crate::gui::projects::Action::Rename(name) => booth.rename_project(&name),
            crate::gui::projects::Action::Import(path) => {
                booth.import_project(std::path::Path::new(&path))
            }
            crate::gui::projects::Action::Export(path) => {
                let result =
                    booth.export_project(std::path::Path::new(&path), RATIOS[self.ratio].0);
                crate::gui::layout::begin();
                match result {
                    Ok(path) => {
                        notifications::success(format!("Project exported: {}", path.display()));
                        self.projects.finished(false);
                    }
                    Err(error) => {
                        notifications::error(error);
                        self.projects.refresh();
                    }
                }
                return;
            }
        };
        crate::gui::layout::begin();
        if self
            .result(
                result,
                if switched {
                    "Project ready"
                } else {
                    "Project renamed"
                },
            )
            .is_some()
        {
            if switched {
                self.select_project_ratio(booth);
            }
            self.projects.finished(switched);
        }
    }
}
