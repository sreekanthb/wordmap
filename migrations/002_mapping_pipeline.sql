PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS source_sense_relations (
    from_sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    to_sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL,
    source TEXT NOT NULL,
    PRIMARY KEY (from_sense_id, to_sense_id, relation_type, source)
);
CREATE INDEX IF NOT EXISTS idx_source_sense_relations_to
    ON source_sense_relations(to_sense_id, relation_type);
CREATE INDEX IF NOT EXISTS idx_source_sense_relations_type
    ON source_sense_relations(relation_type, from_sense_id);

CREATE TABLE IF NOT EXISTS mapping_run_metadata (
    generation_run_id INTEGER PRIMARY KEY REFERENCES generation_runs(id) ON DELETE CASCADE,
    source_version TEXT NOT NULL,
    source_checksum TEXT NOT NULL,
    algorithm_version TEXT NOT NULL,
    code_revision TEXT,
    work_directory TEXT NOT NULL,
    previous_active_run_id INTEGER REFERENCES generation_runs(id) ON DELETE SET NULL,
    activated_at TEXT,
    superseded_at TEXT
);

CREATE TABLE IF NOT EXISTS active_generation_runs (
    slot TEXT PRIMARY KEY,
    generation_run_id INTEGER NOT NULL UNIQUE REFERENCES generation_runs(id) ON DELETE RESTRICT,
    activated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS mapping_jobs (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    job_id TEXT NOT NULL,
    stage TEXT NOT NULL CHECK (stage IN ('category', 'direction', 'applicability', 'ranking')),
    partition_key TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    input_hash TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN (
        'pending', 'exported', 'running', 'succeeded', 'failed', 'quarantined', 'needs_review'
    )),
    attempts INTEGER NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    input_json TEXT NOT NULL,
    output_json TEXT,
    error_text TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (generation_run_id, job_id)
);
CREATE INDEX IF NOT EXISTS idx_mapping_jobs_queue
    ON mapping_jobs(generation_run_id, stage, partition_key, status, job_id);

CREATE TABLE IF NOT EXISTS mapping_candidates (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    candidate_id TEXT NOT NULL,
    partition_key TEXT NOT NULL,
    part_of_speech TEXT NOT NULL,
    candidate_kind TEXT NOT NULL,
    source_root_synset_id INTEGER REFERENCES synsets(id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN (
        'candidate', 'enriched', 'not_comparable', 'insufficient_members', 'needs_review'
    )),
    member_count INTEGER NOT NULL CHECK (member_count >= 0),
    profile_json TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, candidate_id)
);
CREATE INDEX IF NOT EXISTS idx_mapping_candidates_partition
    ON mapping_candidates(generation_run_id, partition_key, status, candidate_id);

