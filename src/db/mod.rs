mod category;

use crate::{
    domain::{
        CategoryItem, CategoryResponse, DirectionBinding, DirectionNavigation, Neighbor,
        SearchResponse, SearchResult, SemanticRelation, SenseIdentity, SenseResponse, SenseSummary,
        WordResponse, applicable_directions,
    },
    error::AppError,
    importer::{ImportStats, import_wordnet},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::{collections::HashSet, path::PathBuf, sync::Arc};

const SCHEMA: &str = include_str!("../../migrations/001_initial.sql");
const FIXTURES: &str = include_str!("../../fixtures/001_demo.sql");

#[derive(Clone, Debug)]
pub struct Database {
    path: Arc<PathBuf>,
}

#[derive(Debug)]
struct CategoryRecord {
    id: i64,
    slug: String,
    name: String,
}

#[derive(Debug)]
struct RankedMember {
    internal_sense_id: i64,
    sense_id: String,
    word: String,
    gloss: String,
    rank_group: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CoverageReport {
    pub words: i64,
    pub senses: i64,
    pub categorized_senses: i64,
    pub senses_with_directions: i64,
    pub senses_with_navigable_neighbors: i64,
    pub categories: i64,
    pub directions: i64,
    pub validation_errors: i64,
}

impl Database {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Arc::new(path.into()),
        }
    }

    pub async fn initialize(&self) -> Result<(), AppError> {
        self.with_connection(|connection| {
            connection.execute_batch(SCHEMA)?;
            connection.execute_batch(FIXTURES)?;
            Ok(())
        })
        .await
    }

    pub async fn import_wordnet(&self, input_path: PathBuf) -> Result<ImportStats, AppError> {
        let database_path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            let mut connection = Connection::open(database_path.as_ref())
                .map_err(|error| AppError::Import(error.to_string()))?;
            connection
                .pragma_update(None, "foreign_keys", "ON")
                .map_err(|error| AppError::Import(error.to_string()))?;
            import_wordnet(&mut connection, &input_path)
                .map_err(|error| AppError::Import(error.to_string()))
        })
        .await?
    }

    pub async fn coverage(&self) -> Result<CoverageReport, AppError> {
        self.with_connection(load_coverage).await
    }

    pub async fn search(&self, query: String) -> Result<SearchResponse, AppError> {
        let normalized = normalize_search(&query);
        if normalized.is_empty() {
            return Ok(SearchResponse {
                query,
                results: Vec::new(),
            });
        }
        let pattern = format!("{}%", escape_like(&normalized));
        let response_query = query.clone();

        let results = self
            .with_connection(move |connection| {
                let mut statement = connection.prepare(
                    "SELECT lemma FROM words
                     WHERE normalized_lemma LIKE ?1 ESCAPE '\\'
                     ORDER BY CASE WHEN normalized_lemma = ?2 THEN 0 ELSE 1 END,
                              length(normalized_lemma), normalized_lemma
                     LIMIT 12",
                )?;
                statement
                    .query_map(params![pattern, normalized], |row| {
                        Ok(SearchResult { word: row.get(0)? })
                    })?
                    .collect::<Result<Vec<_>, _>>()
            })
            .await?;

        Ok(SearchResponse {
            query: response_query,
            results,
        })
    }

    pub async fn word(&self, requested_word: String) -> Result<WordResponse, AppError> {
        let normalized = normalize_search(&requested_word);
        let word = self
            .with_connection(move |connection| load_word(connection, &normalized))
            .await?;
        word.ok_or_else(|| AppError::word_not_found(&requested_word))
    }

    pub async fn sense(&self, requested_sense_id: String) -> Result<SenseResponse, AppError> {
        let lookup_id = requested_sense_id.clone();
        let sense = self
            .with_connection(move |connection| load_sense(connection, &lookup_id))
            .await?;
        sense.ok_or_else(|| AppError::sense_not_found(&requested_sense_id))
    }

    pub async fn category(
        &self,
        requested_category_id: String,
    ) -> Result<CategoryResponse, AppError> {
        let lookup_id = requested_category_id.clone();
        let category = self
            .with_connection(move |connection| category::load_category(connection, &lookup_id))
            .await?;
        category.ok_or_else(|| AppError::category_not_found(&requested_category_id))
    }

    async fn with_connection<T, F>(&self, operation: F) -> Result<T, AppError>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, rusqlite::Error> + Send + 'static,
    {
        let path = Arc::clone(&self.path);
        tokio::task::spawn_blocking(move || {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent)
                    .map_err(|_| rusqlite::Error::InvalidPath((*path).clone()))?;
            }
            let connection = Connection::open(path.as_ref())?;
            connection.pragma_update(None, "foreign_keys", "ON")?;
            connection.busy_timeout(std::time::Duration::from_secs(5))?;
            operation(&connection)
        })
        .await?
        .map_err(AppError::from)
    }
}

