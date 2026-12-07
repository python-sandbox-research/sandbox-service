use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::executions::application::dto::execution_view::ExecutionView;
use crate::executions::domain::execution::model::execution::execution_state::ExecutionState;

impl Serialize for ExecutionView {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (status, result) = match &self.state {
            ExecutionState::Queued => ("queued", None),
            ExecutionState::Running => ("running", None),
            ExecutionState::Succeeded(result) => ("succeeded", Some(result)),
            ExecutionState::Failed(result) => ("failed", Some(result)),
        };
        let mut output =
            serializer.serialize_struct("ExecutionView", if result.is_some() { 8 } else { 5 })?;
        output.serialize_field("id", &self.id)?;
        output.serialize_field("language", &self.language)?;
        output.serialize_field("version", &self.version)?;
        // shortcut: the API only records submissions until durable dispatch is added.
        output.serialize_field("mock", &true)?;
        output.serialize_field("status", status)?;
        if let Some(result) = result {
            output.serialize_field("stdout", &result.stdout)?;
            output.serialize_field("stderr", &result.stderr)?;
            output.serialize_field("exit_code", &result.exit_code)?;
        }
        output.end()
    }
}
