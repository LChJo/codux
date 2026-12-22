use super::*;
use codux_protocol::workspace::*;

impl MachineWorkspace {
    pub(in crate::runtime_state) fn project_action(
        &self,
        op: ProjectAction,
    ) -> Result<Value, String> {
        self.request("projects", PROJECT_APPLY, PROJECT_RESULT, op)
    }

    pub(in crate::runtime_state) fn change_project(
        &self,
        op: ProjectAction,
    ) -> Result<ProjectListSnapshot, String> {
        let result = self.project_action(op)?;
        let snapshot = self.controller()?.machine_request(
            REMOTE_PROJECT_LIST,
            REMOTE_PROJECT_LIST,
            json!({}),
        )?;
        self.controller()?;
        let mut index = self.index.write();
        index.install(&self.identity.host, snapshot)?;
        if let Some(id) = result["projectId"].as_str() {
            index.select(id)?
        }
        Ok(index.list())
    }

    pub(in crate::runtime_state) fn move_project(
        &self,
        project_id: &str,
        up: bool,
    ) -> Result<(), String> {
        let mut project_ids = self
            .index
            .read()
            .projects
            .iter()
            .map(|p| p.id.clone())
            .collect::<Vec<_>>();
        let from = project_ids
            .iter()
            .position(|id| id == project_id)
            .ok_or("Unknown project.")?;
        let to = if up {
            from.saturating_sub(1)
        } else {
            (from + 1).min(project_ids.len() - 1)
        };
        if to != from {
            project_ids.swap(from, to);
            self.change_project(ProjectAction::Reorder { project_ids })?;
        }
        Ok(())
    }
}
