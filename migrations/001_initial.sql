PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS words (
    id INTEGER PRIMARY KEY,
    lemma TEXT NOT NULL,
    normalized_lemma TEXT NOT NULL,
    language TEXT NOT NULL DEFAULT 'en',
    UNIQUE (normalized_lemma, language)
);
CREATE INDEX IF NOT EXISTS idx_words_normalized_lemma ON words(normalized_lemma);

CREATE TABLE IF NOT EXISTS senses (
    id INTEGER PRIMARY KEY,
    source TEXT NOT NULL,
    source_sense_id TEXT NOT NULL UNIQUE,
    word_id INTEGER NOT NULL REFERENCES words(id) ON DELETE CASCADE,
    part_of_speech TEXT,
    source_synset_id TEXT,
    short_gloss TEXT NOT NULL,
    full_gloss TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_senses_word_id ON senses(word_id, sort_order);
CREATE INDEX IF NOT EXISTS idx_senses_source_synset_id ON senses(source_synset_id);

CREATE TABLE IF NOT EXISTS synsets (
    id INTEGER PRIMARY KEY,
    source_synset_id TEXT NOT NULL UNIQUE,
    part_of_speech TEXT,
    lexname TEXT,
    definition TEXT
);

CREATE TABLE IF NOT EXISTS sense_synsets (
    sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    PRIMARY KEY (sense_id, synset_id)
);

CREATE TABLE IF NOT EXISTS source_relations (
    id INTEGER PRIMARY KEY,
    from_synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    to_synset_id INTEGER NOT NULL REFERENCES synsets(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL,
    source TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_source_relations_unique
    ON source_relations(from_synset_id, to_synset_id, relation_type, source);

CREATE TABLE IF NOT EXISTS categories (
    id INTEGER PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT
);

CREATE TABLE IF NOT EXISTS category_edges (
    parent_category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    child_category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL DEFAULT 'is-a',
    is_primary INTEGER NOT NULL DEFAULT 1 CHECK (is_primary IN (0, 1)),
    PRIMARY KEY (parent_category_id, child_category_id),
    CHECK (parent_category_id <> child_category_id)
);
CREATE INDEX IF NOT EXISTS idx_category_edges_child ON category_edges(child_category_id);

CREATE TABLE IF NOT EXISTS generation_runs (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL,
    model TEXT NOT NULL,
    prompt_version TEXT NOT NULL,
    started_at TEXT NOT NULL,
    completed_at TEXT,
    status TEXT NOT NULL,
    metadata_json TEXT
);

CREATE TABLE IF NOT EXISTS sense_categories (
    sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    assignment_type TEXT NOT NULL,
    confidence REAL,
    generation_run_id INTEGER REFERENCES generation_runs(id) ON DELETE SET NULL,
    is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
    PRIMARY KEY (sense_id, category_id)
);
CREATE INDEX IF NOT EXISTS idx_sense_categories_category ON sense_categories(category_id);

CREATE TABLE IF NOT EXISTS directions (
    id INTEGER PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('ordered', 'bipolar', 'typed')),
    low_label TEXT,
    high_label TEXT,
    description TEXT
);

CREATE TABLE IF NOT EXISTS category_directions (
    category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    direction_id INTEGER NOT NULL REFERENCES directions(id) ON DELETE CASCADE,
    inherit_to_children INTEGER NOT NULL DEFAULT 1 CHECK (inherit_to_children IN (0, 1)),
    priority INTEGER NOT NULL DEFAULT 0,
    confidence REAL,
    generation_run_id INTEGER REFERENCES generation_runs(id) ON DELETE SET NULL,
    PRIMARY KEY (category_id, direction_id)
);
CREATE INDEX IF NOT EXISTS idx_category_directions_direction ON category_directions(direction_id);

CREATE TABLE IF NOT EXISTS direction_rankings (
    id INTEGER PRIMARY KEY,
    category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    direction_id INTEGER NOT NULL REFERENCES directions(id) ON DELETE CASCADE,
    generation_run_id INTEGER REFERENCES generation_runs(id) ON DELETE SET NULL,
    UNIQUE (category_id, direction_id, generation_run_id)
);
CREATE INDEX IF NOT EXISTS idx_rankings_direction_category ON direction_rankings(direction_id, category_id);

CREATE TABLE IF NOT EXISTS direction_ranking_members (
    ranking_id INTEGER NOT NULL REFERENCES direction_rankings(id) ON DELETE CASCADE,
    sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    rank_group INTEGER NOT NULL,
    position_hint REAL,
    confidence REAL,
    PRIMARY KEY (ranking_id, sense_id)
);
CREATE INDEX IF NOT EXISTS idx_ranking_members_rank ON direction_ranking_members(ranking_id, rank_group);
CREATE INDEX IF NOT EXISTS idx_ranking_members_sense ON direction_ranking_members(sense_id);

CREATE TABLE IF NOT EXISTS semantic_relations (
    id INTEGER PRIMARY KEY,
    from_sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    to_sense_id INTEGER NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL,
    confidence REAL,
    generation_run_id INTEGER REFERENCES generation_runs(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS validation_results (
    id INTEGER PRIMARY KEY,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    validator TEXT NOT NULL,
    status TEXT NOT NULL,
    score REAL,
    message TEXT,
    generation_run_id INTEGER REFERENCES generation_runs(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT OR IGNORE INTO schema_migrations(version) VALUES (1);
