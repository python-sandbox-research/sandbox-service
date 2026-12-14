CREATE TABLE session_steps (
    session_id varchar(128) PRIMARY KEY,
    last_step bigint NOT NULL CHECK (last_step > 0)
);

CREATE TABLE executions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id varchar(128) NOT NULL REFERENCES session_steps(session_id),
    step_number bigint NOT NULL CHECK (step_number > 0),
    code text NOT NULL CHECK (length(code) > 0),
    language text NOT NULL,
    version text NOT NULL,
    status text NOT NULL,
    stdout text,
    stderr text,
    exit_code integer,
    revision bigint NOT NULL,
    UNIQUE (session_id, step_number),
    CHECK (
        (status = 'queued' AND revision = 0 AND stdout IS NULL AND stderr IS NULL AND exit_code IS NULL)
        OR (status = 'running' AND revision = 1 AND stdout IS NULL AND stderr IS NULL AND exit_code IS NULL)
        OR (status = 'succeeded' AND revision = 2 AND stdout IS NOT NULL AND stderr IS NOT NULL AND exit_code IS NOT NULL AND exit_code = 0)
        OR (status = 'failed' AND revision = 2 AND stdout IS NOT NULL AND stderr IS NOT NULL AND exit_code IS NOT NULL AND exit_code <> 0)
    )
);

CREATE TABLE execution_outbox (
    execution_id bigint PRIMARY KEY REFERENCES executions(id),
    session_id varchar(128) NOT NULL,
    step_number bigint NOT NULL,
    payload jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (session_id, step_number),
    FOREIGN KEY (session_id, step_number) REFERENCES executions(session_id, step_number)
);
