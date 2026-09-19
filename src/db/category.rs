use super::{category_path, category_path_items, selected_generated_run};
use crate::domain::{CategoryItem, CategoryResponse, CategoryWord};
use rusqlite::{Connection, OptionalExtension, params};

const CATEGORY_WORD_LIMIT: usize = 100;

#[cfg(test)]
pub(super) fn load_category(
    connection: &Connection,
    slug: &str,
) -> rusqlite::Result<Option<CategoryResponse>> {
    load_category_for_run(connection, slug, None)
}

#[cfg(test)]
pub(super) fn load_category_for_run(
    connection: &Connection,
    slug: &str,
    preview_run_id: Option<i64>,
) -> rusqlite::Result<Option<CategoryResponse>> {
    load_category_page_for_run(connection, slug, preview_run_id, 1)
}

pub(super) fn load_category_page_for_run(
    connection: &Connection,
    slug: &str,
    preview_run_id: Option<i64>,
    page: usize,
) -> rusqlite::Result<Option<CategoryResponse>> {
    // Category metadata, membership, and total come from the same read snapshot.
    let transaction = connection.unchecked_transaction()?;
    let category = transaction
        .query_row(
            "SELECT id, slug, name FROM categories WHERE slug = ?1",
            [slug],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    CategoryItem {
                        id: row.get(1)?,
                        name: row.get(2)?,
                    },
                ))
            },
        )
        .optional()?;
    let Some((internal_id, category)) = category else {
        return load_generated_category(&transaction, slug, preview_run_id, page);
    };
    let category_path = category_path(&transaction, internal_id)?
        .into_iter()
        .map(|item| CategoryItem {
            id: item.slug,
            name: item.name,
        })
        .collect();

    // Track the shortest descendant depth while preventing cycles within each
    // traversal path. Broad category families are selected before their very
    // specific descendants, then ordered deterministically within each depth.
    let mut statement = transaction.prepare(
        "WITH RECURSIVE walk(id, depth, path) AS (
             SELECT ?1, 0, printf(',%d,', ?1)
             UNION ALL
             SELECT edges.child_category_id, walk.depth + 1,
                    walk.path || edges.child_category_id || ','
             FROM category_edges edges JOIN walk ON edges.parent_category_id = walk.id
             WHERE instr(walk.path, printf(',%d,', edges.child_category_id)) = 0
         ), subtree(id, depth) AS (
             SELECT id, MIN(depth) FROM walk GROUP BY id
         ), members(sense_id, depth) AS (
             SELECT membership.sense_id, MIN(subtree.depth)
             FROM sense_categories membership JOIN subtree ON subtree.id = membership.category_id
             GROUP BY membership.sense_id
         )
         SELECT w.lemma, s.source_sense_id, s.part_of_speech,
                COALESCE(NULLIF(s.full_gloss, ''), s.short_gloss), COUNT(*) OVER ()
         FROM members
         JOIN senses s ON s.id = members.sense_id
         JOIN words w ON w.id = s.word_id
         ORDER BY members.depth, w.normalized_lemma, s.source_sense_id
         LIMIT ?2 OFFSET ?3",
    )?;
    let offset = i64::try_from((page - 1) * CATEGORY_WORD_LIMIT).unwrap_or(i64::MAX);
    let mut rows = statement.query(params![internal_id, CATEGORY_WORD_LIMIT as i64, offset])?;
    let mut words = Vec::new();
    let mut total = 0;
    while let Some(row) = rows.next()? {
        total = row.get::<_, i64>(4)? as usize;
        words.push(CategoryWord {
            word: row.get(0)?,
            sense_id: row.get(1)?,
            part_of_speech: row.get(2)?,
            gloss: row.get(3)?,
        });
    }
    if words.is_empty() && page > 1 {
        total = transaction.query_row(
            "WITH RECURSIVE walk(id, path) AS (
                 SELECT ?1, printf(',%d,', ?1)
                 UNION ALL
                 SELECT edges.child_category_id, walk.path || edges.child_category_id || ','
                 FROM category_edges edges JOIN walk ON edges.parent_category_id = walk.id
                 WHERE instr(walk.path, printf(',%d,', edges.child_category_id)) = 0
             )
             SELECT COUNT(DISTINCT membership.sense_id)
             FROM sense_categories membership JOIN walk ON walk.id = membership.category_id",
            [internal_id],
            |row| row.get::<_, i64>(0),
        )? as usize;
    }
    Ok(Some(CategoryResponse {
        category,
        category_path,
        truncated: page.saturating_mul(CATEGORY_WORD_LIMIT) < total,
        words,
        total,
        limit: CATEGORY_WORD_LIMIT,
        page,
    }))
}

