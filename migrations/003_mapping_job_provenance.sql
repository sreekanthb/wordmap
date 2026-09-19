PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS mapping_job_provenance (
    generation_run_id INTEGER NOT NULL,
    job_id TEXT NOT NULL,
    model TEXT NOT NULL,
    provider TEXT NOT NULL,
    source_run_id INTEGER,
    source_job_id TEXT,
    external_batch_id TEXT,
    prompt_version TEXT NOT NULL,
    recorded_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (generation_run_id, job_id),
    FOREIGN KEY (generation_run_id, job_id)
        REFERENCES mapping_jobs(generation_run_id, job_id) ON DELETE CASCADE
);

INSERT OR IGNORE INTO mapping_job_provenance
    (generation_run_id, job_id, model, provider, prompt_version)
SELECT job.generation_run_id, job.job_id, run.model,
       CASE WHEN run.model = 'codex-runtime-selected' THEN 'codex-runtime'
            ELSE 'legacy-run-manifest' END,
       run.prompt_version
FROM mapping_jobs job
JOIN generation_runs run ON run.id = job.generation_run_id
WHERE job.status IN ('succeeded', 'needs_review')
  AND job.output_json IS NOT NULL;

INSERT OR IGNORE INTO schema_migrations(version) VALUES (3);
