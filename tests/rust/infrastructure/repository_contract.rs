use python_sandbox::executions::domain::execution::errors::repository_error::RepositoryError;
use python_sandbox::executions::domain::execution::model::code::common::runtime::Runtime;
use python_sandbox::executions::domain::execution::model::code::common::source_code::SourceCode;
use python_sandbox::executions::domain::execution::model::execution::entity::Execution;
use python_sandbox::executions::domain::execution::model::execution::execution_id::ExecutionId;
use python_sandbox::executions::domain::execution::model::execution::execution_result::ExecutionResult;
use python_sandbox::executions::domain::execution::model::execution::execution_state::ExecutionState;
use python_sandbox::executions::domain::execution::repository::execution_repository::ExecutionRepository;
use python_sandbox::executions::infrastructure::db::repository::in_memory_execution_repository::InMemoryExecutionRepository;
#[tokio::test]
async fn repository_preserves_aggregates_and_rejects_stale_writes() {
    let repository = InMemoryExecutionRepository::default();
    let (first, second) = tokio::join!(
        repository.create(
            SourceCode::new("print(42)".into()).unwrap(),
            Runtime::new("python", "3.15").unwrap(),
        ),
        repository.create(
            SourceCode::new("print(99)".into()).unwrap(),
            Runtime::new("python", "3.15").unwrap(),
        )
    );
    let execution = first.unwrap();
    let second = second.unwrap();
    let id = execution.id();
    assert_ne!(id, second.id());
    assert_eq!(
        repository.find(second.id()).await.unwrap().unwrap().code(),
        second.code()
    );
    for (code, version) in [("print(99)", "3.15"), ("print(42)", "3.14")] {
        let mut altered = Execution::queue(
            id,
            SourceCode::new(code.into()).unwrap(),
            Runtime::new("python", version).unwrap(),
        );
        altered.start().unwrap();
        assert_eq!(
            repository.save(altered, 0).await,
            Err(RepositoryError::Conflict)
        );
    }
    let mut first = repository.find(id).await.unwrap().unwrap();
    let mut second = first.clone();
    first.start().unwrap();
    second.start().unwrap();
    let (a, b) = tokio::join!(repository.save(first, 0), repository.save(second, 0));
    assert!(matches!(
        (a, b),
        (Ok(()), Err(RepositoryError::Conflict)) | (Err(RepositoryError::Conflict), Ok(()))
    ));
    let mut running = repository.find(id).await.unwrap().unwrap();
    assert_eq!(running.state(), &ExecutionState::Running);
    running
        .complete(ExecutionResult {
            stdout: "42\n".into(),
            stderr: String::new(),
            exit_code: 0,
        })
        .unwrap();
    repository.save(running.clone(), 1).await.unwrap();
    assert_eq!(
        repository.save(execution, 0).await,
        Err(RepositoryError::Conflict)
    );
    let saved = repository.find(id).await.unwrap().unwrap();
    assert_eq!(saved.state(), running.state());
    assert_eq!(saved.code().as_str(), "print(42)");
    assert_eq!(saved.runtime(), Runtime::new("python", "3.15").unwrap());
    assert!(
        repository
            .find(ExecutionId::new(999).unwrap())
            .await
            .unwrap()
            .is_none()
    );
}
