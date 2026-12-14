-- Keep the high hex digit above the variant and the remaining 15 below it.
-- The worker migration and the v1 decoder use the same mapping.
ALTER TABLE execution_outbox DROP CONSTRAINT execution_outbox_execution_id_fkey;
ALTER TABLE executions ALTER COLUMN id DROP IDENTITY;
ALTER TABLE executions ALTER COLUMN id TYPE uuid USING
    ('000000000000800' || to_hex(id >> 60) || '8' || right(lpad(to_hex(id), 16, '0'), 15))::uuid;
ALTER TABLE executions ADD CONSTRAINT executions_id_v8
    CHECK (id::text ~ '^.{14}8.{4}[89ab]');

ALTER TABLE execution_outbox ALTER COLUMN execution_id TYPE uuid USING
    ('000000000000800' || to_hex(execution_id >> 60) || '8' || right(lpad(to_hex(execution_id), 16, '0'), 15))::uuid;
ALTER TABLE execution_outbox ADD FOREIGN KEY (execution_id) REFERENCES executions(id);
UPDATE execution_outbox SET payload = payload || jsonb_build_object(
    'execution_id', execution_id, 'message_id', execution_id, 'schema_version', 2
);
