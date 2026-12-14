use sandbox_api::executions::domain::execution::errors::domain_error::DomainError;
use sandbox_api::executions::domain::execution::model::code::common::runtime::Runtime;
use sandbox_api::executions::domain::execution::model::code::common::source_code::SourceCode;
use sandbox_api::executions::domain::execution::model::execution::entity::Execution;
use sandbox_api::executions::domain::execution::model::execution::execution_id::ExecutionId;
use sandbox_api::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use sandbox_api::executions::domain::execution::model::execution::execution_state::ExecutionState;
use sandbox_api::executions::domain::execution::model::session::session_id::SessionId;
use sandbox_api::executions::domain::execution::model::session::step_number::StepNumber;
#[test]
fn domain_guards_identity_input_and_execution_transitions() {
    assert!(matches!(
        SourceCode::new(" \n".into()),
        Err(DomainError::EmptyCode)
    ));
    assert_eq!(
        Runtime::new("python", "3.10"),
        Err(DomainError::UnsupportedRuntimeVersion)
    );
    assert!(ExecutionId::new(uuid::Uuid::nil()).is_none());
    assert_eq!(
        SourceCode::new("print(42)".into()).unwrap(),
        SourceCode::new("print(42)".into()).unwrap()
    );
    for exit_code in [0, 7] {
        let code = SourceCode::new("  print(42)\n".into()).unwrap();
        let mut execution = Execution::queue(
            ExecutionId::new(uuid::uuid!("39256133-5c27-81fe-a767-3a4dea90b1e6")).unwrap(),
            SessionId::new("session-1".into()).unwrap(),
            StepNumber::new(1).unwrap(),
            code,
            Runtime::new("python", "3.15").unwrap(),
        );
        let before = execution.clone();
        let result = ExecutionResult {
            stdout: "output".into(),
            stderr: "errors".into(),
            exit_code,
        };
        assert_eq!(execution.code().as_str(), "  print(42)\n");
        assert_eq!(
            execution.complete(result.clone()),
            Err(DomainError::InvalidTransition)
        );
        execution.start().unwrap();
        assert_eq!(execution.state(), &ExecutionState::Running);
        assert_eq!(execution.start(), Err(DomainError::InvalidTransition));
        execution.complete(result.clone()).unwrap();
        assert_eq!(execution.revision(), 2);
        assert_eq!(
            execution, before,
            "entity identity must survive state changes"
        );
        let expected = if exit_code == 0 {
            ExecutionState::Succeeded(result.clone())
        } else {
            ExecutionState::Failed(result.clone())
        };
        assert_eq!(execution.state(), &expected);
        assert_eq!(
            execution.complete(result),
            Err(DomainError::InvalidTransition)
        );
        assert_eq!(execution.state(), &expected);
    }
}
