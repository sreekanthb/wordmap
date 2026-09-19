use super::Database;
use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

pub const MAPPING_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_ALGORITHM_VERSION: &str = "wordmap-profile-v1";

#[derive(Debug, Clone)]
pub struct StartRunOptions {
    pub source_path: PathBuf,
    pub model: String,
    pub prompt_version: String,
    pub algorithm_version: String,
    pub code_revision: Option<String>,
    pub work_root: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RunManifest {
    pub schema_version: u32,
    pub run_id: i64,
    pub source_version: String,
    pub source_checksum: String,
    pub algorithm_version: String,
    pub prompt_version: String,
    pub model: String,
    pub code_revision: Option<String>,
    pub work_directory: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProfileReport {
    pub schema_version: u32,
    pub run_id: i64,
    pub algorithm_version: String,
    pub synsets_accounted_for: usize,
    pub candidates: usize,
    pub candidate_synsets: usize,
    pub insufficient_synsets: usize,
    pub partitions: Vec<PartitionProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PartitionProfile {
    pub partition_key: String,
    pub part_of_speech: String,
    pub synsets: usize,
    pub candidates: usize,
    pub candidate_synsets: usize,
    pub insufficient_synsets: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportReport {
    pub run_id: i64,
    pub stage: String,
    pub partition_key: Option<String>,
    pub exported: usize,
    pub reused: usize,
    pub output_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub run_id: i64,
    pub stage: String,
    pub partition_key: Option<String>,
    pub imported: usize,
    pub quarantined: usize,
    pub needs_review: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkerReport {
    pub run_id: i64,
    pub stage: String,
    pub partition_key: Option<String>,
    pub concurrency: usize,
    pub batch_size: usize,
    pub invocations: usize,
    pub attempted: usize,
    pub completed: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DirectionReviewReport {
    pub run_id: i64,
    pub category_slug: String,
    pub direction_slug: String,
    pub decision: String,
    pub remaining_pending: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HoldReport {
    pub run_id: i64,
    pub kept_partition: String,
    pub held_candidates: usize,
    pub held_synsets: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReport {
    pub run_id: i64,
    pub status: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub accounted_synsets: i64,
    pub source_synsets: i64,
    pub unfinished_jobs: i64,
    pub unresolved_candidates: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MappingReport {
    pub run_id: i64,
    pub status: String,
    pub active: bool,
    pub source_version: String,
    pub algorithm_version: String,
    pub jobs_by_status: BTreeMap<String, i64>,
    pub candidates_by_status: BTreeMap<String, i64>,
    pub synsets_by_status: BTreeMap<String, i64>,
    pub generated_categories: i64,
    pub generated_directions: i64,
    pub generated_rankings: i64,
    pub generated_ranking_members: i64,
    pub validation_errors: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CandidateProfile {
    schema_version: u32,
    algorithm_version: String,
    candidate_id: String,
    partition_key: String,
    part_of_speech: String,
    candidate_kind: String,
    root_synset_id: Option<String>,
    member_count: usize,
    representatives: Vec<SynsetSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SynsetSummary {
    id: String,
    definition: String,
    lemmas: Vec<String>,
}

#[derive(Debug, Clone)]
struct SynsetNode {
    internal_id: i64,
    source_id: String,
    part_of_speech: String,
    lexname: String,
    definition: String,
    lemmas: Vec<String>,
}

#[derive(Debug, Clone)]
struct CandidateDraft {
    id: String,
    partition_key: String,
    part_of_speech: String,
    kind: String,
    root_internal_id: Option<i64>,
    member_ids: Vec<i64>,
    profile_json: String,
}

impl Database {
    pub async fn start_mapping_run(
        &self,
        options: StartRunOptions,
    ) -> Result<RunManifest, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || start_run(database_path.as_ref(), options)).await?
    }

    pub async fn profile_mapping_run(&self, run_id: i64) -> Result<ProfileReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || profile_run(database_path.as_ref(), run_id)).await?
    }

    pub async fn export_mapping_jobs(
        &self,
        run_id: i64,
        stage: String,
        partition_key: Option<String>,
    ) -> Result<ExportReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            export_jobs(
                database_path.as_ref(),
                run_id,
                &stage,
                partition_key.as_deref(),
            )
        })
        .await?
    }

    pub async fn import_mapping_outputs(
        &self,
        run_id: i64,
        stage: String,
        input_directory: Option<PathBuf>,
        partition_key: Option<String>,
    ) -> Result<ImportReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            import_outputs(
                database_path.as_ref(),
                run_id,
                &stage,
                input_directory.as_deref(),
                partition_key.as_deref(),
            )
        })
        .await?
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn run_mapping_worker(
        &self,
        run_id: i64,
        stage: String,
        command: PathBuf,
        partition_key: Option<String>,
        limit: usize,
        concurrency: usize,
        batch_size: usize,
    ) -> Result<WorkerReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            run_worker(
                database_path.as_ref(),
                run_id,
                &stage,
                &command,
                partition_key.as_deref(),
                limit,
                concurrency,
                batch_size,
            )
        })
        .await?
    }

    pub async fn review_direction_proposal(
        &self,
        run_id: i64,
        category_slug: String,
        direction_slug: String,
        decision: String,
    ) -> Result<DirectionReviewReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            review_direction(
                database_path.as_ref(),
                run_id,
                &category_slug,
                &direction_slug,
                &decision,
            )
        })
        .await?
    }

    pub async fn hold_unprocessed_mapping_candidates(
        &self,
        run_id: i64,
        kept_partition: String,
    ) -> Result<HoldReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            hold_unprocessed_candidates(database_path.as_ref(), run_id, &kept_partition)
        })
        .await?
    }

    pub async fn validate_mapping_run(&self, run_id: i64) -> Result<ValidationReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || validate_run(database_path.as_ref(), run_id)).await?
    }

    pub async fn mapping_report(&self, run_id: i64) -> Result<MappingReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || report_run(database_path.as_ref(), run_id)).await?
    }

    pub async fn activate_mapping_run(&self, run_id: i64) -> Result<MappingReport, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || activate_run(database_path.as_ref(), run_id)).await?
    }

    pub async fn rollback_mapping_run(&self) -> Result<Option<MappingReport>, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || rollback_run(database_path.as_ref())).await?
    }
}

fn open_connection(path: &Path) -> Result<Connection, AppError> {
    let connection = Connection::open(path)?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.busy_timeout(std::time::Duration::from_secs(10))?;
    Ok(connection)
}

fn mapping_error(message: impl Into<String>) -> AppError {
    AppError::Mapping(message.into())
}

fn start_run(path: &Path, options: StartRunOptions) -> Result<RunManifest, AppError> {
    let source_checksum = checksum_file(&options.source_path)?;
    let mut connection = open_connection(path)?;
    let source_version = connection
        .query_row(
            "SELECT source FROM senses WHERE source LIKE 'oewn:%'
             GROUP BY source ORDER BY COUNT(*) DESC, source LIMIT 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .ok_or_else(|| mapping_error("import OEWN before starting a mapping run"))?;
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT INTO generation_runs
             (kind, model, prompt_version, started_at, status, metadata_json)
         VALUES ('semantic-mapping', ?1, ?2, CURRENT_TIMESTAMP, 'preparing', ?3)",
        params![
            options.model,
            options.prompt_version,
            serde_json::json!({"schemaVersion": MAPPING_SCHEMA_VERSION}).to_string(),
        ],
    )?;
    let run_id = transaction.last_insert_rowid();
    let work_directory = options.work_root.join(run_id.to_string());
    transaction.execute(
        "INSERT INTO mapping_run_metadata
             (generation_run_id, source_version, source_checksum, algorithm_version,
              code_revision, work_directory)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            run_id,
            source_version,
            source_checksum,
            options.algorithm_version,
            options.code_revision,
            work_directory.to_string_lossy(),
        ],
    )?;
    let created_at = transaction.query_row(
        "SELECT started_at FROM generation_runs WHERE id = ?1",
        [run_id],
        |row| row.get::<_, String>(0),
    )?;
    transaction.commit()?;

    for stage in ["category", "direction", "applicability", "ranking"] {
        fs::create_dir_all(work_directory.join(stage).join("input"))
            .map_err(|error| mapping_error(error.to_string()))?;
        fs::create_dir_all(work_directory.join(stage).join("output"))
            .map_err(|error| mapping_error(error.to_string()))?;
    }
    fs::create_dir_all(work_directory.join("profiles"))
        .map_err(|error| mapping_error(error.to_string()))?;
    fs::create_dir_all(work_directory.join("reports"))
        .map_err(|error| mapping_error(error.to_string()))?;

    let manifest = RunManifest {
        schema_version: MAPPING_SCHEMA_VERSION,
        run_id,
        source_version,
        source_checksum,
        algorithm_version: options.algorithm_version,
        prompt_version: options.prompt_version,
        model: options.model,
        code_revision: options.code_revision,
        work_directory: work_directory.to_string_lossy().into_owned(),
        status: "preparing".to_owned(),
        created_at,
    };
    write_json(&work_directory.join("manifest.json"), &manifest)?;
    Ok(manifest)
}

fn checksum_file(path: &Path) -> Result<String, AppError> {
    let mut file = File::open(path).map_err(|error| mapping_error(error.to_string()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|error| mapping_error(error.to_string()))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

fn profile_run(path: &Path, run_id: i64) -> Result<ProfileReport, AppError> {
    let mut connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let algorithm = algorithm_version(&connection, run_id)?;
    let succeeded_jobs: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_jobs
         WHERE generation_run_id = ?1 AND status IN ('succeeded', 'needs_review')",
        [run_id],
        |row| row.get(0),
    )?;
    if succeeded_jobs != 0 {
        return Err(mapping_error(
            "a run with imported model output cannot be re-profiled",
        ));
    }

    let nodes = load_synset_nodes(&connection)?;
    let by_id: HashMap<i64, SynsetNode> = nodes
        .iter()
        .cloned()
        .map(|node| (node.internal_id, node))
        .collect();
    let (children, parents) = load_hierarchy(&connection)?;
    let relation_graph = load_component_relations(&connection)?;

    let mut partitions: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for node in &nodes {
        partitions
            .entry(node.lexname.clone())
            .or_default()
            .push(node.internal_id);
    }
    for ids in partitions.values_mut() {
        ids.sort_by(|left, right| by_id[left].source_id.cmp(&by_id[right].source_id));
    }

    let mut candidates = Vec::new();
    let mut terminal: HashMap<i64, String> = HashMap::new();
    for (partition_key, partition_ids) in &partitions {
        let allowed: HashSet<i64> = partition_ids.iter().copied().collect();
        let part_of_speech = partition_ids
            .first()
            .map(|id| by_id[id].part_of_speech.clone())
            .unwrap_or_default();
        let mut assigned = HashSet::new();
        if matches!(part_of_speech.as_str(), "noun" | "verb") {
            let mut roots: Vec<i64> = partition_ids
                .iter()
                .copied()
                .filter(|id| {
                    !parents
                        .get(id)
                        .is_some_and(|items| items.iter().any(|parent| allowed.contains(parent)))
                })
                .collect();
            roots.sort_by(|left, right| by_id[left].source_id.cmp(&by_id[right].source_id));
            for root in roots {
                process_hierarchy_scope(
                    root,
                    partition_key,
                    &part_of_speech,
                    &allowed,
                    &children,
                    &by_id,
                    &algorithm,
                    &mut assigned,
                    &mut candidates,
                    &mut terminal,
                )?;
            }
            for id in partition_ids {
                if !assigned.contains(id) && !terminal.contains_key(id) {
                    process_hierarchy_scope(
                        *id,
                        partition_key,
                        &part_of_speech,
                        &allowed,
                        &children,
                        &by_id,
                        &algorithm,
                        &mut assigned,
                        &mut candidates,
                        &mut terminal,
                    )?;
                }
            }
        } else {
            process_relation_components(
                partition_key,
                &part_of_speech,
                partition_ids,
                &relation_graph,
                &by_id,
                &algorithm,
                &mut assigned,
                &mut candidates,
                &mut terminal,
            )?;
        }
        for id in partition_ids {
            if !assigned.contains(id) && !terminal.contains_key(id) {
                terminal.insert(*id, "insufficient_members".to_owned());
            }
        }
    }

    let candidate_member_ids: HashSet<i64> = candidates
        .iter()
        .flat_map(|candidate| candidate.member_ids.iter().copied())
        .collect();
    terminal.retain(|synset_id, _| !candidate_member_ids.contains(synset_id));

    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM mapping_synset_accounting WHERE generation_run_id = ?1",
        [run_id],
    )?;
    transaction.execute(
        "DELETE FROM mapping_candidates WHERE generation_run_id = ?1",
        [run_id],
    )?;
    transaction.execute(
        "DELETE FROM mapping_jobs WHERE generation_run_id = ?1",
        [run_id],
    )?;
    let mut candidate_synsets = 0_usize;
    for candidate in &candidates {
        transaction.execute(
            "INSERT INTO mapping_candidates
                 (generation_run_id, candidate_id, partition_key, part_of_speech,
                  candidate_kind, source_root_synset_id, status, member_count, profile_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'candidate', ?7, ?8)",
            params![
                run_id,
                candidate.id,
                candidate.partition_key,
                candidate.part_of_speech,
                candidate.kind,
                candidate.root_internal_id,
                candidate.member_ids.len() as i64,
                candidate.profile_json,
            ],
        )?;
        for synset_id in &candidate.member_ids {
            transaction.execute(
                "INSERT INTO mapping_synset_accounting
                     (generation_run_id, synset_id, candidate_id, terminal_status)
                 VALUES (?1, ?2, ?3, 'candidate')",
                params![run_id, synset_id, candidate.id],
            )?;
            candidate_synsets += 1;
        }
    }
    for (synset_id, status) in &terminal {
        transaction.execute(
            "INSERT INTO mapping_synset_accounting
                 (generation_run_id, synset_id, terminal_status, reason)
             VALUES (?1, ?2, ?3, 'fewer than four comparable members')",
            params![run_id, synset_id, status],
        )?;
    }
    transaction.execute(
        "UPDATE generation_runs SET status = 'generating' WHERE id = ?1",
        [run_id],
    )?;
    transaction.commit()?;

    let mut partition_reports = Vec::new();
    for (partition_key, partition_ids) in &partitions {
        let partition_candidates: Vec<&CandidateDraft> = candidates
            .iter()
            .filter(|candidate| &candidate.partition_key == partition_key)
            .collect();
        let partition_candidate_synsets = partition_candidates
            .iter()
            .map(|candidate| candidate.member_ids.len())
            .sum();
        let insufficient_synsets = partition_ids
            .iter()
            .filter(|id| terminal.contains_key(id))
            .count();
        let part_of_speech = partition_ids
            .first()
            .map(|id| by_id[id].part_of_speech.clone())
            .unwrap_or_default();
        let partition_report = PartitionProfile {
            partition_key: partition_key.clone(),
            part_of_speech,
            synsets: partition_ids.len(),
            candidates: partition_candidates.len(),
            candidate_synsets: partition_candidate_synsets,
            insufficient_synsets,
        };
        let profiles: Vec<CandidateProfile> = partition_candidates
            .iter()
            .map(|candidate| serde_json::from_str(&candidate.profile_json))
            .collect::<Result<_, _>>()
            .map_err(|error| mapping_error(error.to_string()))?;
        write_json(
            &work_directory
                .join("profiles")
                .join(format!("{}.json", safe_filename(partition_key))),
            &serde_json::json!({
                "schemaVersion": MAPPING_SCHEMA_VERSION,
                "runId": run_id,
                "partition": partition_report,
                "candidates": profiles,
            }),
        )?;
        partition_reports.push(partition_report);
    }
    let report = ProfileReport {
        schema_version: MAPPING_SCHEMA_VERSION,
        run_id,
        algorithm_version: algorithm,
        synsets_accounted_for: candidate_synsets + terminal.len(),
        candidates: candidates.len(),
        candidate_synsets,
        insufficient_synsets: terminal.len(),
        partitions: partition_reports,
    };
    write_json(
        &work_directory.join("reports").join("profile.json"),
        &report,
    )?;
    Ok(report)
}

fn load_synset_nodes(connection: &Connection) -> Result<Vec<SynsetNode>, AppError> {
    let mut nodes = Vec::new();
    let mut statement = connection.prepare(
        "SELECT id, source_synset_id, COALESCE(part_of_speech, ''),
                COALESCE(lexname, 'unclassified'), COALESCE(definition, '')
         FROM synsets ORDER BY source_synset_id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(SynsetNode {
            internal_id: row.get(0)?,
            source_id: row.get(1)?,
            part_of_speech: row.get(2)?,
            lexname: row.get(3)?,
            definition: row.get(4)?,
            lemmas: Vec::new(),
        })
    })?;
    nodes.extend(rows.collect::<Result<Vec<_>, _>>()?);
    let positions: HashMap<i64, usize> = nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.internal_id, index))
        .collect();
    let mut lemma_statement = connection.prepare(
        "SELECT ss.synset_id, w.lemma
         FROM sense_synsets ss
         JOIN senses s ON s.id = ss.sense_id
         JOIN words w ON w.id = s.word_id
         WHERE s.source LIKE 'oewn:%'
         ORDER BY ss.synset_id, w.normalized_lemma, s.source_sense_id",
    )?;
    let lemma_rows = lemma_statement.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in lemma_rows {
        let (synset_id, lemma) = row?;
        if let Some(index) = positions.get(&synset_id)
            && !nodes[*index].lemmas.contains(&lemma)
        {
            nodes[*index].lemmas.push(lemma);
        }
    }
    Ok(nodes)
}

type RelationMap = HashMap<i64, Vec<i64>>;