fn load_generated_category(
    connection: &Connection,
    slug: &str,
    preview_run_id: Option<i64>,
    page: usize,
) -> rusqlite::Result<Option<CategoryResponse>> {
    let run_id = selected_generated_run(connection, preview_run_id)?;
    let Some(run_id) = run_id else {
        return Ok(None);
    };
    let category = connection
        .query_row(
            "SELECT slug, name FROM generated_categories
             WHERE generation_run_id = ?1 AND slug = ?2",
            params![run_id, slug],
            |row| {
                Ok(CategoryItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            },
        )
        .optional()?;
    let Some(category) = category else {
        return Ok(None);
    };
    let category_path = generated_category_path(connection, run_id, slug)?;
    let mut statement = connection.prepare(
        "WITH RECURSIVE subtree(slug, depth, path) AS (
             SELECT ?2, 0, ',' || ?2 || ','
             UNION ALL
             SELECT edge.child_slug, subtree.depth + 1,
                    subtree.path || edge.child_slug || ','
             FROM generated_category_edges edge
             JOIN subtree ON subtree.slug = edge.parent_slug
             WHERE edge.generation_run_id = ?1
               AND instr(subtree.path, ',' || edge.child_slug || ',') = 0
         ), members(sense_id, depth) AS (
             SELECT membership.sense_id, MIN(subtree.depth)
             FROM subtree
             JOIN generated_category_candidates link
               ON link.generation_run_id = ?1 AND link.category_slug = subtree.slug
             JOIN mapping_candidates candidate
               ON candidate.generation_run_id = link.generation_run_id
              AND candidate.candidate_id = link.candidate_id
             JOIN mapping_synset_accounting accounting
               ON accounting.generation_run_id = candidate.generation_run_id
              AND accounting.candidate_id = candidate.candidate_id
             JOIN sense_synsets membership ON membership.synset_id = accounting.synset_id
             WHERE candidate.status IN ('enriched', 'not_comparable', 'insufficient_members')
             GROUP BY membership.sense_id
         )
         SELECT word.lemma, sense.source_sense_id, sense.part_of_speech,
                COALESCE(NULLIF(sense.full_gloss, ''), sense.short_gloss), COUNT(*) OVER ()
         FROM members
         JOIN senses sense ON sense.id = members.sense_id
         JOIN words word ON word.id = sense.word_id
         ORDER BY members.depth, word.normalized_lemma, sense.source_sense_id
         LIMIT ?3 OFFSET ?4",
    )?;
    let offset = i64::try_from((page - 1) * CATEGORY_WORD_LIMIT).unwrap_or(i64::MAX);
    let mut rows = statement.query(params![run_id, slug, CATEGORY_WORD_LIMIT as i64, offset])?;
    let mut words = Vec::new();
    let mut total = 0;
    while let Some(row) = rows.next()? {
        total = row.get::<_, i64>(4)? as usize;
        words.push(CategoryWord {
            word: row.get(0)?,
            sense_id: row.get(1)?,
            part_of_speech: row.get(2)?,
            gloss: row.get(3)?,
        });
    }
    if words.is_empty() && page > 1 {
        total = connection.query_row(
            "WITH RECURSIVE subtree(slug, path) AS (
                 SELECT ?2, ',' || ?2 || ','
                 UNION ALL
                 SELECT edge.child_slug, subtree.path || edge.child_slug || ','
                 FROM generated_category_edges edge
                 JOIN subtree ON subtree.slug = edge.parent_slug
                 WHERE edge.generation_run_id = ?1
                   AND instr(subtree.path, ',' || edge.child_slug || ',') = 0
             )
             SELECT COUNT(DISTINCT membership.sense_id)
             FROM subtree
             JOIN generated_category_candidates link
               ON link.generation_run_id = ?1 AND link.category_slug = subtree.slug
             JOIN mapping_candidates candidate
               ON candidate.generation_run_id = link.generation_run_id
              AND candidate.candidate_id = link.candidate_id
             JOIN mapping_synset_accounting accounting
               ON accounting.generation_run_id = candidate.generation_run_id
              AND accounting.candidate_id = candidate.candidate_id
             JOIN sense_synsets membership ON membership.synset_id = accounting.synset_id
             WHERE candidate.status IN ('enriched', 'not_comparable', 'insufficient_members')",
            params![run_id, slug],
            |row| row.get::<_, i64>(0),
        )? as usize;
    }
    Ok(Some(CategoryResponse {
        category,
        category_path,
        truncated: page.saturating_mul(CATEGORY_WORD_LIMIT) < total,
        words,
        total,
        limit: CATEGORY_WORD_LIMIT,
        page,
    }))
}