fn normalize_search(value: &str) -> String {
    value.trim().to_lowercase()
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn load_word(connection: &Connection, normalized: &str) -> rusqlite::Result<Option<WordResponse>> {
    let word = connection
        .query_row(
            "SELECT id, lemma FROM words WHERE normalized_lemma = ?1 LIMIT 1",
            [normalized],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((word_id, lemma)) = word else {
        return Ok(None);
    };

    let mut statement = connection.prepare(
        "SELECT s.source_sense_id, s.part_of_speech, s.short_gloss,
                (SELECT sc.category_id FROM sense_categories sc
                 WHERE sc.sense_id = s.id
                 ORDER BY sc.is_primary DESC, sc.category_id
                 LIMIT 1)
         FROM senses s
         WHERE s.word_id = ?1
         ORDER BY s.sort_order, s.id",
    )?;
    let rows = statement.query_map([word_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, Option<i64>>(3)?,
        ))
    })?;

    let mut senses = Vec::new();
    for row in rows {
        let (id, part_of_speech, gloss, category_id) = row?;
        let category_path = match category_id {
            Some(id) => category_path_names(category_path(connection, id)?),
            None => Vec::new(),
        };
        senses.push(SenseSummary {
            id,
            part_of_speech,
            gloss,
            category_path,
        });
    }

    let Some(default) = senses.first() else {
        return Ok(None);
    };
    Ok(Some(WordResponse {
        word: lemma,
        default_sense_id: default.id.clone(),
        senses,
    }))
}

fn load_sense(
    connection: &Connection,
    requested_sense_id: &str,
) -> rusqlite::Result<Option<SenseResponse>> {
    let base = connection
        .query_row(
            "SELECT s.id, s.source_sense_id, w.lemma, s.part_of_speech,
                    s.short_gloss, sc.category_id
             FROM senses s
             JOIN words w ON w.id = s.word_id
             JOIN sense_categories sc ON sc.sense_id = s.id
             WHERE s.source_sense_id = ?1
             ORDER BY sc.is_primary DESC, sc.category_id
             LIMIT 1",
            [requested_sense_id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            },
        )
        .optional()?;
    let Some((internal_sense_id, sense_id, word, part_of_speech, gloss, category_id)) = base else {
        return Ok(None);
    };

    let path = category_path(connection, category_id)?;
    let ancestry_current_first: Vec<i64> = path.iter().rev().map(|item| item.id).collect();
    let bindings = direction_bindings(connection, &ancestry_current_first)?;
    let applicable = applicable_directions(&ancestry_current_first, bindings);
    let focus = Neighbor {
        sense_id: sense_id.clone(),
        word: word.clone(),
        gloss: gloss.clone(),
    };

    let mut directions = Vec::new();
    for binding in applicable {
        let Some(ranking_id) =
            find_ranking(connection, binding.direction_id, &ancestry_current_first)?
        else {
            continue;
        };
        let members = ranking_members(connection, ranking_id)?;
        let Some(focus_rank) = members
            .iter()
            .find(|member| member.internal_sense_id == internal_sense_id)
            .map(|member| member.rank_group)
        else {
            continue;
        };

        let lower = members
            .iter()
            .filter(|member| member.rank_group < focus_rank)
            .rev()
            .map(member_to_neighbor)
            .collect();
        let higher = members
            .iter()
            .filter(|member| member.rank_group > focus_rank)
            .map(member_to_neighbor)
            .collect();
        directions.push(DirectionNavigation {
            id: binding.slug,
            name: binding.name,
            low_label: binding.low_label,
            high_label: binding.high_label,
            lower,
            focus: focus.clone(),
            higher,
        });
    }

    let relations = semantic_relations(connection, internal_sense_id)?;
    Ok(Some(SenseResponse {
        sense: SenseIdentity {
            id: sense_id,
            word,
            part_of_speech,
            gloss,
        },
        category_path: category_path_items(path),
        directions,
        relations,
    }))
}

