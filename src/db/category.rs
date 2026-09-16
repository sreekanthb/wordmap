use super::category_path;
use crate::domain::{CategoryItem, CategoryResponse, CategoryWord};
use rusqlite::{Connection, OptionalExtension, params};

const CATEGORY_WORD_LIMIT: usize = 100;

pub(super) fn load_category(
    connection: &Connection,
    slug: &str,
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
        return Ok(None);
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
         SELECT w.lemma, s.source_sense_id, s.part_of_speech, s.short_gloss, COUNT(*) OVER ()
         FROM members
         JOIN senses s ON s.id = members.sense_id
         JOIN words w ON w.id = s.word_id
         ORDER BY members.depth, w.normalized_lemma, s.source_sense_id
         LIMIT ?2",
    )?;
    let mut rows = statement.query(params![internal_id, CATEGORY_WORD_LIMIT as i64])?;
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
    Ok(Some(CategoryResponse {
        category,
        category_path,
        truncated: total > words.len(),
        words,
        total,
        limit: CATEGORY_WORD_LIMIT,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(super::super::SCHEMA).unwrap();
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