fn generated_category_path(
    connection: &Connection,
    run_id: i64,
    start_slug: &str,
) -> rusqlite::Result<Vec<CategoryItem>> {
    let mut slug = start_slug.to_owned();
    let mut current_first = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let base_parent = loop {
        if !seen.insert(slug.clone()) {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let item = connection.query_row(
            "SELECT slug, name FROM generated_categories
             WHERE generation_run_id = ?1 AND slug = ?2",
            params![run_id, slug],
            |row| {
                Ok(CategoryItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            },
        )?;
        current_first.push(item);
        let parent = connection
            .query_row(
                "SELECT parent_slug FROM generated_category_edges
                 WHERE generation_run_id = ?1 AND child_slug = ?2
                 ORDER BY is_primary DESC, parent_slug LIMIT 1",
                params![run_id, slug],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        if let Some(parent) = parent {
            slug = parent;
            continue;
        }
        break connection
            .query_row(
                "SELECT parent_category_id FROM generated_category_base_parents
                 WHERE generation_run_id = ?1 AND child_slug = ?2
                 ORDER BY is_primary DESC, parent_category_id LIMIT 1",
                params![run_id, slug],
                |row| row.get::<_, i64>(0),
            )
            .optional()?;
    };
    current_first.reverse();
    let mut path = match base_parent {
        Some(parent_id) => category_path_items(category_path(connection, parent_id)?),
        None => Vec::new(),
    };
    path.extend(current_first);
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(super::super::SCHEMA).unwrap();
        connection
            .execute_batch(super::super::MAPPING_SCHEMA)
            .unwrap();
        connection.execute_batch(super::super::FIXTURES).unwrap();
        connection
    }

    #[test]
    fn category_includes_descendants_and_keeps_matching_senses() {
        let connection = fixture_connection();
        let emotion = load_category(&connection, "emotion").unwrap().unwrap();
        assert_eq!(emotion.total, 9);
        assert!(!emotion.truncated);
        assert_eq!(emotion.category_path.last().unwrap().id, "emotion");
        assert!(
            emotion
                .words
                .iter()
                .any(|word| word.sense_id == "fixture:anger:emotion")
        );
        assert!(!emotion.words.iter().any(|word| word.word == "chair"));

        let organization = load_category(&connection, "organization").unwrap().unwrap();
        let bank = organization
            .words
            .iter()
            .filter(|word| word.word == "bank")
            .collect::<Vec<_>>();
        assert_eq!(bank.len(), 1);
        assert_eq!(bank[0].sense_id, "fixture:bank:financial");
    }

    #[test]
    fn category_deduplicates_paths_and_terminates_descendant_cycles() {
        let connection = fixture_connection();
        connection
            .execute_batch(
                "INSERT INTO categories(id, slug, name) VALUES
                 (9000, 'root-test', 'Root'), (9001, 'left-test', 'Left'),
                 (9002, 'right-test', 'Right'), (9003, 'shared-test', 'Shared');
             INSERT INTO category_edges(parent_category_id, child_category_id) VALUES
                 (9000, 9001), (9000, 9002), (9001, 9003), (9002, 9003), (9003, 9001);
             INSERT INTO sense_categories(sense_id, category_id, assignment_type) VALUES
                 (103, 9000, 'manual'), (103, 9001, 'manual'), (103, 9003, 'manual'),
                 (104, 9003, 'manual');",
            )
            .unwrap();
        let root = load_category(&connection, "root-test").unwrap().unwrap();
        assert_eq!(root.total, 2);
        assert_eq!(
            root.words
                .iter()
                .map(|word| word.word.as_str())
                .collect::<Vec<_>>(),
            ["anger", "fury"]
        );
    }

    #[test]
    fn category_limits_to_100_without_direction_enrichment_and_distinguishes_empty() {
        let connection = fixture_connection();
        connection
            .execute_batch(
                "INSERT INTO categories(id, slug, name) VALUES (9000, 'large-test', 'Large')",
            )
            .unwrap();
        let empty = load_category(&connection, "large-test").unwrap().unwrap();
        assert_eq!(empty.total, 0);
        assert!(empty.words.is_empty());
        assert!(!empty.truncated);
        assert!(
            load_category(&connection, "missing-category")
                .unwrap()
                .is_none()
        );

        for index in (0..105).rev() {
            let id = 9000 + index;
            let lemma = format!("sample {index:03}");
            connection
                .execute(
                    "INSERT INTO words(id, lemma, normalized_lemma) VALUES (?1, ?2, ?2)",
                    params![id, lemma],
                )
                .unwrap();
            connection.execute("INSERT INTO senses(id, source, source_sense_id, word_id, short_gloss) VALUES (?1, 'test', ?2, ?1, 'uncurated test sense')", params![id, format!("test:{index:03}")]).unwrap();
            connection.execute("INSERT INTO sense_categories(sense_id, category_id, assignment_type) VALUES (?1, 9000, 'manual')", [id]).unwrap();
        }
        let first = load_category(&connection, "large-test").unwrap().unwrap();
        assert_eq!(
            first,
            load_category(&connection, "large-test").unwrap().unwrap()
        );
        assert_eq!(first.total, 105);
        assert_eq!(first.limit, 100);
        assert_eq!(first.words.len(), 100);
        assert!(first.truncated);
        assert_eq!(first.words.first().unwrap().word, "sample 000");
        assert_eq!(first.words.last().unwrap().word, "sample 099");
        connection.execute(
            "UPDATE senses SET full_gloss = 'the complete meaning of sample one hundred' WHERE id = 9100",
            [],
        ).unwrap();
        let second = load_category_page_for_run(&connection, "large-test", None, 2)
            .unwrap()
            .unwrap();
        assert_eq!(second.page, 2);
        assert_eq!(second.total, 105);
        assert_eq!(second.words.len(), 5);
        assert_eq!(second.words.first().unwrap().word, "sample 100");
        assert_eq!(
            second.words.first().unwrap().gloss,
            "the complete meaning of sample one hundred"
        );
        assert_eq!(second.words.last().unwrap().word, "sample 104");
        assert!(!second.truncated);
        let beyond = load_category_page_for_run(&connection, "large-test", None, 3)
            .unwrap()
            .unwrap();
        assert_eq!(beyond.total, 105);
        assert!(beyond.words.is_empty());
        let sense = super::super::load_sense(&connection, "test:000")
            .unwrap()
            .unwrap();
        assert_eq!(sense.sense.word, "sample 000");
        assert!(sense.directions.is_empty());

        connection.execute_batch(
            "INSERT INTO senses(id, source, source_sense_id, word_id, short_gloss)
                 VALUES (9200, 'test', 'test:000:another', 9000, 'another category-matching meaning');
             INSERT INTO sense_categories(sense_id, category_id, assignment_type)
                 VALUES (9200, 9000, 'manual');",
        ).unwrap();
        let tied = load_category(&connection, "large-test").unwrap().unwrap();
        assert_eq!(tied.total, 106);
        assert_eq!(tied.words.len(), 100);
        assert_eq!(tied.words[0].sense_id, "test:000");
        assert_eq!(tied.words[1].sense_id, "test:000:another");
    }
}