fn category_path(
    connection: &Connection,
    start_category_id: i64,
) -> rusqlite::Result<Vec<CategoryRecord>> {
    let mut current = Some(start_category_id);
    let mut seen = HashSet::new();
    let mut path = Vec::new();

    while let Some(category_id) = current {
        if !seen.insert(category_id) {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let category = connection.query_row(
            "SELECT id, slug, name FROM categories WHERE id = ?1",
            [category_id],
            |row| {
                Ok(CategoryRecord {
                    id: row.get(0)?,
                    slug: row.get(1)?,
                    name: row.get(2)?,
                })
            },
        )?;
        path.push(category);
        current = connection
            .query_row(
                "SELECT parent_category_id FROM category_edges
                 WHERE child_category_id = ?1
                 ORDER BY is_primary DESC, parent_category_id
                 LIMIT 1",
                [category_id],
                |row| row.get(0),
            )
            .optional()?;
    }
    path.reverse();
    Ok(path)
}

fn category_path_names(path: Vec<CategoryRecord>) -> Vec<String> {
    let mut names = Vec::new();
    for category in path {
        if names
            .last()
            .is_some_and(|name: &String| name.eq_ignore_ascii_case(&category.name))
        {
            continue;
        }
        names.push(category.name);
    }
    names
}

fn category_path_items(path: Vec<CategoryRecord>) -> Vec<CategoryItem> {
    let mut items = Vec::new();
    for category in path {
        if items
            .last()
            .is_some_and(|item: &CategoryItem| item.name.eq_ignore_ascii_case(&category.name))
        {
            continue;
        }
        items.push(CategoryItem {
            id: category.slug,
            name: category.name,
        });
    }
    items
}

fn direction_bindings(
    connection: &Connection,
    ancestry: &[i64],
) -> rusqlite::Result<Vec<DirectionBinding>> {
    let mut bindings = Vec::new();
    let mut statement = connection.prepare(
        "SELECT cd.category_id, d.id, d.slug, d.name, d.low_label, d.high_label,
                cd.inherit_to_children, cd.priority
         FROM category_directions cd
         JOIN directions d ON d.id = cd.direction_id
         WHERE cd.category_id = ?1",
    )?;
    for category_id in ancestry {
        let rows = statement.query_map([category_id], |row| {
            Ok(DirectionBinding {
                category_id: row.get(0)?,
                direction_id: row.get(1)?,
                slug: row.get(2)?,
                name: row.get(3)?,
                low_label: row.get(4)?,
                high_label: row.get(5)?,
                inherit_to_children: row.get::<_, i64>(6)? != 0,
                priority: row.get(7)?,
            })
        })?;
        bindings.extend(rows.collect::<Result<Vec<_>, _>>()?);
    }
    Ok(bindings)
}

fn find_ranking(
    connection: &Connection,
    direction_id: i64,
    ancestry: &[i64],
) -> rusqlite::Result<Option<i64>> {
    for category_id in ancestry {
        let ranking = connection
            .query_row(
                "SELECT id FROM direction_rankings
                 WHERE direction_id = ?1 AND category_id = ?2
                 ORDER BY id DESC LIMIT 1",
                params![direction_id, category_id],
                |row| row.get(0),
            )
            .optional()?;
        if ranking.is_some() {
            return Ok(ranking);
        }
    }
    Ok(None)
}

fn ranking_members(
    connection: &Connection,
    ranking_id: i64,
) -> rusqlite::Result<Vec<RankedMember>> {
    let mut statement = connection.prepare(
        "SELECT s.id, s.source_sense_id, w.lemma,
                COALESCE(NULLIF(s.full_gloss, ''), s.short_gloss), drm.rank_group
         FROM direction_ranking_members drm
         JOIN senses s ON s.id = drm.sense_id
         JOIN words w ON w.id = s.word_id
         WHERE drm.ranking_id = ?1
         ORDER BY drm.rank_group, w.normalized_lemma, s.id",
    )?;
    statement
        .query_map([ranking_id], |row| {
            Ok(RankedMember {
                internal_sense_id: row.get(0)?,
                sense_id: row.get(1)?,
                word: row.get(2)?,
                gloss: row.get(3)?,
                rank_group: row.get(4)?,
            })
        })?
        .collect()
}

fn member_to_neighbor(member: &RankedMember) -> Neighbor {
    Neighbor {
        sense_id: member.sense_id.clone(),
        word: member.word.clone(),
        gloss: member.gloss.clone(),
    }
}

fn semantic_relations(
    connection: &Connection,
    internal_sense_id: i64,
) -> rusqlite::Result<Vec<SemanticRelation>> {
    let mut statement = connection.prepare(
        "SELECT sr.relation_type, s.source_sense_id, w.lemma,
                COALESCE(NULLIF(s.full_gloss, ''), s.short_gloss)
         FROM semantic_relations sr
         JOIN senses s ON s.id = sr.to_sense_id
         JOIN words w ON w.id = s.word_id
         WHERE sr.from_sense_id = ?1
         ORDER BY sr.relation_type, w.normalized_lemma",
    )?;
    statement
        .query_map([internal_sense_id], |row| {
            Ok(SemanticRelation {
                relation_type: row.get(0)?,
                target: Neighbor {
                    sense_id: row.get(1)?,
                    word: row.get(2)?,
                    gloss: row.get(3)?,
                },
            })
        })?
        .collect()
}

fn load_coverage(connection: &Connection) -> rusqlite::Result<CoverageReport> {
    let words = connection.query_row("SELECT COUNT(*) FROM words", [], |row| row.get(0))?;
    let senses = connection.query_row("SELECT COUNT(*) FROM senses", [], |row| row.get(0))?;
    let categorized_senses = connection.query_row(
        "SELECT COUNT(DISTINCT sense_id) FROM sense_categories",
        [],
        |row| row.get(0),
    )?;
    let senses_with_directions = connection.query_row(
        "WITH RECURSIVE memberships(sense_id, category_id, is_origin) AS (
             SELECT sense_id, category_id, 1 FROM sense_categories
             UNION
             SELECT memberships.sense_id, edges.parent_category_id, 0
             FROM memberships
             JOIN category_edges edges ON edges.child_category_id = memberships.category_id
         )
         SELECT COUNT(DISTINCT memberships.sense_id)
         FROM memberships
         JOIN category_directions bindings ON bindings.category_id = memberships.category_id
         WHERE memberships.is_origin = 1 OR bindings.inherit_to_children = 1",
        [],
        |row| row.get(0),
    )?;
    let senses_with_navigable_neighbors = connection.query_row(
        "SELECT COUNT(DISTINCT member.sense_id)
         FROM direction_ranking_members member
         WHERE EXISTS (
             SELECT 1 FROM direction_ranking_members other
             WHERE other.ranking_id = member.ranking_id
               AND other.rank_group <> member.rank_group
         )",
        [],
        |row| row.get(0),
    )?;
    let categories =
        connection.query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))?;
    let directions =
        connection.query_row("SELECT COUNT(*) FROM directions", [], |row| row.get(0))?;
    let validation_errors = connection.query_row(
        "SELECT COUNT(*) FROM validation_results
         WHERE status NOT IN ('ok', 'passed', 'valid')",
        [],
        |row| row.get(0),
    )?;
    Ok(CoverageReport {
        words,
        senses,
        categorized_senses,
        senses_with_directions,
        senses_with_navigable_neighbors,
        categories,
        directions,
        validation_errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DATABASE: AtomicU64 = AtomicU64::new(1);

    fn test_database() -> Database {
        let id = NEXT_DATABASE.fetch_add(1, Ordering::Relaxed);
        Database::new(std::env::temp_dir().join(format!(
            "wordmap-db-test-{}-{id}.sqlite3",
            std::process::id()
        )))
    }

    #[tokio::test]
    async fn fixture_lookup_preserves_nearest_first_neighbor_order() {
        let database = test_database();
        database.initialize().await.expect("initialize fixtures");

        let anger = database
            .sense("fixture:anger:emotion".to_owned())
            .await
            .expect("load anger");
        let intensity = anger
            .directions
            .iter()
            .find(|direction| direction.id == "intensity")
            .expect("intensity direction");

        assert_eq!(
            intensity
                .lower
                .iter()
                .map(|neighbor| neighbor.word.as_str())
                .collect::<Vec<_>>(),
            ["irritation", "annoyance"]
        );
        assert_eq!(
            intensity
                .higher
                .iter()
                .map(|neighbor| neighbor.word.as_str())
                .collect::<Vec<_>>(),
            ["fury", "rage"]
        );
        assert_eq!(intensity.higher[0].gloss, "wild or violent anger");
    }

    #[tokio::test]
    async fn word_lookup_keeps_bank_senses_separate() {
        let database = test_database();
        database.initialize().await.expect("initialize fixtures");
        let bank = database.word("BANK".to_owned()).await.expect("load bank");

        assert_eq!(bank.senses.len(), 2);
        assert_ne!(bank.senses[0].category_path, bank.senses[1].category_path);
    }

    #[tokio::test]
    async fn wordnet_import_is_idempotent_and_preserves_source_ids() {
        let database = test_database();
        database.initialize().await.expect("initialize fixtures");
        let id = NEXT_DATABASE.fetch_add(1, Ordering::Relaxed);
        let input_path = std::env::temp_dir().join(format!(
            "wordmap-import-test-{}-{id}.xml",
            std::process::id()
        ));
        std::fs::write(
            &input_path,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="oewn" language="en" version="test">
    <LexicalEntry id="oewn-entity-n">
      <Lemma writtenForm="sample entity" partOfSpeech="n"/>
      <Sense id="oewn-sample_entity__1.00.00.." synset="oewn-test-root-n"/>
    </LexicalEntry>
    <LexicalEntry id="oewn-chair-n">
      <Lemma writtenForm="sample chair" partOfSpeech="n"/>
      <Sense id="oewn-sample_chair__1.00.00.." synset="oewn-test-chair-n"/>
    </LexicalEntry>
    <Synset id="oewn-test-root-n" partOfSpeech="n" lexfile="noun.Tops">
      <Definition>a test entity</Definition>
    </Synset>
    <Synset id="oewn-test-chair-n" partOfSpeech="n" lexfile="noun.artifact">
      <Definition>a test seat &amp; fixture</Definition>
      <SynsetRelation relType="hypernym" target="oewn-test-root-n"/>
    </Synset>
  </Lexicon>
</LexicalResource>"#,
        )
        .expect("write miniature WordNet XML");

        let first = database
            .import_wordnet(input_path.clone())
            .await
            .expect("first import");
        let second = database
            .import_wordnet(input_path.clone())
            .await
            .expect("second import");
        assert_eq!(first, second);
        assert_eq!(first.words, 2);
        assert_eq!(first.senses, 2);
        assert_eq!(first.unresolved_relations, 0);

        let chair = database
            .word("sample chair".to_owned())
            .await
            .expect("imported word lookup");
        assert_eq!(chair.senses[0].id, "oewn-sample_chair__1.00.00..");
        assert_eq!(chair.senses[0].gloss, "a test seat & fixture");
        assert_eq!(
            chair.senses[0].category_path,
            ["sample entity", "sample chair"]
        );

        std::fs::remove_file(input_path).expect("remove miniature XML");
    }

    #[tokio::test]
    async fn wordnet_emotion_subtree_joins_the_user_facing_emotion_category() {
        let database = test_database();
        database.initialize().await.expect("initialize fixtures");
        let id = NEXT_DATABASE.fetch_add(1, Ordering::Relaxed);
        let input_path = std::env::temp_dir().join(format!(
            "wordmap-emotion-import-test-{}-{id}.xml",
            std::process::id()
        ));
        std::fs::write(
            &input_path,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource>
  <Lexicon id="oewn" language="en" version="test">
    <LexicalEntry id="oewn-emotion-n"><Lemma writtenForm="emotion" partOfSpeech="n"/><Sense id="oewn-emotion-test" synset="oewn-07495208-n"/></LexicalEntry>
    <LexicalEntry id="oewn-joy-n"><Lemma writtenForm="joy" partOfSpeech="n"/><Sense id="oewn-joy-test" synset="oewn-test-joy-n"/></LexicalEntry>
    <LexicalEntry id="oewn-sadness-n"><Lemma writtenForm="sadness" partOfSpeech="n"/><Sense id="oewn-sadness-test" synset="oewn-07547828-n"/></LexicalEntry>
    <Synset id="oewn-07495208-n" partOfSpeech="n" lexfile="noun.feeling"><Definition>any strong feeling</Definition></Synset>
    <Synset id="oewn-test-joy-n" partOfSpeech="n" lexfile="noun.feeling"><Definition>the emotion of great happiness</Definition><SynsetRelation relType="hypernym" target="oewn-07495208-n"/></Synset>
    <Synset id="oewn-07547828-n" partOfSpeech="n" lexfile="noun.feeling"><Definition>emotions experienced when not in a state of well-being</Definition></Synset>
  </Lexicon>
</LexicalResource>"#,
        )
        .expect("write emotion WordNet XML");
        database
            .import_wordnet(input_path.clone())
            .await
            .expect("import emotion subtree");

        let emotion = database
            .category("emotion".to_owned())
            .await
            .expect("load product emotion category");
        assert!(emotion.words.iter().any(|member| member.word == "joy"));
        assert!(emotion.words.iter().any(|member| member.word == "sadness"));
        assert!(emotion.words.iter().any(|member| member.word == "anger"));
        let joy = database
            .sense("oewn-joy-test".to_owned())
            .await
            .expect("load imported joy sense");
        assert_eq!(
            joy.category_path
                .iter()
                .map(|category| category.name.as_str())
                .collect::<Vec<_>>(),
            ["state", "mental state", "emotion", "joy"]
        );
        std::fs::remove_file(input_path).expect("remove emotion XML");
    }

    #[test]
    fn search_normalization_and_wildcard_escaping_are_deterministic() {
        assert_eq!(normalize_search("  AnG  "), "ang");
        assert_eq!(escape_like("10_%\\"), "10\\_\\%\\\\");
    }
}