CREATE TABLE IF NOT EXISTS mapping_synset_accounting (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    candidate_id TEXT,
    terminal_status TEXT NOT NULL CHECK (terminal_status IN (
        'candidate', 'enriched', 'not_comparable', 'insufficient_members', 'needs_review'
    )),
    reason TEXT,
    PRIMARY KEY (generation_run_id, synset_id),
    FOREIGN KEY (generation_run_id, candidate_id)
        REFERENCES mapping_candidates(generation_run_id, candidate_id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_mapping_synset_accounting_status
    ON mapping_synset_accounting(generation_run_id, terminal_status);

CREATE TABLE IF NOT EXISTS generated_categories (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    slug TEXT NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    confidence REAL,
    provenance_json TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, slug)
);

CREATE TABLE IF NOT EXISTS generated_category_roots (
    generation_run_id INTEGER NOT NULL,
    category_slug TEXT NOT NULL,
    source_category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
    PRIMARY KEY (generation_run_id, category_slug, source_category_id),
    FOREIGN KEY (generation_run_id, category_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_generated_category_roots_source
    ON generated_category_roots(generation_run_id, source_category_id);

CREATE TABLE IF NOT EXISTS generated_category_candidates (
    generation_run_id INTEGER NOT NULL,
    category_slug TEXT NOT NULL,
    candidate_id TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, category_slug, candidate_id),
    FOREIGN KEY (generation_run_id, category_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE,
    FOREIGN KEY (generation_run_id, candidate_id)
        REFERENCES mapping_candidates(generation_run_id, candidate_id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS generated_category_edges (
    generation_run_id INTEGER NOT NULL,
    parent_slug TEXT NOT NULL,
    child_slug TEXT NOT NULL,
    is_primary INTEGER NOT NULL DEFAULT 1 CHECK (is_primary IN (0, 1)),
    PRIMARY KEY (generation_run_id, parent_slug, child_slug),
    FOREIGN KEY (generation_run_id, parent_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE,
    FOREIGN KEY (generation_run_id, child_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE,
    CHECK (parent_slug <> child_slug)
);

CREATE TABLE IF NOT EXISTS generated_category_base_parents (
    generation_run_id INTEGER NOT NULL,
    child_slug TEXT NOT NULL,
    parent_category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    is_primary INTEGER NOT NULL DEFAULT 1 CHECK (is_primary IN (0, 1)),
    PRIMARY KEY (generation_run_id, child_slug, parent_category_id),
    FOREIGN KEY (generation_run_id, child_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS generated_directions (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    slug TEXT NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('ordered', 'bipolar', 'typed')),
    low_label TEXT,
    high_label TEXT,
    description TEXT,
    confidence REAL,
    provenance_json TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, slug)
);

CREATE TABLE IF NOT EXISTS mapping_direction_proposals (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    category_slug TEXT NOT NULL,
    slug TEXT NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('ordered', 'bipolar', 'typed')),
    low_label TEXT,
    high_label TEXT,
    description TEXT,
    inherit_to_children INTEGER NOT NULL CHECK (inherit_to_children IN (0, 1)),
    priority INTEGER NOT NULL DEFAULT 0,
    confidence REAL,
    status TEXT NOT NULL CHECK (status IN ('pending', 'approved', 'rejected')),
    provenance_json TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, category_slug, slug),
    FOREIGN KEY (generation_run_id, category_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS generated_category_directions (
    generation_run_id INTEGER NOT NULL,
    category_slug TEXT NOT NULL,
    direction_slug TEXT NOT NULL,
    inherit_to_children INTEGER NOT NULL DEFAULT 1 CHECK (inherit_to_children IN (0, 1)),
    priority INTEGER NOT NULL DEFAULT 0,
    confidence REAL,
    PRIMARY KEY (generation_run_id, category_slug, direction_slug),
    FOREIGN KEY (generation_run_id, category_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE,
    FOREIGN KEY (generation_run_id, direction_slug)
        REFERENCES generated_directions(generation_run_id, slug) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS mapping_direction_participants (
    generation_run_id INTEGER NOT NULL,
    category_slug TEXT NOT NULL,
    direction_slug TEXT NOT NULL,
    synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN ('included', 'excluded', 'needs_review')),
    reason TEXT,
    confidence REAL,
    PRIMARY KEY (generation_run_id, category_slug, direction_slug, synset_id),
    FOREIGN KEY (generation_run_id, category_slug, direction_slug)
        REFERENCES generated_category_directions(
            generation_run_id, category_slug, direction_slug
        ) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS mapping_rank_constraints (
    generation_run_id INTEGER NOT NULL,
    category_slug TEXT NOT NULL,
    direction_slug TEXT NOT NULL,
    lower_synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    higher_synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    job_id TEXT NOT NULL,
    PRIMARY KEY (
        generation_run_id, category_slug, direction_slug,
        lower_synset_id, higher_synset_id
    ),
    FOREIGN KEY (generation_run_id, category_slug, direction_slug)
        REFERENCES generated_category_directions(
            generation_run_id, category_slug, direction_slug
        ) ON DELETE CASCADE,
    CHECK (lower_synset_id <> higher_synset_id)
);

CREATE TABLE IF NOT EXISTS mapping_rank_ties (
    generation_run_id INTEGER NOT NULL,
    category_slug TEXT NOT NULL,
    direction_slug TEXT NOT NULL,
    left_synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    right_synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    job_id TEXT NOT NULL,
    PRIMARY KEY (
        generation_run_id, category_slug, direction_slug,
        left_synset_id, right_synset_id
    ),
    FOREIGN KEY (generation_run_id, category_slug, direction_slug)
        REFERENCES generated_category_directions(
            generation_run_id, category_slug, direction_slug
        ) ON DELETE CASCADE,
    CHECK (left_synset_id < right_synset_id)
);

CREATE TABLE IF NOT EXISTS generated_rankings (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    ranking_id TEXT NOT NULL,
    category_slug TEXT NOT NULL,
    direction_slug TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, ranking_id),
    FOREIGN KEY (generation_run_id, category_slug)
        REFERENCES generated_categories(generation_run_id, slug) ON DELETE CASCADE,
    FOREIGN KEY (generation_run_id, direction_slug)
        REFERENCES generated_directions(generation_run_id, slug) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS generated_ranking_members (
    generation_run_id INTEGER NOT NULL,
    ranking_id TEXT NOT NULL,
    sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    rank_group INTEGER NOT NULL,
    confidence REAL,
    PRIMARY KEY (generation_run_id, ranking_id, sense_id),
    FOREIGN KEY (generation_run_id, ranking_id)
        REFERENCES generated_rankings(generation_run_id, ranking_id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_generated_ranking_members_sense
    ON generated_ranking_members(generation_run_id, sense_id, ranking_id);

CREATE TABLE IF NOT EXISTS generated_semantic_relations (
    generation_run_id INTEGER NOT NULL REFERENCES generation_runs(id) ON DELETE CASCADE,
    from_sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    to_sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL,
    confidence REAL,
    provenance_json TEXT NOT NULL,
    PRIMARY KEY (generation_run_id, from_sense_id, to_sense_id, relation_type)
);

INSERT OR IGNORE INTO schema_migrations(version) VALUES (2);