fn load_hierarchy(connection: &Connection) -> Result<(RelationMap, RelationMap), AppError> {
    let mut children: RelationMap = HashMap::new();
    let mut parents: RelationMap = HashMap::new();
    let mut statement = connection.prepare(
        "SELECT from_synset_id, to_synset_id FROM source_relations
         WHERE relation_type IN ('hypernym', 'instance_hypernym')
         ORDER BY from_synset_id, to_synset_id",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
    for row in rows {
        let (child, parent) = row?;
        children.entry(parent).or_default().push(child);
        parents.entry(child).or_default().push(parent);
    }
    for values in children.values_mut() {
        values.sort_unstable();
        values.dedup();
    }
    for values in parents.values_mut() {
        values.sort_unstable();
        values.dedup();
    }
    Ok((children, parents))
}

fn load_component_relations(connection: &Connection) -> Result<RelationMap, AppError> {
    let mut graph: RelationMap = HashMap::new();
    let mut synset_statement = connection.prepare(
        "SELECT from_synset_id, to_synset_id FROM source_relations
         WHERE relation_type IN ('similar', 'also', 'attribute')",
    )?;
    let rows =
        synset_statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
    for row in rows {
        add_undirected(&mut graph, row?);
    }
    let mut sense_statement = connection.prepare(
        "SELECT source_set.synset_id, target_set.synset_id
         FROM source_sense_relations relation
         JOIN sense_synsets source_set ON source_set.sense_id = relation.from_sense_id
         JOIN sense_synsets target_set ON target_set.sense_id = relation.to_sense_id
         WHERE relation.relation_type IN ('antonym', 'participle', 'pertainym', 'derivation', 'similar')",
    )?;
    let sense_rows =
        sense_statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
    for row in sense_rows {
        add_undirected(&mut graph, row?);
    }
    let mut projected_statement = connection.prepare(
        "SELECT source_set.synset_id, target_set.synset_id, relation.relation_type
         FROM source_sense_relations relation
         JOIN sense_synsets source_set ON source_set.sense_id = relation.from_sense_id
         JOIN sense_synsets target_set ON target_set.sense_id = relation.to_sense_id
         WHERE relation.relation_type IN ('pertainym', 'derivation', 'participle')
         ORDER BY target_set.synset_id, relation.relation_type, source_set.synset_id",
    )?;
    let projected_rows = projected_statement.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut sources_by_target: BTreeMap<(i64, String), Vec<i64>> = BTreeMap::new();
    for row in projected_rows {
        let (source, target, relation_type) = row?;
        sources_by_target
            .entry((target, relation_type))
            .or_default()
            .push(source);
    }
    for sources in sources_by_target.values_mut() {
        sources.sort_unstable();
        sources.dedup();
        if let Some(first) = sources.first().copied() {
            for source in sources.iter().copied().skip(1) {
                add_undirected(&mut graph, (first, source));
            }
        }
    }
    for values in graph.values_mut() {
        values.sort_unstable();
        values.dedup();
    }
    Ok(graph)
}

fn add_undirected(graph: &mut RelationMap, edge: (i64, i64)) {
    if edge.0 == edge.1 {
        return;
    }
    graph.entry(edge.0).or_default().push(edge.1);
    graph.entry(edge.1).or_default().push(edge.0);
}

#[allow(clippy::too_many_arguments)]
fn process_hierarchy_scope(
    root: i64,
    partition_key: &str,
    part_of_speech: &str,
    allowed: &HashSet<i64>,
    children: &RelationMap,
    nodes: &HashMap<i64, SynsetNode>,
    algorithm: &str,
    assigned: &mut HashSet<i64>,
    candidates: &mut Vec<CandidateDraft>,
    terminal: &mut HashMap<i64, String>,
) -> Result<(), AppError> {
    if assigned.contains(&root) || terminal.contains_key(&root) {
        return Ok(());
    }
    let members = collect_descendants(root, allowed, children, assigned, 81);
    if (4..=80).contains(&members.len()) {
        let candidate = build_candidate(
            partition_key,
            part_of_speech,
            "hierarchy",
            Some(root),
            members,
            nodes,
            algorithm,
            candidates.len(),
        )?;
        assigned.extend(candidate.member_ids.iter().copied());
        candidates.push(candidate);
        return Ok(());
    }
    if members.len() > 80 {
        let mut child_ids: Vec<i64> = children
            .get(&root)
            .into_iter()
            .flatten()
            .copied()
            .filter(|child| allowed.contains(child))
            .collect();
        child_ids.sort_by(|left, right| nodes[left].source_id.cmp(&nodes[right].source_id));
        for child in child_ids {
            process_hierarchy_scope(
                child,
                partition_key,
                part_of_speech,
                allowed,
                children,
                nodes,
                algorithm,
                assigned,
                candidates,
                terminal,
            )?;
        }
        if !assigned.contains(&root) {
            terminal.insert(root, "insufficient_members".to_owned());
        }
        return Ok(());
    }
    for member in members {
        if !assigned.contains(&member) {
            terminal.insert(member, "insufficient_members".to_owned());
        }
    }
    Ok(())
}

fn collect_descendants(
    root: i64,
    allowed: &HashSet<i64>,
    children: &RelationMap,
    assigned: &HashSet<i64>,
    limit: usize,
) -> Vec<i64> {
    let mut queue = VecDeque::from([root]);
    let mut seen = HashSet::new();
    while let Some(current) = queue.pop_front() {
        if !allowed.contains(&current) || assigned.contains(&current) || !seen.insert(current) {
            continue;
        }
        if seen.len() >= limit {
            break;
        }
        if let Some(items) = children.get(&current) {
            queue.extend(items.iter().copied());
        }
    }
    let mut members: Vec<_> = seen.into_iter().collect();
    members.sort_unstable();
    members
}

#[allow(clippy::too_many_arguments)]
fn process_relation_components(
    partition_key: &str,
    part_of_speech: &str,
    partition_ids: &[i64],
    graph: &RelationMap,
    nodes: &HashMap<i64, SynsetNode>,
    algorithm: &str,
    assigned: &mut HashSet<i64>,
    candidates: &mut Vec<CandidateDraft>,
    terminal: &mut HashMap<i64, String>,
) -> Result<(), AppError> {
    let allowed: HashSet<i64> = partition_ids.iter().copied().collect();
    for start in partition_ids {
        if assigned.contains(start) || terminal.contains_key(start) {
            continue;
        }
        let mut queue = VecDeque::from([*start]);
        let mut component = BTreeSet::new();
        while let Some(current) = queue.pop_front() {
            if !allowed.contains(&current) || !component.insert(current) {
                continue;
            }
            if let Some(neighbors) = graph.get(&current) {
                queue.extend(neighbors.iter().copied());
            }
        }
        let members: Vec<i64> = component.into_iter().collect();
        if members.len() < 4 {
            for member in members {
                terminal.insert(member, "insufficient_members".to_owned());
            }
            continue;
        }
        for chunk in members.chunks(80) {
            if chunk.len() < 4 {
                for member in chunk {
                    terminal.insert(*member, "insufficient_members".to_owned());
                }
                continue;
            }
            let candidate = build_candidate(
                partition_key,
                part_of_speech,
                "relation-component",
                chunk.first().copied(),
                chunk.to_vec(),
                nodes,
                algorithm,
                candidates.len(),
            )?;
            assigned.extend(candidate.member_ids.iter().copied());
            candidates.push(candidate);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn build_candidate(
    partition_key: &str,
    part_of_speech: &str,
    kind: &str,
    root_internal_id: Option<i64>,
    mut member_ids: Vec<i64>,
    nodes: &HashMap<i64, SynsetNode>,
    algorithm: &str,
    sequence: usize,
) -> Result<CandidateDraft, AppError> {
    member_ids.sort_by(|left, right| nodes[left].source_id.cmp(&nodes[right].source_id));
    member_ids.dedup();
    let root_source = root_internal_id
        .and_then(|id| nodes.get(&id))
        .map(|node| node.source_id.as_str())
        .unwrap_or("component");
    let id = format!("scope:{partition_key}:{root_source}:{sequence:05}");
    let representatives = member_ids
        .iter()
        .take(24)
        .map(|id| {
            let node = &nodes[id];
            SynsetSummary {
                id: node.source_id.clone(),
                definition: node.definition.clone(),
                lemmas: node.lemmas.clone(),
            }
        })
        .collect();
    let profile = CandidateProfile {
        schema_version: MAPPING_SCHEMA_VERSION,
        algorithm_version: algorithm.to_owned(),
        candidate_id: id.clone(),
        partition_key: partition_key.to_owned(),
        part_of_speech: part_of_speech.to_owned(),
        candidate_kind: kind.to_owned(),
        root_synset_id: root_internal_id.map(|internal_id| nodes[&internal_id].source_id.clone()),
        member_count: member_ids.len(),
        representatives,
    };
    Ok(CandidateDraft {
        id,
        partition_key: partition_key.to_owned(),
        part_of_speech: part_of_speech.to_owned(),
        kind: kind.to_owned(),
        root_internal_id,
        member_ids,
        profile_json: serde_json::to_string(&profile)
            .map_err(|error| mapping_error(error.to_string()))?,
    })
}

fn safe_filename(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
                character
            } else {
                '_'
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn run_worker(
    path: &Path,
    run_id: i64,
    stage: &str,
    command: &Path,
    partition_key: Option<&str>,
    limit: usize,
    concurrency: usize,
    batch_size: usize,
) -> Result<WorkerReport, AppError> {
    if !matches!(
        stage,
        "category" | "direction" | "applicability" | "ranking"
    ) {
        return Err(mapping_error(format!("unknown mapping stage {stage:?}")));
    }
    if limit == 0 {
        return Err(mapping_error("worker limit must be greater than zero"));
    }
    if concurrency == 0 {
        return Err(mapping_error(
            "worker concurrency must be greater than zero",
        ));
    }
    if batch_size == 0 {
        return Err(mapping_error("worker batch size must be greater than zero"));
    }
    let connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let input_directory = work_directory.join(stage).join("input");
    let output_directory = work_directory.join(stage).join("output");
    fs::create_dir_all(&output_directory).map_err(|error| mapping_error(error.to_string()))?;
    let jobs = worker_job_ids(&connection, run_id, stage, partition_key, limit)?;
    let mut completed = 0;
    let mut failed = 0;
    for job_id in &jobs {
        connection.execute(
            "UPDATE mapping_jobs SET status = 'running', attempts = attempts + 1,
                    error_text = NULL, updated_at = CURRENT_TIMESTAMP
             WHERE generation_run_id = ?1 AND job_id = ?2",
            params![run_id, job_id],
        )?;
    }
    let batches = worker_batches(&jobs, batch_size);
    for wave in batches.chunks(concurrency) {
        let input_directory_ref = input_directory.as_path();
        let output_directory_ref = output_directory.as_path();
        let results = std::thread::scope(|scope| {
            wave.iter()
                .map(|batch| {
                    let batch = batch.clone();
                    scope.spawn(move || {
                        let mut process = Command::new(command);
                        for job_id in &batch {
                            process
                                .arg(
                                    input_directory_ref
                                        .join(format!("{}.json", safe_filename(job_id))),
                                )
                                .arg(
                                    output_directory_ref
                                        .join(format!("{}.json", safe_filename(job_id))),
                                );
                        }
                        (batch, process.status())
                    })
                })
                .collect::<Vec<_>>()
                .into_iter()
                .map(|handle| handle.join().expect("mapping worker thread panicked"))
                .collect::<Vec<_>>()
        });
        for (batch, result) in results {
            for job_id in batch {
                let output_path = output_directory.join(format!("{}.json", safe_filename(&job_id)));
                match &result {
                    Ok(status) if status.success() && output_path.is_file() => {
                        connection.execute(
                            "UPDATE mapping_jobs SET status = 'exported', updated_at = CURRENT_TIMESTAMP
                             WHERE generation_run_id = ?1 AND job_id = ?2",
                            params![run_id, job_id],
                        )?;
                        completed += 1;
                    }
                    Ok(status) => {
                        connection.execute(
                            "UPDATE mapping_jobs SET status = 'failed', error_text = ?3,
                                updated_at = CURRENT_TIMESTAMP
                             WHERE generation_run_id = ?1 AND job_id = ?2",
                            params![
                                run_id,
                                job_id,
                                format!(
                                    "worker batch exited with {status}; expected output {}",
                                    output_path.display()
                                ),
                            ],
                        )?;
                        failed += 1;
                    }
                    Err(error) => {
                        connection.execute(
                            "UPDATE mapping_jobs SET status = 'failed', error_text = ?3,
                                updated_at = CURRENT_TIMESTAMP
                             WHERE generation_run_id = ?1 AND job_id = ?2",
                            params![run_id, job_id, error.to_string()],
                        )?;
                        failed += 1;
                    }
                }
            }
        }
    }
    Ok(WorkerReport {
        run_id,
        stage: stage.to_owned(),
        partition_key: partition_key.map(str::to_owned),
        concurrency,
        batch_size,
        invocations: batches.len(),
        attempted: jobs.len(),
        completed,
        failed,
    })
}

fn worker_batches(jobs: &[String], batch_size: usize) -> Vec<Vec<String>> {
    jobs.chunks(batch_size).map(<[String]>::to_vec).collect()
}

fn worker_job_ids(
    connection: &Connection,
    run_id: i64,
    stage: &str,
    partition_key: Option<&str>,
    limit: usize,
) -> Result<Vec<String>, AppError> {
    if let Some(partition_key) = partition_key {
        let mut statement = connection.prepare(
            "SELECT job_id FROM mapping_jobs
             WHERE generation_run_id = ?1 AND stage = ?2 AND partition_key = ?3
               AND status IN ('exported', 'failed')
             ORDER BY job_id LIMIT ?4",
        )?;
        return Ok(statement
            .query_map(params![run_id, stage, partition_key, limit as i64], |row| {
                row.get(0)
            })?
            .collect::<Result<_, _>>()?);
    }

    let mut statement = connection.prepare(
        "SELECT job_id FROM mapping_jobs
         WHERE generation_run_id = ?1 AND stage = ?2
           AND status IN ('exported', 'failed')
         ORDER BY partition_key, job_id LIMIT ?3",
    )?;
    Ok(statement
        .query_map(params![run_id, stage, limit as i64], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CategoryJobInput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    task: String,
    candidate: CandidateProfile,
    allowed_source_roots: Vec<String>,
    allowed_decisions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryJobHashPayload<'a> {
    schema_version: u32,
    run_id: i64,
    job_id: &'a str,
    task: &'a str,
    candidate: &'a CandidateProfile,
    allowed_source_roots: &'a [String],
    allowed_decisions: &'a [String],
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CategoryProposal {
    slug: String,
    name: String,
    description: String,
    #[serde(default)]
    parent_slug: Option<String>,
    source_roots: Vec<String>,
    confidence: f64,
    reason: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CategoryDecisionOutput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    decision: String,
    #[serde(default)]
    slug: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    parent_slug: Option<String>,
    #[serde(default)]
    source_roots: Vec<String>,
    #[serde(default)]
    confidence: Option<f64>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    splits: Vec<CategoryProposal>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DirectionProposal {
    slug: String,
    name: String,
    kind: String,
    #[serde(default)]
    low_label: Option<String>,
    #[serde(default)]
    high_label: Option<String>,
    #[serde(default)]
    description: Option<String>,
    inherit_to_children: bool,
    #[serde(default)]
    priority: i64,
    confidence: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DirectionDecisionOutput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    outcome: String,
    directions: Vec<DirectionProposal>,
    rejected_registry_directions: Vec<String>,
    reason: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplicabilityExclusion {
    synset_id: String,
    reason: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplicabilityDecisionOutput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    included: Vec<String>,
    excluded: Vec<ApplicabilityExclusion>,
    needs_review: Vec<String>,
    confidence: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RankingExclusion {
    synset_id: String,
    reason: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RankingDecisionOutput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    direction_slug: String,
    ordered_groups: Vec<Vec<String>>,
    excluded: Vec<RankingExclusion>,
    confidence: f64,
}

fn export_jobs(
    path: &Path,
    run_id: i64,
    stage: &str,
    partition_key: Option<&str>,
) -> Result<ExportReport, AppError> {
    match stage {
        "category" => export_category_jobs(path, run_id, partition_key),
        "direction" => export_direction_jobs(path, run_id, partition_key),
        "applicability" => export_applicability_jobs(path, run_id, partition_key),
        "ranking" => export_ranking_jobs(path, run_id, partition_key),
        other => Err(mapping_error(format!("unknown mapping stage {other:?}"))),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DirectionRegistryItem {
    slug: String,
    name: String,
    kind: String,
    low_label: Option<String>,
    high_label: Option<String>,
    description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DirectionJobInput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    task: String,
    category: CategoryJobCategory,
    representatives: Vec<SynsetSummary>,
    direction_registry: Vec<DirectionRegistryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CategoryJobCategory {
    slug: String,
    name: String,
    description: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DirectionHashPayload<'a> {
    schema_version: u32,
    run_id: i64,
    job_id: &'a str,
    task: &'a str,
    category: &'a CategoryJobCategory,
    representatives: &'a [SynsetSummary],
    direction_registry: &'a [DirectionRegistryItem],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplicabilityJobInput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    task: String,
    category_slug: String,
    direction: DirectionRegistryItem,
    synsets: Vec<SynsetSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplicabilityHashPayload<'a> {
    schema_version: u32,
    run_id: i64,
    job_id: &'a str,
    task: &'a str,
    category_slug: &'a str,
    direction: &'a DirectionRegistryItem,
    synsets: &'a [SynsetSummary],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RankingJobInput {
    schema_version: u32,
    run_id: i64,
    job_id: String,
    input_hash: String,
    task: String,
    category_slug: String,
    direction: DirectionRegistryItem,
    anchors: Vec<String>,
    synsets: Vec<SynsetSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RankingHashPayload<'a> {
    schema_version: u32,
    run_id: i64,
    job_id: &'a str,
    task: &'a str,
    category_slug: &'a str,
    direction: &'a DirectionRegistryItem,
    anchors: &'a [String],
    synsets: &'a [SynsetSummary],
}

fn export_category_jobs(
    path: &Path,
    run_id: i64,
    partition_key: Option<&str>,
) -> Result<ExportReport, AppError> {
    let connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let output_directory = work_directory.join("category").join("input");
    fs::create_dir_all(&output_directory).map_err(|error| mapping_error(error.to_string()))?;
    let mut sql = "SELECT candidate_id, profile_json FROM mapping_candidates
                   WHERE generation_run_id = ?1 AND status = 'candidate'"
        .to_owned();
    if partition_key.is_some() {
        sql.push_str(" AND partition_key = ?2");
    }
    sql.push_str(" ORDER BY partition_key, candidate_id");
    let candidates: Vec<(String, String)> = {
        let mut statement = connection.prepare(&sql)?;
        if let Some(partition) = partition_key {
            statement
                .query_map(params![run_id, partition], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?
                .collect::<Result<_, _>>()?
        } else {
            statement
                .query_map([run_id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()?
        }
    };
    let task = "Decide whether this source-backed candidate is a coherent user-facing semantic category. Return JSON only. Reuse only allowed source roots. Use not_comparable or needs_review instead of guessing.";
    let allowed_decisions = vec![
        "keep".to_owned(),
        "merge".to_owned(),
        "split".to_owned(),
        "not_comparable".to_owned(),
        "insufficient_members".to_owned(),
        "needs_review".to_owned(),
    ];
    let mut exported = 0;
    let mut reused = 0;
    for (candidate_id, profile_json) in candidates {
        let candidate: CandidateProfile = serde_json::from_str(&profile_json)
            .map_err(|error| mapping_error(error.to_string()))?;
        let allowed_source_roots = candidate_source_ids(&connection, run_id, &candidate_id)?;
        let job_id = format!("category:{candidate_id}");
        let payload = CategoryJobHashPayload {
            schema_version: MAPPING_SCHEMA_VERSION,
            run_id,
            job_id: &job_id,
            task,
            candidate: &candidate,
            allowed_source_roots: &allowed_source_roots,
            allowed_decisions: &allowed_decisions,
        };
        let payload_json =
            serde_json::to_vec(&payload).map_err(|error| mapping_error(error.to_string()))?;
        let input_hash = hash_bytes(&payload_json);
        let input = CategoryJobInput {
            schema_version: MAPPING_SCHEMA_VERSION,
            run_id,
            job_id: job_id.clone(),
            input_hash: input_hash.clone(),
            task: task.to_owned(),
            candidate: candidate.clone(),
            allowed_source_roots,
            allowed_decisions: allowed_decisions.clone(),
        };
        let input_json =
            serde_json::to_string(&input).map_err(|error| mapping_error(error.to_string()))?;
        let existing = connection
            .query_row(
                "SELECT input_hash, status FROM mapping_jobs
                 WHERE generation_run_id = ?1 AND job_id = ?2",
                params![run_id, job_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?;
        if existing
            .as_ref()
            .is_some_and(|(hash, status)| hash == &input_hash && status == "succeeded")
        {
            reused += 1;
            continue;
        }
        connection.execute(
            "INSERT INTO mapping_jobs
                 (generation_run_id, job_id, stage, partition_key, subject_id,
                  input_hash, status, input_json)
             VALUES (?1, ?2, 'category', ?3, ?4, ?5, 'exported', ?6)
             ON CONFLICT(generation_run_id, job_id) DO UPDATE SET
                 partition_key = excluded.partition_key,
                 subject_id = excluded.subject_id,
                 input_hash = excluded.input_hash,
                 status = 'exported',
                 input_json = excluded.input_json,
                 output_json = NULL,
                 error_text = NULL,
                 updated_at = CURRENT_TIMESTAMP",
            params![
                run_id,
                job_id,
                candidate.partition_key,
                candidate_id,
                input_hash,
                input_json,
            ],
        )?;
        write_json(
            &output_directory.join(format!("{}.json", safe_filename(&job_id))),
            &input,
        )?;
        exported += 1;
    }
    Ok(ExportReport {
        run_id,
        stage: "category".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        exported,
        reused,
        output_directory: output_directory.to_string_lossy().into_owned(),
    })
}

fn export_direction_jobs(
    path: &Path,
    run_id: i64,
    partition_key: Option<&str>,
) -> Result<ExportReport, AppError> {
    let connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let output_directory = work_directory.join("direction").join("input");
    fs::create_dir_all(&output_directory).map_err(|error| mapping_error(error.to_string()))?;
    let categories = generated_categories_for_partition(&connection, run_id, partition_key)?;
    let registry = direction_registry(&connection, run_id)?;
    let task = "Choose at most two useful named semantic directions for this category. Reuse registry slugs whenever meanings match. Ordered or bipolar directions require clear low and high labels. Prefer one strong direction over two weak directions, and return no useful direction instead of inventing one.";
    let mut exported = 0;
    let mut reused = 0;
    for category in categories {
        let representatives =
            generated_category_representatives(&connection, run_id, &category.slug, 24)?;
        let relevant_registry =
            compact_direction_registry(&category, &representatives, &registry, 24);
        let job_id = format!("direction:{}", category.slug);
        let payload = DirectionHashPayload {
            schema_version: MAPPING_SCHEMA_VERSION,
            run_id,
            job_id: &job_id,
            task,
            category: &category,
            representatives: &representatives,
            direction_registry: &relevant_registry,
        };
        let input_hash = hash_bytes(
            &serde_json::to_vec(&payload).map_err(|error| mapping_error(error.to_string()))?,
        );
        let input = DirectionJobInput {
            schema_version: MAPPING_SCHEMA_VERSION,
            run_id,
            job_id: job_id.clone(),
            input_hash: input_hash.clone(),
            task: task.to_owned(),
            category: category.clone(),
            representatives,
            direction_registry: relevant_registry,
        };
        if store_exported_job(
            &connection,
            run_id,
            &job_id,
            "direction",
            partition_key.unwrap_or("generated"),
            &category.slug,
            &input_hash,
            &serde_json::to_string(&input).map_err(|error| mapping_error(error.to_string()))?,
        )? {
            write_json(
                &output_directory.join(format!("{}.json", safe_filename(&job_id))),
                &input,
            )?;
            exported += 1;
        } else {
            reused += 1;
        }
    }
    Ok(ExportReport {
        run_id,
        stage: "direction".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        exported,
        reused,
        output_directory: output_directory.to_string_lossy().into_owned(),
    })
}

fn compact_direction_registry(
    category: &CategoryJobCategory,
    representatives: &[SynsetSummary],
    registry: &[DirectionRegistryItem],
    limit: usize,
) -> Vec<DirectionRegistryItem> {
    if registry.len() <= limit {
        return registry.to_vec();
    }
    const CORE_DIRECTIONS: &[&str] = &[
        "capacity",
        "certainty",
        "comfort",
        "injustice-orientation",
        "institutional-scope",
        "intensity",
        "persistence",
        "portability",
        "terrain-steepness",
    ];
    let mut context = format!("{} {}", category.name, category.description);
    for representative in representatives {
        context.push(' ');
        context.push_str(&representative.definition);
        for lemma in &representative.lemmas {
            context.push(' ');
            context.push_str(lemma);
        }
    }
    let context_tokens = semantic_tokens(&context);
    let mut ranked: Vec<(bool, usize, &DirectionRegistryItem)> = registry
        .iter()
        .map(|item| {
            let text = format!(
                "{} {} {} {} {} {}",
                item.slug,
                item.name,
                item.kind,
                item.low_label.as_deref().unwrap_or_default(),
                item.high_label.as_deref().unwrap_or_default(),
                item.description.as_deref().unwrap_or_default(),
            );
            let overlap = semantic_tokens(&text).intersection(&context_tokens).count();
            (CORE_DIRECTIONS.contains(&item.slug.as_str()), overlap, item)
        })
        .collect();
    ranked.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| right.1.cmp(&left.1))
            .then_with(|| left.2.slug.cmp(&right.2.slug))
    });
    let mut selected: Vec<DirectionRegistryItem> = ranked
        .into_iter()
        .take(limit)
        .map(|(_, _, item)| item.clone())
        .collect();
    selected.sort_by(|left, right| left.slug.cmp(&right.slug));
    selected
}

fn semantic_tokens(text: &str) -> HashSet<String> {
    const STOP_WORDS: &[&str] = &[
        "and", "are", "for", "from", "into", "more", "less", "that", "the", "their", "this", "with",
    ];
    text.split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|token| token.len() > 2 && !STOP_WORDS.contains(&token.as_str()))
        .collect()
}

fn export_applicability_jobs(
    path: &Path,
    run_id: i64,
    partition_key: Option<&str>,
) -> Result<ExportReport, AppError> {
    let connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let output_directory = work_directory.join("applicability").join("input");
    fs::create_dir_all(&output_directory).map_err(|error| mapping_error(error.to_string()))?;
    let scopes = generated_direction_scopes(&connection, run_id, partition_key)?;
    let task = "Decide whether each allowed synset can be meaningfully compared on this direction. Account for every supplied synset exactly once as included, excluded, or needsReview. Do not rank them yet.";
    let mut exported = 0;
    let mut reused = 0;
    for (category_slug, direction) in scopes {
        let synsets = generated_category_members(&connection, run_id, &category_slug)?;
        for (batch_index, chunk) in synsets.chunks(30).enumerate() {
            let job_id = format!(
                "applicability:{category_slug}:{}:{batch_index:04}",
                direction.slug
            );
            let payload = ApplicabilityHashPayload {
                schema_version: MAPPING_SCHEMA_VERSION,
                run_id,
                job_id: &job_id,
                task,
                category_slug: &category_slug,
                direction: &direction,
                synsets: chunk,
            };
            let input_hash = hash_bytes(
                &serde_json::to_vec(&payload).map_err(|error| mapping_error(error.to_string()))?,
            );
            let input = ApplicabilityJobInput {
                schema_version: MAPPING_SCHEMA_VERSION,
                run_id,
                job_id: job_id.clone(),
                input_hash: input_hash.clone(),
                task: task.to_owned(),
                category_slug: category_slug.clone(),
                direction: direction.clone(),
                synsets: chunk.to_vec(),
            };
            if store_exported_job(
                &connection,
                run_id,
                &job_id,
                "applicability",
                partition_key.unwrap_or("generated"),
                &format!("{category_slug}|{}", direction.slug),
                &input_hash,
                &serde_json::to_string(&input).map_err(|error| mapping_error(error.to_string()))?,
            )? {
                write_json(
                    &output_directory.join(format!("{}.json", safe_filename(&job_id))),
                    &input,
                )?;
                exported += 1;
            } else {
                reused += 1;
            }
        }
    }
    Ok(ExportReport {
        run_id,
        stage: "applicability".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        exported,
        reused,
        output_directory: output_directory.to_string_lossy().into_owned(),
    })
}

fn export_ranking_jobs(
    path: &Path,
    run_id: i64,
    partition_key: Option<&str>,
) -> Result<ExportReport, AppError> {
    let connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let output_directory = work_directory.join("ranking").join("input");
    fs::create_dir_all(&output_directory).map_err(|error| mapping_error(error.to_string()))?;
    let scopes = generated_direction_scopes(&connection, run_id, partition_key)?;
    let task = "Order the supplied synsets from the direction's low pole to its high pole. Use tied groups where meanings are indistinguishable. Account for every supplied synset in orderedGroups or excluded. Return at least two ordered groups when the definitions support a useful contrast; otherwise place all senses in one tied group or exclude them so the direction can be recorded as unusable for this category.";
    let mut exported = 0;
    let mut reused = 0;
    let mut categories_with_directions = BTreeSet::new();
    let mut categories_with_rankings = BTreeSet::new();
    for (category_slug, direction) in scopes {
        categories_with_directions.insert(category_slug.clone());
        let included = included_participants(&connection, run_id, &category_slug, &direction.slug)?;
        if included.len() < 2 {
            continue;
        }
        categories_with_rankings.insert(category_slug.clone());
        let anchors: Vec<String> = included
            .iter()
            .take(4)
            .map(|synset| synset.id.clone())
            .collect();
        let job_id = format!("ranking:{category_slug}:{}:0000", direction.slug);
        let payload = RankingHashPayload {
            schema_version: MAPPING_SCHEMA_VERSION,
            run_id,
            job_id: &job_id,
            task,
            category_slug: &category_slug,
            direction: &direction,
            anchors: &anchors,
            synsets: &included,
        };
        let input_hash = hash_bytes(
            &serde_json::to_vec(&payload).map_err(|error| mapping_error(error.to_string()))?,
        );
        let subject_id = format!("{category_slug}|{}", direction.slug);
        reset_obsolete_ranking_jobs(
            &connection,
            run_id,
            &category_slug,
            &direction.slug,
            &subject_id,
            &job_id,
            &input_hash,
        )?;
        let input = RankingJobInput {
            schema_version: MAPPING_SCHEMA_VERSION,
            run_id,
            job_id: job_id.clone(),
            input_hash: input_hash.clone(),
            task: task.to_owned(),
            category_slug: category_slug.clone(),
            direction: direction.clone(),
            anchors,
            synsets: included,
        };
        if store_exported_job(
            &connection,
            run_id,
            &job_id,
            "ranking",
            partition_key.unwrap_or("generated"),
            &subject_id,
            &input_hash,
            &serde_json::to_string(&input).map_err(|error| mapping_error(error.to_string()))?,
        )? {
            write_json(
                &output_directory.join(format!("{}.json", safe_filename(&job_id))),
                &input,
            )?;
            exported += 1;
        } else {
            reused += 1;
        }
    }
    for category_slug in categories_with_directions.difference(&categories_with_rankings) {
        let unfinished_applicability: i64 = connection.query_row(
            "SELECT COUNT(*) FROM mapping_jobs
             WHERE generation_run_id = ?1 AND stage = 'applicability'
               AND subject_id LIKE ?2
               AND status NOT IN ('succeeded', 'needs_review')",
            params![run_id, format!("{category_slug}|%")],
            |row| row.get(0),
        )?;
        if unfinished_applicability == 0 {
            mark_category_terminal(
                &connection,
                run_id,
                category_slug,
                "insufficient_members",
                "fewer than two applicable synsets remained in every direction",
            )?;
        }
    }
    Ok(ExportReport {
        run_id,
        stage: "ranking".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        exported,
        reused,
        output_directory: output_directory.to_string_lossy().into_owned(),
    })
}

#[allow(clippy::too_many_arguments)]
fn reset_obsolete_ranking_jobs(
    connection: &Connection,
    run_id: i64,
    category_slug: &str,
    direction_slug: &str,
    subject_id: &str,
    expected_job_id: &str,
    expected_input_hash: &str,
) -> Result<(), AppError> {
    let existing: Vec<(String, String, String)> = {
        let mut statement = connection.prepare(
            "SELECT job_id, input_hash, status FROM mapping_jobs
             WHERE generation_run_id = ?1 AND stage = 'ranking' AND subject_id = ?2
             ORDER BY job_id",
        )?;
        statement
            .query_map(params![run_id, subject_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<_, _>>()?
    };
    if existing.is_empty()
        || (existing.len() == 1
            && existing[0].0 == expected_job_id
            && existing[0].1 == expected_input_hash
            && existing[0].2 != "quarantined")
    {
        return Ok(());
    }
    connection.execute(
        "DELETE FROM mapping_rank_constraints
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND direction_slug = ?3",
        params![run_id, category_slug, direction_slug],
    )?;
    connection.execute(
        "DELETE FROM mapping_rank_ties
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND direction_slug = ?3",
        params![run_id, category_slug, direction_slug],
    )?;
    connection.execute(
        "DELETE FROM generated_rankings
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND direction_slug = ?3",
        params![run_id, category_slug, direction_slug],
    )?;
    let remaining_rankings: i64 = connection.query_row(
        "SELECT COUNT(*) FROM generated_rankings
         WHERE generation_run_id = ?1 AND category_slug = ?2",
        params![run_id, category_slug],
        |row| row.get(0),
    )?;
    if remaining_rankings == 0 {
        connection.execute(
            "UPDATE mapping_candidates SET status = 'candidate'
             WHERE generation_run_id = ?1 AND status = 'enriched'
               AND candidate_id IN (
                   SELECT candidate_id FROM generated_category_candidates
                   WHERE generation_run_id = ?1 AND category_slug = ?2
               )",
            params![run_id, category_slug],
        )?;
        connection.execute(
            "UPDATE mapping_synset_accounting SET terminal_status = 'candidate', reason = NULL
             WHERE generation_run_id = ?1 AND terminal_status = 'enriched'
               AND candidate_id IN (
                   SELECT candidate_id FROM generated_category_candidates
                   WHERE generation_run_id = ?1 AND category_slug = ?2
               )",
            params![run_id, category_slug],
        )?;
    }
    connection.execute(
        "DELETE FROM mapping_jobs
         WHERE generation_run_id = ?1 AND stage = 'ranking' AND subject_id = ?2",
        params![run_id, subject_id],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn store_exported_job(
    connection: &Connection,
    run_id: i64,
    job_id: &str,
    stage: &str,
    partition_key: &str,
    subject_id: &str,
    input_hash: &str,
    input_json: &str,
) -> Result<bool, AppError> {
    let existing = connection
        .query_row(
            "SELECT input_hash, status FROM mapping_jobs
             WHERE generation_run_id = ?1 AND job_id = ?2",
            params![run_id, job_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    if existing.as_ref().is_some_and(|(hash, status)| {
        (hash == input_hash && matches!(status.as_str(), "succeeded" | "needs_review"))
            || (stage == "direction" && matches!(status.as_str(), "succeeded" | "needs_review"))
    }) {
        return Ok(false);
    }
    connection.execute(
        "INSERT INTO mapping_jobs
             (generation_run_id, job_id, stage, partition_key, subject_id,
              input_hash, status, input_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'exported', ?7)
         ON CONFLICT(generation_run_id, job_id) DO UPDATE SET
             stage = excluded.stage,
             partition_key = excluded.partition_key,
             subject_id = excluded.subject_id,
             input_hash = excluded.input_hash,
             status = 'exported',
             input_json = excluded.input_json,
             output_json = NULL,
             error_text = NULL,
             updated_at = CURRENT_TIMESTAMP",
        params![
            run_id,
            job_id,
            stage,
            partition_key,
            subject_id,
            input_hash,
            input_json,
        ],
    )?;
    Ok(true)
}

fn generated_categories_for_partition(
    connection: &Connection,
    run_id: i64,
    partition_key: Option<&str>,
) -> Result<Vec<CategoryJobCategory>, AppError> {
    let mut sql = "SELECT DISTINCT category.slug, category.name, COALESCE(category.description, '')
                   FROM generated_categories category
                   JOIN generated_category_candidates link
                     ON link.generation_run_id = category.generation_run_id
                    AND link.category_slug = category.slug
                   JOIN mapping_candidates candidate
                     ON candidate.generation_run_id = link.generation_run_id
                    AND candidate.candidate_id = link.candidate_id
                   WHERE category.generation_run_id = ?1"
        .to_owned();
    if partition_key.is_some() {
        sql.push_str(" AND candidate.partition_key = ?2");
    }
    sql.push_str(" ORDER BY category.slug");
    let mut statement = connection.prepare(&sql)?;
    let mapper = |row: &rusqlite::Row<'_>| {
        Ok(CategoryJobCategory {
            slug: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
        })
    };
    if let Some(partition) = partition_key {
        Ok(statement
            .query_map(params![run_id, partition], mapper)?
            .collect::<Result<_, _>>()?)
    } else {
        Ok(statement
            .query_map([run_id], mapper)?
            .collect::<Result<_, _>>()?)
    }
}

fn generated_category_representatives(
    connection: &Connection,
    run_id: i64,
    category_slug: &str,
    limit: usize,
) -> Result<Vec<SynsetSummary>, AppError> {
    Ok(
        generated_category_members(connection, run_id, category_slug)?
            .into_iter()
            .take(limit)
            .collect(),
    )
}

fn generated_category_members(
    connection: &Connection,
    run_id: i64,
    category_slug: &str,
) -> Result<Vec<SynsetSummary>, AppError> {
    let mut statement = connection.prepare(
        "SELECT DISTINCT synset.id, synset.source_synset_id, COALESCE(synset.definition, '')
         FROM generated_category_candidates category_candidate
         JOIN mapping_synset_accounting accounting
           ON accounting.generation_run_id = category_candidate.generation_run_id
          AND accounting.candidate_id = category_candidate.candidate_id
         JOIN synsets synset ON synset.id = accounting.synset_id
         WHERE category_candidate.generation_run_id = ?1
           AND category_candidate.category_slug = ?2
         ORDER BY synset.source_synset_id",
    )?;
    let rows = statement.query_map(params![run_id, category_slug], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut summaries = Vec::new();
    for row in rows {
        let (internal_id, id, definition) = row?;
        summaries.push(SynsetSummary {
            id,
            definition,
            lemmas: synset_lemmas(connection, internal_id)?,
        });
    }
    Ok(summaries)
}

fn synset_lemmas(connection: &Connection, synset_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT DISTINCT word.lemma
         FROM sense_synsets membership
         JOIN senses sense ON sense.id = membership.sense_id
         JOIN words word ON word.id = sense.word_id
         WHERE membership.synset_id = ?1
         ORDER BY word.normalized_lemma",
    )?;
    Ok(statement
        .query_map([synset_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

fn direction_registry(
    connection: &Connection,
    run_id: i64,
) -> Result<Vec<DirectionRegistryItem>, AppError> {
    let mut items = Vec::new();
    let mut manual = connection.prepare(
        "SELECT slug, name, kind, low_label, high_label, description
         FROM directions ORDER BY slug",
    )?;
    items.extend(
        manual
            .query_map([], direction_registry_row)?
            .collect::<Result<Vec<_>, _>>()?,
    );
    let mut generated = connection.prepare(
        "SELECT slug, name, kind, low_label, high_label, description
         FROM generated_directions WHERE generation_run_id = ?1 ORDER BY slug",
    )?;
    for item in generated.query_map([run_id], direction_registry_row)? {
        let item = item?;
        if !items.iter().any(|existing| existing.slug == item.slug) {
            items.push(item);
        }
    }
    items.sort_by(|left, right| left.slug.cmp(&right.slug));
    Ok(items)
}

fn direction_registry_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DirectionRegistryItem> {
    Ok(DirectionRegistryItem {
        slug: row.get(0)?,
        name: row.get(1)?,
        kind: row.get(2)?,
        low_label: row.get(3)?,
        high_label: row.get(4)?,
        description: row.get(5)?,
    })
}

fn generated_direction_scopes(
    connection: &Connection,
    run_id: i64,
    partition_key: Option<&str>,
) -> Result<Vec<(String, DirectionRegistryItem)>, AppError> {
    let mut sql = "SELECT DISTINCT binding.category_slug,
                          direction.slug, direction.name, direction.kind,
                          direction.low_label, direction.high_label, direction.description
                   FROM generated_category_directions binding
                   JOIN generated_directions direction
                     ON direction.generation_run_id = binding.generation_run_id
                    AND direction.slug = binding.direction_slug
                   JOIN generated_category_candidates link
                     ON link.generation_run_id = binding.generation_run_id
                    AND link.category_slug = binding.category_slug
                   JOIN mapping_candidates candidate
                     ON candidate.generation_run_id = link.generation_run_id
                    AND candidate.candidate_id = link.candidate_id
                   WHERE binding.generation_run_id = ?1"
        .to_owned();
    if partition_key.is_some() {
        sql.push_str(" AND candidate.partition_key = ?2");
    }
    sql.push_str(" ORDER BY binding.category_slug, direction.slug");
    let mut statement = connection.prepare(&sql)?;
    let mapper = |row: &rusqlite::Row<'_>| {
        Ok((
            row.get::<_, String>(0)?,
            DirectionRegistryItem {
                slug: row.get(1)?,
                name: row.get(2)?,
                kind: row.get(3)?,
                low_label: row.get(4)?,
                high_label: row.get(5)?,
                description: row.get(6)?,
            },
        ))
    };
    if let Some(partition) = partition_key {
        Ok(statement
            .query_map(params![run_id, partition], mapper)?
            .collect::<Result<_, _>>()?)
    } else {
        Ok(statement
            .query_map([run_id], mapper)?
            .collect::<Result<_, _>>()?)
    }
}

fn included_participants(
    connection: &Connection,
    run_id: i64,
    category_slug: &str,
    direction_slug: &str,
) -> Result<Vec<SynsetSummary>, AppError> {
    let mut statement = connection.prepare(
        "SELECT synset.id, synset.source_synset_id, COALESCE(synset.definition, '')
         FROM mapping_direction_participants participant
         JOIN synsets synset ON synset.id = participant.synset_id
         WHERE participant.generation_run_id = ?1
           AND participant.category_slug = ?2
           AND participant.direction_slug = ?3
           AND participant.status = 'included'
         ORDER BY synset.source_synset_id",
    )?;
    let rows = statement.query_map(params![run_id, category_slug, direction_slug], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut summaries = Vec::new();
    for row in rows {
        let (internal_id, id, definition) = row?;
        summaries.push(SynsetSummary {
            id,
            definition,
            lemmas: synset_lemmas(connection, internal_id)?,
        });
    }
    Ok(summaries)
}

fn candidate_source_ids(
    connection: &Connection,
    run_id: i64,
    candidate_id: &str,
) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT synset.source_synset_id
         FROM mapping_synset_accounting accounting
         JOIN synsets synset ON synset.id = accounting.synset_id
         WHERE accounting.generation_run_id = ?1 AND accounting.candidate_id = ?2
         ORDER BY synset.source_synset_id",
    )?;
    Ok(statement
        .query_map(params![run_id, candidate_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("sha256:{:x}", hasher.finalize())
}

fn import_outputs(
    path: &Path,
    run_id: i64,
    stage: &str,
    input_directory: Option<&Path>,
    partition_key: Option<&str>,
) -> Result<ImportReport, AppError> {
    match stage {
        "category" => import_category_outputs(path, run_id, input_directory, partition_key),
        "direction" => import_direction_outputs(path, run_id, input_directory, partition_key),
        "applicability" => {
            import_applicability_outputs(path, run_id, input_directory, partition_key)
        }
        "ranking" => import_ranking_outputs(path, run_id, input_directory, partition_key),
        other => Err(mapping_error(format!("unknown mapping stage {other:?}"))),
    }
}

fn import_category_outputs(
    path: &Path,
    run_id: i64,
    input_directory: Option<&Path>,
    partition_key: Option<&str>,
) -> Result<ImportReport, AppError> {
    let mut connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    let directory = input_directory
        .map(Path::to_path_buf)
        .unwrap_or_else(|| work_directory.join("category").join("output"));
    let paths =
        json_files_for_partition(&connection, run_id, "category", &directory, partition_key)?;
    let mut imported = 0;
    let mut quarantined = 0;
    let mut needs_review = 0;
    for output_path in paths {
        let bytes = fs::read(&output_path).map_err(|error| mapping_error(error.to_string()))?;
        let value: serde_json::Value = match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(_) => {
                quarantined += 1;
                continue;
            }
        };
        let job_id = value
            .get("jobId")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let output: CategoryDecisionOutput = match serde_json::from_value(value) {
            Ok(output) => output,
            Err(error) => {
                if let Some(job_id) = job_id {
                    quarantine_job(&connection, run_id, &job_id, &error.to_string())?;
                }
                quarantined += 1;
                continue;
            }
        };
        match import_category_output(&mut connection, run_id, &output) {
            Ok(review) => {
                imported += 1;
                needs_review += usize::from(review);
            }
            Err(error) => {
                quarantine_job(&connection, run_id, &output.job_id, &error.to_string())?;
                quarantined += 1;
            }
        }
    }
    Ok(ImportReport {
        run_id,
        stage: "category".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        imported,
        quarantined,
        needs_review,
    })
}

fn import_direction_outputs(
    path: &Path,
    run_id: i64,
    input_directory: Option<&Path>,
    partition_key: Option<&str>,
) -> Result<ImportReport, AppError> {
    let mut connection = open_connection(path)?;
    let directory = output_directory(&connection, run_id, "direction", input_directory)?;
    let mut report = ImportReport {
        run_id,
        stage: "direction".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        imported: 0,
        quarantined: 0,
        needs_review: 0,
    };
    for output_path in
        json_files_for_partition(&connection, run_id, "direction", &directory, partition_key)?
    {
        let (job_id, output) = match parse_output::<DirectionDecisionOutput>(&output_path) {
            Ok(output) => (Some(output.job_id.clone()), output),
            Err((job_id, error)) => {
                if let Some(job_id) = job_id {
                    quarantine_job(&connection, run_id, &job_id, &error)?;
                }
                report.quarantined += 1;
                continue;
            }
        };
        match import_direction_output(&mut connection, run_id, &output) {
            Ok(review) => {
                report.imported += 1;
                report.needs_review += usize::from(review);
            }
            Err(error) => {
                if let Some(job_id) = job_id {
                    quarantine_job(&connection, run_id, &job_id, &error.to_string())?;
                }
                report.quarantined += 1;
            }
        }
    }
    Ok(report)
}

fn import_applicability_outputs(
    path: &Path,
    run_id: i64,
    input_directory: Option<&Path>,
    partition_key: Option<&str>,
) -> Result<ImportReport, AppError> {
    let mut connection = open_connection(path)?;
    let directory = output_directory(&connection, run_id, "applicability", input_directory)?;
    let mut report = ImportReport {
        run_id,
        stage: "applicability".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        imported: 0,
        quarantined: 0,
        needs_review: 0,
    };
    for output_path in json_files_for_partition(
        &connection,
        run_id,
        "applicability",
        &directory,
        partition_key,
    )? {
        let output = match parse_output::<ApplicabilityDecisionOutput>(&output_path) {
            Ok(output) => output,
            Err((job_id, error)) => {
                if let Some(job_id) = job_id {
                    quarantine_job(&connection, run_id, &job_id, &error)?;
                }
                report.quarantined += 1;
                continue;
            }
        };
        match import_applicability_output(&mut connection, run_id, &output) {
            Ok(review) => {
                report.imported += 1;
                report.needs_review += usize::from(review);
            }
            Err(error) => {
                quarantine_job(&connection, run_id, &output.job_id, &error.to_string())?;
                report.quarantined += 1;
            }
        }
    }
    Ok(report)
}

fn import_ranking_outputs(
    path: &Path,
    run_id: i64,
    input_directory: Option<&Path>,
    partition_key: Option<&str>,
) -> Result<ImportReport, AppError> {
    let mut connection = open_connection(path)?;
    let directory = output_directory(&connection, run_id, "ranking", input_directory)?;
    let mut report = ImportReport {
        run_id,
        stage: "ranking".to_owned(),
        partition_key: partition_key.map(str::to_owned),
        imported: 0,
        quarantined: 0,
        needs_review: 0,
    };
    for output_path in
        json_files_for_partition(&connection, run_id, "ranking", &directory, partition_key)?
    {
        let output = match parse_output::<RankingDecisionOutput>(&output_path) {
            Ok(output) => output,
            Err((job_id, error)) => {
                if let Some(job_id) = job_id {
                    quarantine_job(&connection, run_id, &job_id, &error)?;
                }
                report.quarantined += 1;
                continue;
            }
        };
        match import_ranking_output(&mut connection, run_id, &output) {
            Ok(()) => report.imported += 1,
            Err(error) => {
                quarantine_job(&connection, run_id, &output.job_id, &error.to_string())?;
                report.quarantined += 1;
            }
        }
    }
    Ok(report)
}

fn output_directory(
    connection: &Connection,
    run_id: i64,
    stage: &str,
    override_directory: Option<&Path>,
) -> Result<PathBuf, AppError> {
    Ok(override_directory.map(Path::to_path_buf).unwrap_or(
        run_work_directory(connection, run_id)?
            .join(stage)
            .join("output"),
    ))
}

fn json_files_for_partition(
    connection: &Connection,
    run_id: i64,
    stage: &str,
    directory: &Path,
    partition_key: Option<&str>,
) -> Result<Vec<PathBuf>, AppError> {
    let mut sql = "SELECT job_id FROM mapping_jobs
                   WHERE generation_run_id = ?1 AND stage = ?2
                     AND status IN ('exported', 'quarantined', 'needs_review')"
        .to_owned();
    if partition_key.is_some() {
        sql.push_str(" AND partition_key = ?3");
    }
    sql.push_str(" ORDER BY job_id");
    let mut statement = connection.prepare(&sql)?;
    let job_ids = if let Some(partition_key) = partition_key {
        statement
            .query_map(params![run_id, stage, partition_key], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        statement
            .query_map(params![run_id, stage], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(job_ids
        .into_iter()
        .map(|job_id| directory.join(format!("{}.json", safe_filename(&job_id))))
        .filter(|path| path.is_file())
        .collect())
}

fn parse_output<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, (Option<String>, String)> {
    let bytes = fs::read(path).map_err(|error| (None, error.to_string()))?;
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|error| (None, error.to_string()))?;
    let job_id = value
        .get("jobId")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    serde_json::from_value(value).map_err(|error| (job_id, error.to_string()))
}

fn import_direction_output(
    connection: &mut Connection,
    run_id: i64,
    output: &DirectionDecisionOutput,
) -> Result<bool, AppError> {
    validate_output_header(
        connection,
        run_id,
        &output.job_id,
        &output.input_hash,
        "direction",
    )?;
    if output.schema_version != MAPPING_SCHEMA_VERSION || output.run_id != run_id {
        return Err(mapping_error("output schema or run ID does not match"));
    }
    if output.directions.len() > 2 {
        return Err(mapping_error(
            "direction output may contain at most two directions",
        ));
    }
    let category_slug = connection.query_row(
        "SELECT subject_id FROM mapping_jobs WHERE generation_run_id = ?1 AND job_id = ?2",
        params![run_id, output.job_id],
        |row| row.get::<_, String>(0),
    )?;
    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM mapping_direction_proposals
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND status = 'pending'",
        params![run_id, category_slug],
    )?;
    transaction.execute(
        "DELETE FROM generated_category_directions
         WHERE generation_run_id = ?1 AND category_slug = ?2",
        params![run_id, category_slug],
    )?;
    let needs_review = match output.outcome.as_str() {
        "accepted" => {
            if output.directions.is_empty() {
                return Err(mapping_error(
                    "accepted direction output must contain a direction",
                ));
            }
            let mut proposed_new_direction = false;
            for direction in &output.directions {
                validate_direction_proposal(&transaction, direction)?;
                let slug = normalize_slug(&direction.slug)?;
                let registered = registered_direction(&transaction, run_id, &slug)?;
                if registered.is_none() {
                    proposed_new_direction = true;
                    transaction.execute(
                        "INSERT INTO mapping_direction_proposals
                             (generation_run_id, category_slug, slug, name, kind,
                              low_label, high_label, description, inherit_to_children,
                              priority, confidence, status, provenance_json)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                                 'pending', ?12)
                         ON CONFLICT(generation_run_id, category_slug, slug) DO UPDATE SET
                             name = excluded.name, kind = excluded.kind,
                             low_label = excluded.low_label, high_label = excluded.high_label,
                             description = excluded.description,
                             inherit_to_children = excluded.inherit_to_children,
                             priority = excluded.priority, confidence = excluded.confidence,
                             status = 'pending', provenance_json = excluded.provenance_json",
                        params![
                            run_id,
                            category_slug,
                            slug,
                            direction.name,
                            direction.kind,
                            direction.low_label,
                            direction.high_label,
                            direction.description,
                            i64::from(direction.inherit_to_children),
                            direction.priority,
                            direction.confidence,
                            serde_json::to_string(output)
                                .map_err(|error| mapping_error(error.to_string()))?,
                        ],
                    )?;
                    continue;
                }
                let registered = registered.expect("checked above");
                transaction.execute(
                    "INSERT INTO generated_directions
                         (generation_run_id, slug, name, kind, low_label, high_label,
                          description, confidence, provenance_json)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT(generation_run_id, slug) DO UPDATE SET
                         name = excluded.name, kind = excluded.kind,
                         low_label = excluded.low_label, high_label = excluded.high_label,
                         description = excluded.description, confidence = excluded.confidence,
                         provenance_json = excluded.provenance_json",
                    params![
                        run_id,
                        slug,
                        registered.name,
                        registered.kind,
                        registered.low_label,
                        registered.high_label,
                        registered.description,
                        direction.confidence,
                        serde_json::to_string(output)
                            .map_err(|error| mapping_error(error.to_string()))?,
                    ],
                )?;
                transaction.execute(
                    "INSERT INTO generated_category_directions
                         (generation_run_id, category_slug, direction_slug,
                          inherit_to_children, priority, confidence)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT(generation_run_id, category_slug, direction_slug) DO UPDATE SET
                         inherit_to_children = excluded.inherit_to_children,
                         priority = excluded.priority,
                         confidence = excluded.confidence",
                    params![
                        run_id,
                        category_slug,
                        slug,
                        i64::from(direction.inherit_to_children),
                        direction.priority,
                        direction.confidence,
                    ],
                )?;
            }
            proposed_new_direction
        }
        "not_comparable" | "needs_review" => {
            let status = output.outcome.as_str();
            transaction.execute(
                "UPDATE mapping_candidates SET status = ?3
                 WHERE generation_run_id = ?1 AND candidate_id IN (
                     SELECT candidate_id FROM generated_category_candidates
                     WHERE generation_run_id = ?1 AND category_slug = ?2
                 )",
                params![run_id, category_slug, status],
            )?;
            transaction.execute(
                "UPDATE mapping_synset_accounting SET terminal_status = ?3, reason = ?4
                 WHERE generation_run_id = ?1 AND candidate_id IN (
                     SELECT candidate_id FROM generated_category_candidates
                     WHERE generation_run_id = ?1 AND category_slug = ?2
                 )",
                params![run_id, category_slug, status, output.reason],
            )?;
            status == "needs_review"
        }
        _ => return Err(mapping_error("direction outcome is not allowed")),
    };
    finish_job(
        &transaction,
        run_id,
        &output.job_id,
        if needs_review {
            "needs_review"
        } else {
            "succeeded"
        },
        output,
    )?;
    transaction.commit()?;
    Ok(needs_review)
}

fn registered_direction(
    connection: &Connection,
    run_id: i64,
    slug: &str,
) -> Result<Option<DirectionRegistryItem>, AppError> {
    let base = connection
        .query_row(
            "SELECT slug, name, kind, low_label, high_label, description
             FROM directions WHERE slug = ?1",
            [slug],
            direction_registry_row,
        )
        .optional()?;
    if base.is_some() {
        return Ok(base);
    }
    Ok(connection
        .query_row(
            "SELECT slug, name, kind, low_label, high_label, description
             FROM generated_directions WHERE generation_run_id = ?1 AND slug = ?2",
            params![run_id, slug],
            direction_registry_row,
        )
        .optional()?)
}

fn validate_direction_proposal(
    connection: &Connection,
    direction: &DirectionProposal,
) -> Result<(), AppError> {
    if !matches!(direction.kind.as_str(), "ordered" | "bipolar" | "typed") {
        return Err(mapping_error("direction kind is invalid"));
    }
    if matches!(direction.kind.as_str(), "ordered" | "bipolar")
        && (direction.low_label.as_deref().unwrap_or("").is_empty()
            || direction.high_label.as_deref().unwrap_or("").is_empty())
    {
        return Err(mapping_error(
            "ordered and bipolar directions require low and high labels",
        ));
    }
    if !(0.0..=1.0).contains(&direction.confidence) {
        return Err(mapping_error(
            "direction confidence must be between 0 and 1",
        ));
    }
    let slug = normalize_slug(&direction.slug)?;
    if let Some(existing_kind) = connection
        .query_row(
            "SELECT kind FROM directions WHERE slug = ?1",
            [slug],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        && existing_kind != direction.kind
    {
        return Err(mapping_error(
            "a registry direction cannot be reused with a different kind",
        ));
    }
    Ok(())
}

fn import_applicability_output(
    connection: &mut Connection,
    run_id: i64,
    output: &ApplicabilityDecisionOutput,
) -> Result<bool, AppError> {
    validate_output_header(
        connection,
        run_id,
        &output.job_id,
        &output.input_hash,
        "applicability",
    )?;
    if output.schema_version != MAPPING_SCHEMA_VERSION || output.run_id != run_id {
        return Err(mapping_error("output schema or run ID does not match"));
    }
    if !(0.0..=1.0).contains(&output.confidence) {
        return Err(mapping_error(
            "applicability confidence must be between 0 and 1",
        ));
    }
    let input: ApplicabilityJobInput = job_input(connection, run_id, &output.job_id)?;
    let allowed: HashSet<String> = input.synsets.iter().map(|item| item.id.clone()).collect();
    let excluded_ids: Vec<String> = output
        .excluded
        .iter()
        .map(|item| item.synset_id.clone())
        .collect();
    validate_complete_accounting(
        &allowed,
        [&output.included, &excluded_ids, &output.needs_review],
    )?;
    let transaction = connection.transaction()?;
    for synset_id in &output.included {
        stage_participant(
            &transaction,
            run_id,
            &input.category_slug,
            &input.direction.slug,
            synset_id,
            "included",
            None,
            output.confidence,
        )?;
    }
    for exclusion in &output.excluded {
        stage_participant(
            &transaction,
            run_id,
            &input.category_slug,
            &input.direction.slug,
            &exclusion.synset_id,
            "excluded",
            Some(&exclusion.reason),
            output.confidence,
        )?;
    }
    for synset_id in &output.needs_review {
        stage_participant(
            &transaction,
            run_id,
            &input.category_slug,
            &input.direction.slug,
            synset_id,
            "needs_review",
            Some("ambiguous applicability"),
            output.confidence,
        )?;
        transaction.execute(
            "UPDATE mapping_synset_accounting
             SET terminal_status = 'needs_review',
                 reason = 'ambiguous direction applicability'
             WHERE generation_run_id = ?1
               AND synset_id = (SELECT id FROM synsets WHERE source_synset_id = ?2)
               AND terminal_status = 'candidate'",
            params![run_id, synset_id],
        )?;
    }
    transaction.execute(
        "UPDATE mapping_synset_accounting
         SET terminal_status = CASE WHEN EXISTS (
                 SELECT 1 FROM mapping_candidates candidate
                 WHERE candidate.generation_run_id = mapping_synset_accounting.generation_run_id
                   AND candidate.candidate_id = mapping_synset_accounting.candidate_id
                   AND candidate.status = 'enriched'
             ) THEN 'enriched' ELSE 'candidate' END,
             reason = CASE WHEN EXISTS (
                 SELECT 1 FROM mapping_candidates candidate
                 WHERE candidate.generation_run_id = mapping_synset_accounting.generation_run_id
                   AND candidate.candidate_id = mapping_synset_accounting.candidate_id
                   AND candidate.status = 'enriched'
             ) THEN 'accepted generated ranking' ELSE NULL END
         WHERE generation_run_id = ?1
           AND reason = 'ambiguous direction applicability'
           AND candidate_id IN (
               SELECT candidate_id FROM generated_category_candidates
               WHERE generation_run_id = ?1 AND category_slug = ?2
           )
           AND NOT EXISTS (
               SELECT 1 FROM mapping_direction_participants participant
               WHERE participant.generation_run_id = ?1
                 AND participant.synset_id = mapping_synset_accounting.synset_id
                 AND participant.status = 'needs_review'
           )",
        params![run_id, input.category_slug],
    )?;
    let review = !output.needs_review.is_empty();
    finish_job(
        &transaction,
        run_id,
        &output.job_id,
        if review { "needs_review" } else { "succeeded" },
        output,
    )?;
    transaction.commit()?;
    Ok(review)
}

fn mark_category_terminal(
    connection: &Connection,
    run_id: i64,
    category_slug: &str,
    status: &str,
    reason: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE mapping_candidates SET status = ?3
         WHERE generation_run_id = ?1 AND status = 'candidate'
           AND candidate_id IN (
               SELECT candidate_id FROM generated_category_candidates
               WHERE generation_run_id = ?1 AND category_slug = ?2
           )",
        params![run_id, category_slug, status],
    )?;
    connection.execute(
        "UPDATE mapping_synset_accounting SET terminal_status = ?3, reason = ?4
         WHERE generation_run_id = ?1 AND terminal_status = 'candidate'
           AND candidate_id IN (
               SELECT candidate_id FROM generated_category_candidates
               WHERE generation_run_id = ?1 AND category_slug = ?2
           )",
        params![run_id, category_slug, status, reason],
    )?;
    Ok(())
}

fn review_direction(
    path: &Path,
    run_id: i64,
    category_slug: &str,
    direction_slug: &str,
    decision: &str,
) -> Result<DirectionReviewReport, AppError> {
    if !matches!(decision, "approve" | "reject") {
        return Err(mapping_error(
            "direction review decision must be approve or reject",
        ));
    }
    let mut connection = open_connection(path)?;
    let transaction = connection.transaction()?;
    let proposal = transaction
        .query_row(
            "SELECT name, kind, low_label, high_label, description,
                    inherit_to_children, priority, confidence, provenance_json
             FROM mapping_direction_proposals
             WHERE generation_run_id = ?1 AND category_slug = ?2 AND slug = ?3
               AND status = 'pending'",
            params![run_id, category_slug, direction_slug],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<f64>>(7)?,
                    row.get::<_, String>(8)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| mapping_error("pending direction proposal was not found"))?;
    if decision == "approve" {
        transaction.execute(
            "INSERT INTO generated_directions
                 (generation_run_id, slug, name, kind, low_label, high_label,
                  description, confidence, provenance_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(generation_run_id, slug) DO UPDATE SET
                 name = excluded.name, kind = excluded.kind,
                 low_label = excluded.low_label, high_label = excluded.high_label,
                 description = excluded.description, confidence = excluded.confidence,
                 provenance_json = excluded.provenance_json",
            params![
                run_id,
                direction_slug,
                proposal.0,
                proposal.1,
                proposal.2,
                proposal.3,
                proposal.4,
                proposal.7,
                proposal.8,
            ],
        )?;
        transaction.execute(
            "INSERT INTO generated_category_directions
                 (generation_run_id, category_slug, direction_slug,
                  inherit_to_children, priority, confidence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(generation_run_id, category_slug, direction_slug) DO UPDATE SET
                 inherit_to_children = excluded.inherit_to_children,
                 priority = excluded.priority, confidence = excluded.confidence",
            params![
                run_id,
                category_slug,
                direction_slug,
                proposal.5,
                proposal.6,
                proposal.7,
            ],
        )?;
    }
    transaction.execute(
        "UPDATE mapping_direction_proposals SET status = ?4
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND slug = ?3",
        params![
            run_id,
            category_slug,
            direction_slug,
            if decision == "approve" {
                "approved"
            } else {
                "rejected"
            },
        ],
    )?;
    let remaining_pending: i64 = transaction.query_row(
        "SELECT COUNT(*) FROM mapping_direction_proposals
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND status = 'pending'",
        params![run_id, category_slug],
        |row| row.get(0),
    )?;
    if remaining_pending == 0 {
        transaction.execute(
            "UPDATE mapping_jobs SET status = 'succeeded', updated_at = CURRENT_TIMESTAMP
             WHERE generation_run_id = ?1 AND stage = 'direction' AND subject_id = ?2
               AND status = 'needs_review'",
            params![run_id, category_slug],
        )?;
        let accepted_directions: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM generated_category_directions
             WHERE generation_run_id = ?1 AND category_slug = ?2",
            params![run_id, category_slug],
            |row| row.get(0),
        )?;
        if accepted_directions == 0 {
            mark_category_terminal(
                &transaction,
                run_id,
                category_slug,
                "not_comparable",
                "all proposed directions were rejected during review",
            )?;
        }
    }
    transaction.commit()?;
    Ok(DirectionReviewReport {
        run_id,
        category_slug: category_slug.to_owned(),
        direction_slug: direction_slug.to_owned(),
        decision: decision.to_owned(),
        remaining_pending,
    })
}

fn hold_unprocessed_candidates(
    path: &Path,
    run_id: i64,
    kept_partition: &str,
) -> Result<HoldReport, AppError> {
    let mut connection = open_connection(path)?;
    let run_status = connection
        .query_row(
            "SELECT status FROM generation_runs WHERE id = ?1",
            [run_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .ok_or_else(|| mapping_error(format!("mapping run {run_id} does not exist")))?;
    if matches!(run_status.as_str(), "active" | "superseded") {
        return Err(mapping_error(
            "published mapping runs are immutable; start a new run instead",
        ));
    }
    let partition_exists: bool = connection.query_row(
        "SELECT EXISTS(
             SELECT 1 FROM mapping_candidates
             WHERE generation_run_id = ?1 AND partition_key = ?2
         )",
        params![run_id, kept_partition],
        |row| row.get(0),
    )?;
    if !partition_exists {
        return Err(mapping_error(format!(
            "mapping partition {kept_partition:?} does not exist in run {run_id}"
        )));
    }
    let transaction = connection.transaction()?;
    let held_candidates = transaction.execute(
        "UPDATE mapping_candidates SET status = 'needs_review'
         WHERE generation_run_id = ?1 AND status = 'candidate'
           AND partition_key <> ?2",
        params![run_id, kept_partition],
    )?;
    let held_synsets = transaction.execute(
        "UPDATE mapping_synset_accounting
         SET terminal_status = 'needs_review',
             reason = 'deferred outside the published pilot partition'
         WHERE generation_run_id = ?1 AND terminal_status = 'candidate'
           AND candidate_id IN (
               SELECT candidate_id FROM mapping_candidates
               WHERE generation_run_id = ?1 AND partition_key <> ?2
                 AND status = 'needs_review'
           )",
        params![run_id, kept_partition],
    )?;
    transaction.commit()?;
    Ok(HoldReport {
        run_id,
        kept_partition: kept_partition.to_owned(),
        held_candidates,
        held_synsets,
    })
}

#[allow(clippy::too_many_arguments)]
fn stage_participant(
    transaction: &Transaction<'_>,
    run_id: i64,
    category_slug: &str,
    direction_slug: &str,
    source_synset_id: &str,
    status: &str,
    reason: Option<&str>,
    confidence: f64,
) -> Result<(), AppError> {
    let synset_id = source_synset_internal_id(transaction, source_synset_id)?;
    transaction.execute(
        "INSERT INTO mapping_direction_participants
             (generation_run_id, category_slug, direction_slug, synset_id,
              status, reason, confidence)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(generation_run_id, category_slug, direction_slug, synset_id) DO UPDATE SET
             status = excluded.status, reason = excluded.reason, confidence = excluded.confidence",
        params![
            run_id,
            category_slug,
            direction_slug,
            synset_id,
            status,
            reason,
            confidence,
        ],
    )?;
    Ok(())
}

fn import_ranking_output(
    connection: &mut Connection,
    run_id: i64,
    output: &RankingDecisionOutput,
) -> Result<(), AppError> {
    validate_output_header(
        connection,
        run_id,
        &output.job_id,
        &output.input_hash,
        "ranking",
    )?;
    if output.schema_version != MAPPING_SCHEMA_VERSION || output.run_id != run_id {
        return Err(mapping_error("output schema or run ID does not match"));
    }
    if !(0.0..=1.0).contains(&output.confidence) {
        return Err(mapping_error("ranking confidence must be between 0 and 1"));
    }
    let input: RankingJobInput = job_input(connection, run_id, &output.job_id)?;
    if output.direction_slug != input.direction.slug {
        return Err(mapping_error("ranking direction does not match its job"));
    }
    let allowed: HashSet<String> = input.synsets.iter().map(|item| item.id.clone()).collect();
    let ranked: Vec<String> = output.ordered_groups.iter().flatten().cloned().collect();
    let excluded: Vec<String> = output
        .excluded
        .iter()
        .map(|item| item.synset_id.clone())
        .collect();
    validate_complete_accounting(&allowed, [&ranked, &excluded])?;
    if output.ordered_groups.len() < 2 {
        let transaction = connection.transaction()?;
        for synset in &input.synsets {
            transaction.execute(
                "UPDATE mapping_direction_participants
                 SET status = 'excluded',
                     reason = 'definitions did not support at least two ordered groups'
                 WHERE generation_run_id = ?1 AND category_slug = ?2
                   AND direction_slug = ?3
                   AND synset_id = (SELECT id FROM synsets WHERE source_synset_id = ?4)",
                params![run_id, input.category_slug, input.direction.slug, synset.id,],
            )?;
        }
        finish_job(&transaction, run_id, &output.job_id, "succeeded", output)?;
        transaction.commit()?;
        finalize_category_without_rankings_if_complete(connection, run_id, &input.category_slug)?;
        return Ok(());
    }
    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM mapping_rank_constraints
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![run_id, output.job_id],
    )?;
    transaction.execute(
        "DELETE FROM mapping_rank_ties
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![run_id, output.job_id],
    )?;
    let internal_groups: Vec<Vec<i64>> = output
        .ordered_groups
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|id| source_synset_internal_id(&transaction, id))
                .collect()
        })
        .collect::<Result<_, _>>()?;
    for group in &internal_groups {
        for left_index in 0..group.len() {
            for right_index in (left_index + 1)..group.len() {
                let left = group[left_index].min(group[right_index]);
                let right = group[left_index].max(group[right_index]);
                transaction.execute(
                    "INSERT OR IGNORE INTO mapping_rank_ties
                         (generation_run_id, category_slug, direction_slug,
                          left_synset_id, right_synset_id, job_id)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        run_id,
                        input.category_slug,
                        input.direction.slug,
                        left,
                        right,
                        output.job_id,
                    ],
                )?;
            }
        }
    }
    for lower_index in 0..internal_groups.len() {
        for higher_index in (lower_index + 1)..internal_groups.len() {
            for lower in &internal_groups[lower_index] {
                for higher in &internal_groups[higher_index] {
                    transaction.execute(
                        "INSERT OR IGNORE INTO mapping_rank_constraints
                             (generation_run_id, category_slug, direction_slug,
                              lower_synset_id, higher_synset_id, job_id)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![
                            run_id,
                            input.category_slug,
                            input.direction.slug,
                            lower,
                            higher,
                            output.job_id,
                        ],
                    )?;
                }
            }
        }
    }
    for exclusion in &output.excluded {
        transaction.execute(
            "UPDATE mapping_direction_participants
             SET status = 'excluded', reason = ?5
             WHERE generation_run_id = ?1 AND category_slug = ?2
               AND direction_slug = ?3
               AND synset_id = (SELECT id FROM synsets WHERE source_synset_id = ?4)",
            params![
                run_id,
                input.category_slug,
                input.direction.slug,
                exclusion.synset_id,
                exclusion.reason,
            ],
        )?;
    }
    finish_job(&transaction, run_id, &output.job_id, "succeeded", output)?;
    transaction.commit()?;

    let unfinished: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_jobs
         WHERE generation_run_id = ?1 AND stage = 'ranking' AND subject_id = ?2
           AND status NOT IN ('succeeded', 'needs_review')",
        params![
            run_id,
            format!("{}|{}", input.category_slug, input.direction.slug),
        ],
        |row| row.get(0),
    )?;
    if unfinished == 0 {
        finalize_ranking(
            connection,
            run_id,
            &input.category_slug,
            &input.direction.slug,
        )?;
    }
    Ok(())
}

fn finalize_category_without_rankings_if_complete(
    connection: &Connection,
    run_id: i64,
    category_slug: &str,
) -> Result<(), AppError> {
    let unfinished: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_jobs
         WHERE generation_run_id = ?1 AND stage = 'ranking'
           AND subject_id LIKE ?2 AND status NOT IN ('succeeded', 'needs_review')",
        params![run_id, format!("{category_slug}|%")],
        |row| row.get(0),
    )?;
    if unfinished != 0 {
        return Ok(());
    }
    let rankings: i64 = connection.query_row(
        "SELECT COUNT(*) FROM generated_rankings
         WHERE generation_run_id = ?1 AND category_slug = ?2",
        params![run_id, category_slug],
        |row| row.get(0),
    )?;
    if rankings == 0 {
        mark_category_terminal(
            connection,
            run_id,
            category_slug,
            "not_comparable",
            "accepted directions did not yield a defensible ordering",
        )?;
    }
    Ok(())
}

fn validate_output_header(
    connection: &Connection,
    run_id: i64,
    job_id: &str,
    input_hash: &str,
    stage: &str,
) -> Result<(), AppError> {
    let expected = connection
        .query_row(
            "SELECT input_hash FROM mapping_jobs
             WHERE generation_run_id = ?1 AND job_id = ?2 AND stage = ?3",
            params![run_id, job_id, stage],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .ok_or_else(|| mapping_error(format!("output references an unknown {stage} job")))?;
    if expected != input_hash {
        return Err(mapping_error("output input hash is stale"));
    }
    Ok(())
}

fn job_input<T: for<'de> Deserialize<'de>>(
    connection: &Connection,
    run_id: i64,
    job_id: &str,
) -> Result<T, AppError> {
    let json = connection.query_row(
        "SELECT input_json FROM mapping_jobs
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![run_id, job_id],
        |row| row.get::<_, String>(0),
    )?;
    serde_json::from_str(&json).map_err(|error| mapping_error(error.to_string()))
}

fn validate_complete_accounting<const N: usize>(
    allowed: &HashSet<String>,
    groups: [&Vec<String>; N],
) -> Result<(), AppError> {
    let mut seen = HashSet::new();
    for id in groups.into_iter().flatten() {
        if !allowed.contains(id) {
            return Err(mapping_error(format!(
                "output references synset outside the job: {id}"
            )));
        }
        if !seen.insert(id.clone()) {
            return Err(mapping_error(format!(
                "output accounts for synset more than once: {id}"
            )));
        }
    }
    if &seen != allowed {
        return Err(mapping_error(
            "output does not account for every synset in the job",
        ));
    }
    Ok(())
}

fn source_synset_internal_id(
    connection: &Connection,
    source_synset_id: &str,
) -> Result<i64, AppError> {
    connection
        .query_row(
            "SELECT id FROM synsets WHERE source_synset_id = ?1",
            [source_synset_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| mapping_error(format!("unknown source synset {source_synset_id}")))
}

fn finish_job(
    transaction: &Transaction<'_>,
    run_id: i64,
    job_id: &str,
    status: &str,
    output: &impl Serialize,
) -> Result<(), AppError> {
    let run_model: String = transaction.query_row(
        "SELECT model FROM generation_runs WHERE id = ?1",
        [run_id],
        |row| row.get(0),
    )?;
    if run_model.starts_with("mixed:") {
        let recorded: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM mapping_job_provenance
             WHERE generation_run_id = ?1 AND job_id = ?2",
            params![run_id, job_id],
            |row| row.get(0),
        )?;
        if recorded == 0 {
            return Err(mapping_error(format!(
                "mixed-model job {job_id} has no model provenance"
            )));
        }
    }
    transaction.execute(
        "UPDATE mapping_jobs
         SET status = ?3, attempts = attempts + 1, output_json = ?4,
             error_text = NULL, updated_at = CURRENT_TIMESTAMP
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![
            run_id,
            job_id,
            status,
            serde_json::to_string(output).map_err(|error| mapping_error(error.to_string()))?,
        ],
    )?;
    Ok(())
}

fn finalize_ranking(
    connection: &mut Connection,
    run_id: i64,
    category_slug: &str,
    direction_slug: &str,
) -> Result<(), AppError> {
    let mut participant_statement = connection.prepare(
        "SELECT synset_id FROM mapping_direction_participants
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND direction_slug = ?3
           AND status = 'included'
         ORDER BY synset_id",
    )?;
    let participants: Vec<i64> = participant_statement
        .query_map(params![run_id, category_slug, direction_slug], |row| {
            row.get(0)
        })?
        .collect::<Result<_, _>>()?;
    drop(participant_statement);
    let mut union = UnionFind::new(&participants);
    let mut tie_statement = connection.prepare(
        "SELECT left_synset_id, right_synset_id FROM mapping_rank_ties
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND direction_slug = ?3",
    )?;
    let ties: Vec<(i64, i64)> = tie_statement
        .query_map(params![run_id, category_slug, direction_slug], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    drop(tie_statement);
    for (left, right) in ties {
        union.union(left, right);
    }
    let mut members_by_root: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for participant in &participants {
        members_by_root
            .entry(union.find(*participant))
            .or_default()
            .push(*participant);
    }
    let mut edges: HashMap<i64, BTreeSet<i64>> = HashMap::new();
    let mut indegree: HashMap<i64, usize> = members_by_root
        .keys()
        .copied()
        .map(|root| (root, 0))
        .collect();
    let mut constraint_statement = connection.prepare(
        "SELECT lower_synset_id, higher_synset_id FROM mapping_rank_constraints
         WHERE generation_run_id = ?1 AND category_slug = ?2 AND direction_slug = ?3",
    )?;
    let constraints: Vec<(i64, i64)> = constraint_statement
        .query_map(params![run_id, category_slug, direction_slug], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    drop(constraint_statement);
    for (lower, higher) in constraints {
        let lower_root = union.find(lower);
        let higher_root = union.find(higher);
        if lower_root == higher_root {
            return Err(mapping_error(
                "ranking constraints order two synsets that are also tied",
            ));
        }
        if edges.entry(lower_root).or_default().insert(higher_root) {
            *indegree.entry(higher_root).or_default() += 1;
        }
    }
    let mut remaining: BTreeSet<i64> = members_by_root.keys().copied().collect();
    let mut layers = Vec::new();
    while !remaining.is_empty() {
        let layer: Vec<i64> = remaining
            .iter()
            .copied()
            .filter(|node| indegree.get(node).copied().unwrap_or(0) == 0)
            .collect();
        if layer.is_empty() {
            return Err(mapping_error(
                "ranking constraints contain a cycle; the batch was not merged",
            ));
        }
        for node in &layer {
            remaining.remove(node);
            if let Some(higher_nodes) = edges.get(node) {
                for higher in higher_nodes {
                    if let Some(value) = indegree.get_mut(higher) {
                        *value = value.saturating_sub(1);
                    }
                }
            }
        }
        layers.push(layer);
    }
    if layers.len() < 2 {
        return Err(mapping_error(
            "merged ranking contains fewer than two distinct rank groups",
        ));
    }

    let transaction = connection.transaction()?;
    let ranking_id = format!("{category_slug}:{direction_slug}");
    transaction.execute(
        "INSERT INTO generated_rankings
             (generation_run_id, ranking_id, category_slug, direction_slug)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(generation_run_id, ranking_id) DO UPDATE SET
             category_slug = excluded.category_slug,
             direction_slug = excluded.direction_slug",
        params![run_id, ranking_id, category_slug, direction_slug],
    )?;
    transaction.execute(
        "DELETE FROM generated_ranking_members
         WHERE generation_run_id = ?1 AND ranking_id = ?2",
        params![run_id, ranking_id],
    )?;
    for (layer_index, layer) in layers.iter().enumerate() {
        let rank_group = ((layer_index + 1) * 10) as i64;
        for component_root in layer {
            for synset_id in &members_by_root[component_root] {
                transaction.execute(
                    "INSERT OR IGNORE INTO generated_ranking_members
                         (generation_run_id, ranking_id, sense_id, rank_group, confidence)
                     SELECT ?1, ?2, membership.sense_id, ?3, participant.confidence
                     FROM sense_synsets membership
                     JOIN mapping_direction_participants participant
                       ON participant.synset_id = membership.synset_id
                      AND participant.generation_run_id = ?1
                      AND participant.category_slug = ?4
                      AND participant.direction_slug = ?5
                     WHERE membership.synset_id = ?6 AND participant.status = 'included'",
                    params![
                        run_id,
                        ranking_id,
                        rank_group,
                        category_slug,
                        direction_slug,
                        synset_id,
                    ],
                )?;
            }
        }
    }
    transaction.execute(
        "UPDATE mapping_candidates SET status = 'enriched'
         WHERE generation_run_id = ?1 AND candidate_id IN (
             SELECT candidate_id FROM generated_category_candidates
             WHERE generation_run_id = ?1 AND category_slug = ?2
         ) AND status = 'candidate'",
        params![run_id, category_slug],
    )?;
    transaction.execute(
        "UPDATE mapping_synset_accounting SET terminal_status = 'enriched',
                reason = 'accepted generated ranking'
         WHERE generation_run_id = ?1 AND candidate_id IN (
             SELECT candidate_id FROM generated_category_candidates
             WHERE generation_run_id = ?1 AND category_slug = ?2
         ) AND terminal_status = 'candidate'",
        params![run_id, category_slug],
    )?;
    transaction.commit()?;
    Ok(())
}

struct UnionFind {
    parent: HashMap<i64, i64>,
}

impl UnionFind {
    fn new(values: &[i64]) -> Self {
        Self {
            parent: values.iter().copied().map(|value| (value, value)).collect(),
        }
    }

    fn find(&mut self, value: i64) -> i64 {
        let parent = self.parent.get(&value).copied().unwrap_or(value);
        if parent == value {
            self.parent.entry(value).or_insert(value);
            value
        } else {
            let root = self.find(parent);
            self.parent.insert(value, root);
            root
        }
    }

    fn union(&mut self, left: i64, right: i64) {
        let left_root = self.find(left);
        let right_root = self.find(right);
        if left_root == right_root {
            return;
        }
        let (root, child) = if left_root < right_root {
            (left_root, right_root)
        } else {
            (right_root, left_root)
        };
        self.parent.insert(child, root);
    }
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::importer::import_wordnet;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEST: AtomicU64 = AtomicU64::new(1);

    struct MappingFixture {
        directory: PathBuf,
        database_path: PathBuf,
        source_path: PathBuf,
    }

    impl MappingFixture {
        fn new() -> Self {
            let id = NEXT_TEST.fetch_add(1, Ordering::Relaxed);
            let directory = std::env::temp_dir()
                .join(format!("wordmap-mapping-test-{}-{id}", std::process::id()));
            fs::create_dir_all(&directory).expect("create mapping test directory");
            let database_path = directory.join("wordmap.sqlite3");
            let source_path = directory.join("wordnet.xml");
            fs::write(
                &source_path,
                r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="oewn" language="en" version="mapping-test">
    <LexicalEntry id="root"><Lemma writtenForm="test root" partOfSpeech="n"/><Sense id="test-root-sense" synset="test-root-n"/></LexicalEntry>
    <LexicalEntry id="a"><Lemma writtenForm="test a" partOfSpeech="n"/><Sense id="test-a-sense" synset="test-a-n"/></LexicalEntry>
    <LexicalEntry id="b"><Lemma writtenForm="test b" partOfSpeech="n"/><Sense id="test-b-sense" synset="test-b-n"/></LexicalEntry>
    <LexicalEntry id="c"><Lemma writtenForm="test c" partOfSpeech="n"/><Sense id="test-c-sense" synset="test-c-n"/></LexicalEntry>
    <LexicalEntry id="d"><Lemma writtenForm="test d" partOfSpeech="n"/><Sense id="test-d-sense" synset="test-d-n"/></LexicalEntry>
    <Synset id="test-root-n" partOfSpeech="n" lexfile="noun.test"><Definition>root</Definition></Synset>
    <Synset id="test-a-n" partOfSpeech="n" lexfile="noun.test"><Definition>a</Definition><SynsetRelation relType="hypernym" target="test-root-n"/></Synset>
    <Synset id="test-b-n" partOfSpeech="n" lexfile="noun.test"><Definition>b</Definition><SynsetRelation relType="hypernym" target="test-root-n"/></Synset>
    <Synset id="test-c-n" partOfSpeech="n" lexfile="noun.test"><Definition>c</Definition><SynsetRelation relType="hypernym" target="test-root-n"/></Synset>
    <Synset id="test-d-n" partOfSpeech="n" lexfile="noun.test"><Definition>d</Definition><SynsetRelation relType="hypernym" target="test-root-n"/></Synset>
  </Lexicon>
</LexicalResource>"#,
            )
            .expect("write mapping WordNet fixture");
            let mut connection = Connection::open(&database_path).expect("open mapping database");
            connection
                .execute_batch(super::super::SCHEMA)
                .expect("initialize base schema");
            connection
                .execute_batch(super::super::MAPPING_SCHEMA)
                .expect("initialize mapping schema");
            connection
                .execute_batch(super::super::FIXTURES)
                .expect("initialize fixtures");
            import_wordnet(&mut connection, &source_path).expect("import mapping WordNet fixture");
            Self {
                directory,
                database_path,
                source_path,
            }
        }

        fn start(&self) -> RunManifest {
            start_run(
                &self.database_path,
                StartRunOptions {
                    source_path: self.source_path.clone(),
                    model: "test-model".to_owned(),
                    prompt_version: "test-v1".to_owned(),
                    algorithm_version: DEFAULT_ALGORITHM_VERSION.to_owned(),
                    code_revision: Some("test-revision".to_owned()),
                    work_root: self.directory.join("work"),
                },
            )
            .expect("start mapping run")
        }
    }

    impl Drop for MappingFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }

    #[test]
    fn profiling_is_deterministic_and_accounts_for_every_synset() {
        let fixture = MappingFixture::new();
        let manifest = fixture.start();
        let first = profile_run(&fixture.database_path, manifest.run_id).expect("first profile");
        let second = profile_run(&fixture.database_path, manifest.run_id).expect("second profile");

        assert_eq!(first, second);
        assert_eq!(first.synsets_accounted_for, 5);
        assert_eq!(first.candidates, 1);
        assert_eq!(first.candidate_synsets, 5);
        assert_eq!(first.insufficient_synsets, 0);

        let export =
            export_category_jobs(&fixture.database_path, manifest.run_id, Some("noun.test"))
                .expect("export category job");
        assert_eq!(export.exported, 1);
        let connection = open_connection(&fixture.database_path).expect("open mapping database");
        let hash: String = connection
            .query_row(
                "SELECT input_hash FROM mapping_jobs WHERE generation_run_id = ?1",
                [manifest.run_id],
                |row| row.get(0),
            )
            .expect("read exported hash");
        assert!(hash.starts_with("sha256:"));
    }

    #[test]
    fn worker_queue_can_be_scoped_to_one_partition() {
        let fixture = MappingFixture::new();
        let manifest = fixture.start();
        profile_run(&fixture.database_path, manifest.run_id).expect("profile mapping run");
        export_category_jobs(&fixture.database_path, manifest.run_id, Some("noun.test"))
            .expect("export test partition");
        let connection = open_connection(&fixture.database_path).expect("open mapping database");
        connection
            .execute(
                "INSERT INTO mapping_jobs
                     (generation_run_id, job_id, stage, partition_key, subject_id,
                      input_hash, status, input_json)
                 VALUES (?1, 'category:other', 'category', 'noun.other', 'other',
                         'sha256:other', 'exported', '{}')",
                [manifest.run_id],
            )
            .expect("insert other partition job");

        let selected = worker_job_ids(
            &connection,
            manifest.run_id,
            "category",
            Some("noun.test"),
            100,
        )
        .expect("select partition jobs");
        assert_eq!(selected.len(), 1);
        assert!(selected[0].starts_with("category:scope:noun.test:"));

        let unscoped = worker_job_ids(&connection, manifest.run_id, "category", None, 100)
            .expect("select all jobs");
        assert_eq!(unscoped.len(), 2);

        let output_directory = PathBuf::from(&manifest.work_directory)
            .join("category")
            .join("output");
        fs::create_dir_all(&output_directory).expect("create category output directory");
        for job_id in &unscoped {
            fs::write(
                output_directory.join(format!("{}.json", safe_filename(job_id))),
                "{}",
            )
            .expect("write category output placeholder");
        }
        let partition_files = json_files_for_partition(
            &connection,
            manifest.run_id,
            "category",
            &output_directory,
            Some("noun.test"),
        )
        .expect("select partition output files");
        assert_eq!(partition_files.len(), 1);
        assert!(
            partition_files[0]
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("category_scope_noun.test_")
        );
        connection
            .execute(
                "UPDATE mapping_jobs SET status = 'succeeded'
                 WHERE generation_run_id = ?1 AND partition_key = 'noun.test'",
                [manifest.run_id],
            )
            .expect("complete partition job");
        let completed_files = json_files_for_partition(
            &connection,
            manifest.run_id,
            "category",
            &output_directory,
            Some("noun.test"),
        )
        .expect("exclude completed output files");
        assert!(completed_files.is_empty());
    }

    #[test]
    fn worker_jobs_are_batched_without_losing_individual_identity() {
        let jobs = (1..=9)
            .map(|index| format!("job-{index}"))
            .collect::<Vec<_>>();
        let batches = worker_batches(&jobs, 4);
        assert_eq!(batches.len(), 3);
        assert_eq!(batches[0], vec!["job-1", "job-2", "job-3", "job-4"]);
        assert_eq!(batches[1], vec!["job-5", "job-6", "job-7", "job-8"]);
        assert_eq!(batches[2], vec!["job-9"]);
        assert_eq!(batches.into_iter().flatten().collect::<Vec<_>>(), jobs);
    }

    #[test]
    fn compact_registry_keeps_core_and_relevant_directions() {
        let category = CategoryJobCategory {
            slug: "motion-test".to_owned(),
            name: "Rapid motion".to_owned(),
            description: "Movement that varies by speed".to_owned(),
        };
        let representatives = vec![SynsetSummary {
            id: "test-motion".to_owned(),
            definition: "move quickly".to_owned(),
            lemmas: vec!["hurry".to_owned()],
        }];
        let mut registry = (0..30)
            .map(|index| DirectionRegistryItem {
                slug: format!("unrelated-{index:02}"),
                name: format!("Unrelated {index}"),
                kind: "ordered".to_owned(),
                low_label: Some("low".to_owned()),
                high_label: Some("high".to_owned()),
                description: Some("a separate property".to_owned()),
            })
            .collect::<Vec<_>>();
        registry.push(DirectionRegistryItem {
            slug: "intensity".to_owned(),
            name: "Intensity".to_owned(),
            kind: "ordered".to_owned(),
            low_label: Some("weaker".to_owned()),
            high_label: Some("stronger".to_owned()),
            description: Some("strength".to_owned()),
        });
        registry.push(DirectionRegistryItem {
            slug: "speed".to_owned(),
            name: "Speed".to_owned(),
            kind: "ordered".to_owned(),
            low_label: Some("slower".to_owned()),
            high_label: Some("faster".to_owned()),
            description: Some("rate of motion or movement".to_owned()),
        });

        let compact = compact_direction_registry(&category, &representatives, &registry, 10);
        assert_eq!(compact.len(), 10);
        assert!(compact.iter().any(|item| item.slug == "intensity"));
        assert!(compact.iter().any(|item| item.slug == "speed"));
    }

    #[test]
    fn completed_direction_jobs_are_stable_when_the_registry_grows() {
        let fixture = MappingFixture::new();
        let manifest = fixture.start();
        let connection = open_connection(&fixture.database_path).expect("open mapping database");
        connection
            .execute(
                "INSERT INTO mapping_jobs
                     (generation_run_id, job_id, stage, partition_key, subject_id,
                      input_hash, status, input_json, output_json)
                 VALUES (?1, 'direction:test', 'direction', 'noun.test', 'test',
                         'sha256:old', 'succeeded', '{}', '{}')",
                [manifest.run_id],
            )
            .expect("insert completed direction job");

        let exported = store_exported_job(
            &connection,
            manifest.run_id,
            "direction:test",
            "direction",
            "noun.test",
            "test",
            "sha256:new-registry",
            "{\"new\":true}",
        )
        .expect("reuse completed direction job");
        assert!(!exported);
        let stored: (String, String) = connection
            .query_row(
                "SELECT input_hash, status FROM mapping_jobs
                 WHERE generation_run_id = ?1 AND job_id = 'direction:test'",
                [manifest.run_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("read stable direction job");
        assert_eq!(stored, ("sha256:old".to_owned(), "succeeded".to_owned()));
    }

    #[test]
    fn activation_and_rollback_only_move_the_active_pointer() {
        let fixture = MappingFixture::new();
        let first = fixture.start();
        let second = fixture.start();
        let connection = open_connection(&fixture.database_path).expect("open mapping database");
        connection
            .execute(
                "UPDATE generation_runs SET status = 'validated' WHERE id IN (?1, ?2)",
                params![first.run_id, second.run_id],
            )
            .expect("validate test runs");

        assert_eq!(
            activate_run(&fixture.database_path, first.run_id)
                .expect("activate first")
                .run_id,
            first.run_id
        );
        assert_eq!(
            activate_run(&fixture.database_path, second.run_id)
                .expect("activate second")
                .run_id,
            second.run_id
        );
        assert_eq!(
            rollback_run(&fixture.database_path)
                .expect("rollback")
                .expect("previous run")
                .run_id,
            first.run_id
        );
    }

    #[test]
    fn generated_pipeline_reaches_the_existing_word_navigation_api() {
        let fixture = MappingFixture::new();
        let manifest = fixture.start();
        profile_run(&fixture.database_path, manifest.run_id).expect("profile mapping run");
        export_category_jobs(&fixture.database_path, manifest.run_id, Some("noun.test"))
            .expect("export category job");
        let mut connection =
            open_connection(&fixture.database_path).expect("open mapping database");
        let category_input: CategoryJobInput = connection
            .query_row(
                "SELECT input_json FROM mapping_jobs
                 WHERE generation_run_id = ?1 AND stage = 'category'",
                [manifest.run_id],
                |row| row.get::<_, String>(0),
            )
            .map(|json| serde_json::from_str(&json).expect("parse category input"))
            .expect("load category input");
        import_category_output(
            &mut connection,
            manifest.run_id,
            &CategoryDecisionOutput {
                schema_version: MAPPING_SCHEMA_VERSION,
                run_id: manifest.run_id,
                job_id: category_input.job_id,
                input_hash: category_input.input_hash,
                decision: "keep".to_owned(),
                slug: Some("test-scale".to_owned()),
                name: Some("test scale".to_owned()),
                description: Some("A deterministic test comparison scope.".to_owned()),
                parent_slug: None,
                source_roots: vec![category_input.allowed_source_roots[0].clone()],
                confidence: Some(1.0),
                reason: Some("Fixture members form a coherent scope.".to_owned()),
                splits: Vec::new(),
            },
        )
        .expect("import category output");

        export_direction_jobs(&fixture.database_path, manifest.run_id, Some("noun.test"))
            .expect("export direction job");
        let direction_input: DirectionJobInput =
            job_input_for_stage(&connection, manifest.run_id, "direction");
        import_direction_output(
            &mut connection,
            manifest.run_id,
            &DirectionDecisionOutput {
                schema_version: MAPPING_SCHEMA_VERSION,
                run_id: manifest.run_id,
                job_id: direction_input.job_id,
                input_hash: direction_input.input_hash,
                outcome: "accepted".to_owned(),
                directions: vec![DirectionProposal {
                    slug: "test-order".to_owned(),
                    name: "Test order".to_owned(),
                    kind: "ordered".to_owned(),
                    low_label: Some("lower".to_owned()),
                    high_label: Some("higher".to_owned()),
                    description: Some("Fixture order".to_owned()),
                    inherit_to_children: true,
                    priority: 10,
                    confidence: 1.0,
                }],
                rejected_registry_directions: Vec::new(),
                reason: "The fixture is intentionally orderable.".to_owned(),
            },
        )
        .expect("import direction output");
        let review = review_direction(
            &fixture.database_path,
            manifest.run_id,
            "test-scale",
            "test-order",
            "approve",
        )
        .expect("approve new direction proposal");
        assert_eq!(review.remaining_pending, 0);

        export_applicability_jobs(&fixture.database_path, manifest.run_id, Some("noun.test"))
            .expect("export applicability jobs");
        let applicability_inputs: Vec<ApplicabilityJobInput> =
            job_inputs_for_stage(&connection, manifest.run_id, "applicability");
        for (index, input) in applicability_inputs.into_iter().enumerate() {
            if index == 0 {
                let reviewed_id = input.synsets[0].id.clone();
                import_applicability_output(
                    &mut connection,
                    manifest.run_id,
                    &ApplicabilityDecisionOutput {
                        schema_version: MAPPING_SCHEMA_VERSION,
                        run_id: manifest.run_id,
                        job_id: input.job_id.clone(),
                        input_hash: input.input_hash.clone(),
                        included: input
                            .synsets
                            .iter()
                            .skip(1)
                            .map(|item| item.id.clone())
                            .collect(),
                        excluded: Vec::new(),
                        needs_review: vec![reviewed_id],
                        confidence: 1.0,
                    },
                )
                .expect("stage applicability review");
            }
            import_applicability_output(
                &mut connection,
                manifest.run_id,
                &ApplicabilityDecisionOutput {
                    schema_version: MAPPING_SCHEMA_VERSION,
                    run_id: manifest.run_id,
                    job_id: input.job_id,
                    input_hash: input.input_hash,
                    included: input.synsets.iter().map(|item| item.id.clone()).collect(),
                    excluded: Vec::new(),
                    needs_review: Vec::new(),
                    confidence: 1.0,
                },
            )
            .expect("import applicability output");
        }
        let unresolved: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM mapping_synset_accounting
                 WHERE generation_run_id = ?1 AND terminal_status = 'needs_review'",
                [manifest.run_id],
                |row| row.get(0),
            )
            .expect("count unresolved applicability reviews");
        assert_eq!(unresolved, 0);

        export_ranking_jobs(&fixture.database_path, manifest.run_id, Some("noun.test"))
            .expect("export ranking jobs");
        let ranking_inputs: Vec<RankingJobInput> =
            job_inputs_for_stage(&connection, manifest.run_id, "ranking");
        for input in ranking_inputs {
            import_ranking_output(
                &mut connection,
                manifest.run_id,
                &RankingDecisionOutput {
                    schema_version: MAPPING_SCHEMA_VERSION,
                    run_id: manifest.run_id,
                    job_id: input.job_id,
                    input_hash: input.input_hash,
                    direction_slug: input.direction.slug,
                    ordered_groups: input
                        .synsets
                        .iter()
                        .map(|item| vec![item.id.clone()])
                        .collect(),
                    excluded: Vec::new(),
                    confidence: 1.0,
                },
            )
            .expect("import ranking output");
        }
        drop(connection);

        let connection = open_connection(&fixture.database_path).expect("open staged database");
        let active_sense = super::super::load_sense(&connection, "test-c-sense")
            .expect("load active sense")
            .expect("sense exists");
        assert!(active_sense.directions.is_empty());
        let preview_sense =
            super::super::load_sense_for_run(&connection, "test-c-sense", Some(manifest.run_id))
                .expect("load staged preview")
                .expect("sense exists in preview");
        assert_eq!(preview_sense.category_path.last().unwrap().id, "test-scale");
        assert_eq!(preview_sense.directions[0].id, "test-order");
        let preview_category = super::super::category::load_category_for_run(
            &connection,
            "test-scale",
            Some(manifest.run_id),
        )
        .expect("load staged category")
        .expect("category exists in preview");
        assert_eq!(preview_category.category.id, "test-scale");
        assert!(!preview_category.words.is_empty());
        drop(connection);

        let validation =
            validate_run(&fixture.database_path, manifest.run_id).expect("validate mapping run");
        assert_eq!(validation.status, "validated");
        activate_run(&fixture.database_path, manifest.run_id).expect("activate mapping run");

        let connection = open_connection(&fixture.database_path).expect("open active database");
        let sense = super::super::load_sense(&connection, "test-c-sense")
            .expect("load generated sense")
            .expect("generated sense exists");
        assert_eq!(sense.category_path.last().unwrap().id, "test-scale");
        assert_eq!(sense.directions.len(), 1);
        assert_eq!(sense.directions[0].id, "test-order");
        assert!(!sense.directions[0].lower.is_empty());
        assert!(!sense.directions[0].higher.is_empty());
    }

    #[test]
    fn holding_unprocessed_candidates_keeps_the_pilot_partition() {
        let fixture = MappingFixture::new();
        let manifest = fixture.start();
        profile_run(&fixture.database_path, manifest.run_id).expect("profile mapping run");
        let connection = open_connection(&fixture.database_path).expect("open mapping database");
        connection
            .execute(
                "INSERT INTO mapping_candidates
                     (generation_run_id, candidate_id, partition_key, part_of_speech,
                      candidate_kind, status, member_count, profile_json)
                 VALUES (?1, 'deferred-candidate', 'noun.other', 'noun',
                         'hierarchy', 'candidate', 0, '{}')",
                [manifest.run_id],
            )
            .expect("insert deferred candidate");
        drop(connection);

        let report =
            hold_unprocessed_candidates(&fixture.database_path, manifest.run_id, "noun.test")
                .expect("hold outside pilot");
        assert_eq!(report.held_candidates, 1);

        let connection = open_connection(&fixture.database_path).expect("open held database");
        let held_status: String = connection
            .query_row(
                "SELECT status FROM mapping_candidates
                 WHERE generation_run_id = ?1 AND candidate_id = 'deferred-candidate'",
                [manifest.run_id],
                |row| row.get(0),
            )
            .expect("read held candidate");
        let pilot_candidates: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM mapping_candidates
                 WHERE generation_run_id = ?1 AND partition_key = 'noun.test'
                   AND status = 'candidate'",
                [manifest.run_id],
                |row| row.get(0),
            )
            .expect("read pilot candidates");
        assert_eq!(held_status, "needs_review");
        assert!(pilot_candidates > 0);
    }

    fn job_input_for_stage<T: for<'de> Deserialize<'de>>(
        connection: &Connection,
        run_id: i64,
        stage: &str,
    ) -> T {
        job_inputs_for_stage(connection, run_id, stage)
            .into_iter()
            .next()
            .expect("stage has an exported job")
    }

    fn job_inputs_for_stage<T: for<'de> Deserialize<'de>>(
        connection: &Connection,
        run_id: i64,
        stage: &str,
    ) -> Vec<T> {
        let mut statement = connection
            .prepare(
                "SELECT input_json FROM mapping_jobs
                 WHERE generation_run_id = ?1 AND stage = ?2 ORDER BY job_id",
            )
            .expect("prepare stage jobs");
        statement
            .query_map(params![run_id, stage], |row| row.get::<_, String>(0))
            .expect("query stage jobs")
            .map(|json| {
                serde_json::from_str(&json.expect("read stage job")).expect("parse stage job")
            })
            .collect()
    }
}

fn quarantine_job(
    connection: &Connection,
    run_id: i64,
    job_id: &str,
    error: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE mapping_jobs
         SET status = 'quarantined', attempts = attempts + 1, error_text = ?3,
             updated_at = CURRENT_TIMESTAMP
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![run_id, job_id, error],
    )?;
    Ok(())
}

fn import_category_output(
    connection: &mut Connection,
    run_id: i64,
    output: &CategoryDecisionOutput,
) -> Result<bool, AppError> {
    if output.schema_version != MAPPING_SCHEMA_VERSION || output.run_id != run_id {
        return Err(mapping_error("output schema or run ID does not match"));
    }
    let (expected_hash, candidate_id) = connection
        .query_row(
            "SELECT input_hash, subject_id FROM mapping_jobs
             WHERE generation_run_id = ?1 AND job_id = ?2 AND stage = 'category'",
            params![run_id, output.job_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or_else(|| mapping_error("output references an unknown category job"))?;
    if output.input_hash != expected_hash {
        return Err(mapping_error("output input hash is stale"));
    }
    let allowed: HashSet<String> = candidate_source_ids(connection, run_id, &candidate_id)?
        .into_iter()
        .collect();
    let transaction = connection.transaction()?;
    let decision = output.decision.as_str();
    let mut needs_review = false;
    match decision {
        "keep" | "merge" => {
            let proposal = CategoryProposal {
                slug: required_output(&output.slug, "slug")?,
                name: required_output(&output.name, "name")?,
                description: required_output(&output.description, "description")?,
                parent_slug: output.parent_slug.clone(),
                source_roots: output.source_roots.clone(),
                confidence: output
                    .confidence
                    .ok_or_else(|| mapping_error("category output is missing confidence"))?,
                reason: required_output(&output.reason, "reason")?,
            };
            stage_category_proposal(&transaction, run_id, &proposal, &allowed, output)?;
        }
        "split" => {
            if output.splits.len() < 2 {
                return Err(mapping_error(
                    "a split category decision must contain at least two proposals",
                ));
            }
            for proposal in &output.splits {
                stage_category_proposal(&transaction, run_id, proposal, &allowed, output)?;
            }
        }
        "not_comparable" | "insufficient_members" | "needs_review" => {
            transaction.execute(
                "UPDATE mapping_candidates SET status = ?3
                 WHERE generation_run_id = ?1 AND candidate_id = ?2",
                params![run_id, candidate_id, decision],
            )?;
            transaction.execute(
                "UPDATE mapping_synset_accounting SET terminal_status = ?3, reason = ?4
                 WHERE generation_run_id = ?1 AND candidate_id = ?2",
                params![
                    run_id,
                    candidate_id,
                    decision,
                    output.reason.as_deref().unwrap_or(decision),
                ],
            )?;
            needs_review = decision == "needs_review";
        }
        _ => return Err(mapping_error("category decision is not allowed")),
    }
    transaction.execute(
        "UPDATE mapping_jobs
         SET status = ?3, attempts = attempts + 1, output_json = ?4,
             error_text = NULL, updated_at = CURRENT_TIMESTAMP
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![
            run_id,
            output.job_id,
            if needs_review {
                "needs_review"
            } else {
                "succeeded"
            },
            serde_json::to_string(output).map_err(|error| mapping_error(error.to_string()))?,
        ],
    )?;
    transaction.commit()?;
    Ok(needs_review)
}

fn required_output(value: &Option<String>, field: &str) -> Result<String, AppError> {
    value
        .as_ref()
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .ok_or_else(|| mapping_error(format!("category output is missing {field}")))
}

fn stage_category_proposal(
    transaction: &Transaction<'_>,
    run_id: i64,
    proposal: &CategoryProposal,
    allowed: &HashSet<String>,
    output: &CategoryDecisionOutput,
) -> Result<(), AppError> {
    if proposal.source_roots.is_empty()
        || proposal
            .source_roots
            .iter()
            .any(|root| !allowed.contains(root))
    {
        return Err(mapping_error(
            "category proposal references a source root outside the job",
        ));
    }
    if !(0.0..=1.0).contains(&proposal.confidence) {
        return Err(mapping_error("category confidence must be between 0 and 1"));
    }
    let slug = normalize_slug(&proposal.slug)?;
    transaction.execute(
        "INSERT INTO generated_categories
             (generation_run_id, slug, name, description, confidence, provenance_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(generation_run_id, slug) DO UPDATE SET
             name = excluded.name,
             description = excluded.description,
             confidence = excluded.confidence,
             provenance_json = excluded.provenance_json",
        params![
            run_id,
            slug,
            proposal.name,
            proposal.description,
            proposal.confidence,
            serde_json::to_string(output).map_err(|error| mapping_error(error.to_string()))?,
        ],
    )?;
    for (index, root) in proposal.source_roots.iter().enumerate() {
        let source_category_id = transaction
            .query_row("SELECT id FROM categories WHERE slug = ?1", [root], |row| {
                row.get::<_, i64>(0)
            })
            .optional()?
            .ok_or_else(|| mapping_error(format!("unknown source root {root}")))?;
        transaction.execute(
            "INSERT INTO generated_category_roots
                 (generation_run_id, category_slug, source_category_id, is_primary)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(generation_run_id, category_slug, source_category_id) DO UPDATE SET
                 is_primary = excluded.is_primary",
            params![run_id, slug, source_category_id, i64::from(index == 0)],
        )?;
    }
    let candidate_id = transaction.query_row(
        "SELECT subject_id FROM mapping_jobs
         WHERE generation_run_id = ?1 AND job_id = ?2",
        params![run_id, output.job_id],
        |row| row.get::<_, String>(0),
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO generated_category_candidates
             (generation_run_id, category_slug, candidate_id)
         VALUES (?1, ?2, ?3)",
        params![run_id, slug, candidate_id],
    )?;
    if let Some(parent_slug) = proposal.parent_slug.as_deref() {
        let parent_slug = normalize_slug(parent_slug)?;
        let generated_parent = transaction
            .query_row(
                "SELECT 1 FROM generated_categories
                 WHERE generation_run_id = ?1 AND slug = ?2",
                params![run_id, parent_slug],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        if generated_parent {
            transaction.execute(
                "INSERT OR IGNORE INTO generated_category_edges
                     (generation_run_id, parent_slug, child_slug, is_primary)
                 VALUES (?1, ?2, ?3, 1)",
                params![run_id, parent_slug, slug],
            )?;
        } else if let Some(parent_id) = transaction
            .query_row(
                "SELECT id FROM categories WHERE slug = ?1",
                [parent_slug.as_str()],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
        {
            transaction.execute(
                "INSERT OR IGNORE INTO generated_category_base_parents
                     (generation_run_id, child_slug, parent_category_id, is_primary)
                 VALUES (?1, ?2, ?3, 1)",
                params![run_id, slug, parent_id],
            )?;
        } else {
            return Err(mapping_error(format!(
                "unknown generated or base parent category {parent_slug}"
            )));
        }
    }
    Ok(())
}

fn normalize_slug(value: &str) -> Result<String, AppError> {
    let slug = value
        .trim()
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        return Err(mapping_error("category slug is empty"));
    }
    Ok(slug)
}

fn validate_run(path: &Path, run_id: i64) -> Result<ValidationReport, AppError> {
    let mut connection = open_connection(path)?;
    let work_directory = run_work_directory(&connection, run_id)?;
    connection.execute(
        "UPDATE generation_runs SET status = 'validating' WHERE id = ?1",
        [run_id],
    )?;
    connection.execute(
        "DELETE FROM validation_results WHERE generation_run_id = ?1",
        [run_id],
    )?;
    let source_synsets: i64 =
        connection.query_row("SELECT COUNT(*) FROM synsets", [], |row| row.get(0))?;
    let accounted_synsets: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_synset_accounting WHERE generation_run_id = ?1",
        [run_id],
        |row| row.get(0),
    )?;
    let unfinished_jobs: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_jobs
         WHERE generation_run_id = ?1
           AND status NOT IN ('succeeded', 'needs_review')",
        [run_id],
        |row| row.get(0),
    )?;
    let unresolved_candidates: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_candidates
         WHERE generation_run_id = ?1 AND status = 'candidate'",
        [run_id],
        |row| row.get(0),
    )?;
    let invalid_rankings: i64 = connection.query_row(
        "SELECT COUNT(*) FROM generated_rankings ranking
         WHERE ranking.generation_run_id = ?1
           AND (SELECT COUNT(DISTINCT member.rank_group)
                FROM generated_ranking_members member
                WHERE member.generation_run_id = ranking.generation_run_id
                  AND member.ranking_id = ranking.ranking_id) < 2",
        [run_id],
        |row| row.get(0),
    )?;
    let cycles = generated_category_cycles(&connection, run_id)?;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    if accounted_synsets != source_synsets {
        errors.push(format!(
            "synset accounting is incomplete: {accounted_synsets} of {source_synsets}"
        ));
    }
    if unfinished_jobs != 0 {
        errors.push(format!("{unfinished_jobs} mapping jobs are unfinished"));
    }
    if unresolved_candidates != 0 {
        errors.push(format!(
            "{unresolved_candidates} candidates do not have a terminal outcome"
        ));
    }
    if invalid_rankings != 0 {
        errors.push(format!(
            "{invalid_rankings} rankings contain fewer than two rank groups"
        ));
    }
    if !cycles.is_empty() {
        errors.push(format!(
            "generated category cycles detected: {}",
            cycles.join(", ")
        ));
    }
    let review_synsets: i64 = connection.query_row(
        "SELECT COUNT(*) FROM mapping_synset_accounting
         WHERE generation_run_id = ?1 AND terminal_status = 'needs_review'",
        [run_id],
        |row| row.get(0),
    )?;
    if review_synsets != 0 {
        warnings.push(format!(
            "{review_synsets} synsets are held out pending semantic review"
        ));
    }
    let generated_categories: i64 = count_for_run(&connection, "generated_categories", run_id)?;
    if generated_categories == 0 {
        warnings.push("the run contains no accepted generated categories".to_owned());
    }
    let status = if errors.is_empty() {
        "validated"
    } else {
        "failed"
    };
    let transaction = connection.transaction()?;
    for message in &errors {
        transaction.execute(
            "INSERT INTO validation_results
                 (entity_type, entity_id, validator, status, message, generation_run_id)
             VALUES ('run', ?1, 'mapping-structure-v1', 'error', ?2, ?3)",
            params![run_id.to_string(), message, run_id],
        )?;
    }
    for message in &warnings {
        transaction.execute(
            "INSERT INTO validation_results
                 (entity_type, entity_id, validator, status, message, generation_run_id)
             VALUES ('run', ?1, 'mapping-structure-v1', 'warning', ?2, ?3)",
            params![run_id.to_string(), message, run_id],
        )?;
    }
    if errors.is_empty() {
        transaction.execute(
            "INSERT INTO validation_results
                 (entity_type, entity_id, validator, status, message, generation_run_id)
             VALUES ('run', ?1, 'mapping-structure-v1', 'passed',
                     'all structural mapping validations passed', ?2)",
            params![run_id.to_string(), run_id],
        )?;
    }
    transaction.execute(
        "UPDATE generation_runs
         SET status = ?2, completed_at = CASE WHEN ?2 = 'validated' THEN CURRENT_TIMESTAMP ELSE completed_at END
         WHERE id = ?1",
        params![run_id, status],
    )?;
    transaction.commit()?;
    let report = ValidationReport {
        run_id,
        status: status.to_owned(),
        errors,
        warnings,
        accounted_synsets,
        source_synsets,
        unfinished_jobs,
        unresolved_candidates,
    };
    write_json(
        &work_directory.join("reports").join("validation.json"),
        &report,
    )?;
    write_json(
        &work_directory.join("reports").join("coverage.json"),
        &report_run(path, run_id)?,
    )?;
    Ok(report)
}

fn generated_category_cycles(
    connection: &Connection,
    run_id: i64,
) -> Result<Vec<String>, AppError> {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    let mut statement = connection.prepare(
        "SELECT parent_slug, child_slug FROM generated_category_edges
         WHERE generation_run_id = ?1 ORDER BY parent_slug, child_slug",
    )?;
    let rows = statement.query_map([run_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (parent, child) = row?;
        graph.entry(parent).or_default().push(child);
    }
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    let mut cycles = BTreeSet::new();
    for node in graph.keys() {
        detect_cycles(node, &graph, &mut visiting, &mut visited, &mut cycles);
    }
    Ok(cycles.into_iter().collect())
}

fn detect_cycles(
    node: &str,
    graph: &HashMap<String, Vec<String>>,
    visiting: &mut HashSet<String>,
    visited: &mut HashSet<String>,
    cycles: &mut BTreeSet<String>,
) {
    if visited.contains(node) {
        return;
    }
    if !visiting.insert(node.to_owned()) {
        cycles.insert(node.to_owned());
        return;
    }
    if let Some(children) = graph.get(node) {
        for child in children {
            if visiting.contains(child) {
                cycles.insert(format!("{node}->{child}"));
            } else {
                detect_cycles(child, graph, visiting, visited, cycles);
            }
        }
    }
    visiting.remove(node);
    visited.insert(node.to_owned());
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), AppError> {
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|error| mapping_error(error.to_string()))?;
    fs::write(path, bytes).map_err(|error| mapping_error(error.to_string()))
}

fn run_work_directory(connection: &Connection, run_id: i64) -> Result<PathBuf, AppError> {
    connection
        .query_row(
            "SELECT work_directory FROM mapping_run_metadata WHERE generation_run_id = ?1",
            [run_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .map(PathBuf::from)
        .ok_or_else(|| mapping_error(format!("mapping run {run_id} does not exist")))
}

fn algorithm_version(connection: &Connection, run_id: i64) -> Result<String, AppError> {
    connection
        .query_row(
            "SELECT algorithm_version FROM mapping_run_metadata WHERE generation_run_id = ?1",
            [run_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| mapping_error(format!("mapping run {run_id} does not exist")))
}

fn report_run(path: &Path, run_id: i64) -> Result<MappingReport, AppError> {
    let connection = open_connection(path)?;
    let (status, source_version, algorithm_version) = connection
        .query_row(
            "SELECT gr.status, metadata.source_version, metadata.algorithm_version
             FROM generation_runs gr
             JOIN mapping_run_metadata metadata ON metadata.generation_run_id = gr.id
             WHERE gr.id = ?1",
            [run_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| mapping_error(format!("mapping run {run_id} does not exist")))?;
    let active = connection
        .query_row(
            "SELECT 1 FROM active_generation_runs
             WHERE slot = 'semantic' AND generation_run_id = ?1",
            [run_id],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);
    Ok(MappingReport {
        run_id,
        status,
        active,
        source_version,
        algorithm_version,
        jobs_by_status: grouped_counts(
            &connection,
            "SELECT status, COUNT(*) FROM mapping_jobs WHERE generation_run_id = ?1 GROUP BY status",
            run_id,
        )?,
        candidates_by_status: grouped_counts(
            &connection,
            "SELECT status, COUNT(*) FROM mapping_candidates WHERE generation_run_id = ?1 GROUP BY status",
            run_id,
        )?,
        synsets_by_status: grouped_counts(
            &connection,
            "SELECT terminal_status, COUNT(*) FROM mapping_synset_accounting WHERE generation_run_id = ?1 GROUP BY terminal_status",
            run_id,
        )?,
        generated_categories: count_for_run(&connection, "generated_categories", run_id)?,
        generated_directions: count_for_run(&connection, "generated_directions", run_id)?,
        generated_rankings: count_for_run(&connection, "generated_rankings", run_id)?,
        generated_ranking_members: count_for_run(&connection, "generated_ranking_members", run_id)?,
        validation_errors: connection.query_row(
            "SELECT COUNT(*) FROM validation_results
             WHERE generation_run_id = ?1
               AND status NOT IN ('ok', 'passed', 'valid', 'warning')",
            [run_id],
            |row| row.get(0),
        )?,
    })
}

fn grouped_counts(
    connection: &Connection,
    sql: &str,
    run_id: i64,
) -> Result<BTreeMap<String, i64>, AppError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([run_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    Ok(rows.collect::<Result<BTreeMap<_, _>, _>>()?)
}

fn count_for_run(connection: &Connection, table: &str, run_id: i64) -> Result<i64, AppError> {
    let allowed = [
        "generated_categories",
        "generated_directions",
        "generated_rankings",
        "generated_ranking_members",
    ];
    if !allowed.contains(&table) {
        return Err(mapping_error("invalid report table"));
    }
    Ok(connection.query_row(
        &format!("SELECT COUNT(*) FROM {table} WHERE generation_run_id = ?1"),
        [run_id],
        |row| row.get(0),
    )?)
}

fn activate_run(path: &Path, run_id: i64) -> Result<MappingReport, AppError> {
    let mut connection = open_connection(path)?;
    let transaction = connection.transaction()?;
    let status = transaction
        .query_row(
            "SELECT status FROM generation_runs WHERE id = ?1 AND kind = 'semantic-mapping'",
            [run_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .ok_or_else(|| mapping_error(format!("mapping run {run_id} does not exist")))?;
    if status != "validated" && status != "active" {
        return Err(mapping_error(format!(
            "mapping run {run_id} must be validated before activation"
        )));
    }
    let previous = transaction
        .query_row(
            "SELECT generation_run_id FROM active_generation_runs WHERE slot = 'semantic'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    if let Some(previous_id) = previous.filter(|previous_id| *previous_id != run_id) {
        transaction.execute(
            "UPDATE generation_runs SET status = 'superseded' WHERE id = ?1",
            [previous_id],
        )?;
        transaction.execute(
            "UPDATE mapping_run_metadata SET superseded_at = CURRENT_TIMESTAMP
             WHERE generation_run_id = ?1",
            [previous_id],
        )?;
    }
    transaction.execute(
        "UPDATE mapping_run_metadata
         SET previous_active_run_id = ?2, activated_at = CURRENT_TIMESTAMP, superseded_at = NULL
         WHERE generation_run_id = ?1",
        params![
            run_id,
            previous.filter(|previous_id| *previous_id != run_id)
        ],
    )?;
    transaction.execute(
        "INSERT INTO active_generation_runs(slot, generation_run_id, activated_at)
         VALUES ('semantic', ?1, CURRENT_TIMESTAMP)
         ON CONFLICT(slot) DO UPDATE SET
             generation_run_id = excluded.generation_run_id,
             activated_at = excluded.activated_at",
        [run_id],
    )?;
    transaction.execute(
        "UPDATE generation_runs SET status = 'active', completed_at = CURRENT_TIMESTAMP
         WHERE id = ?1",
        [run_id],
    )?;
    transaction.commit()?;
    report_run(path, run_id)
}

fn rollback_run(path: &Path) -> Result<Option<MappingReport>, AppError> {
    let mut connection = open_connection(path)?;
    let transaction = connection.transaction()?;
    let current = transaction
        .query_row(
            "SELECT generation_run_id FROM active_generation_runs WHERE slot = 'semantic'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    let Some(current_id) = current else {
        return Ok(None);
    };
    let previous = transaction
        .query_row(
            "SELECT previous_active_run_id FROM mapping_run_metadata
             WHERE generation_run_id = ?1",
            [current_id],
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten();
    transaction.execute(
        "UPDATE generation_runs SET status = 'superseded' WHERE id = ?1",
        [current_id],
    )?;
    if let Some(previous_id) = previous {
        transaction.execute(
            "UPDATE active_generation_runs
             SET generation_run_id = ?1, activated_at = CURRENT_TIMESTAMP
             WHERE slot = 'semantic'",
            [previous_id],
        )?;
        transaction.execute(
            "UPDATE generation_runs SET status = 'active' WHERE id = ?1",
            [previous_id],
        )?;
    } else {
        transaction.execute(
            "DELETE FROM active_generation_runs WHERE slot = 'semantic'",
            [],
        )?;
    }
    transaction.commit()?;
    previous
        .map(|previous_id| report_run(path, previous_id))
        .transpose()
}
