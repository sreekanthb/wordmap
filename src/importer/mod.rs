use flate2::read::GzDecoder;
use quick_xml::{Reader, events::Event};
use rusqlite::{Connection, Transaction, params};
use serde::Serialize;
use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

type ImportResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportStats {
    pub source: String,
    pub words: i64,
    pub senses: i64,
    pub synsets: i64,
    pub relations: i64,
    pub sense_relations: i64,
    pub categories: i64,
    pub unresolved_relations: i64,
    pub unresolved_sense_relations: i64,
}

#[derive(Default)]
struct LexicalEntryDraft {
    lemma: Option<String>,
    part_of_speech: Option<String>,
    senses: Vec<SenseDraft>,
}

struct SenseDraft {
    id: String,
    synset_id: String,
}

struct SynsetDraft {
    id: String,
    part_of_speech: Option<String>,
    lexname: Option<String>,
    definition: String,
}

pub fn import_wordnet(connection: &mut Connection, input_path: &Path) -> ImportResult<ImportStats> {
    let input = open_input(input_path)?;
    let mut reader = Reader::from_reader(input);
    // Definition text can be split around entity references. Preserve its
    // surrounding spaces so "A &amp; B" does not collapse to "A&B".
    reader.config_mut().trim_text(false);

    let transaction = connection.transaction()?;
    transaction.execute_batch(
        "CREATE TEMP TABLE IF NOT EXISTS import_relations (
             from_source_id TEXT NOT NULL,
             to_source_id TEXT NOT NULL,
             relation_type TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS temp.idx_import_relations_from
             ON import_relations(from_source_id);
         CREATE INDEX IF NOT EXISTS temp.idx_import_relations_to
             ON import_relations(to_source_id);
         CREATE INDEX IF NOT EXISTS temp.idx_import_relations_type
             ON import_relations(relation_type);
         DELETE FROM import_relations;
         CREATE TEMP TABLE IF NOT EXISTS import_sense_relations (
             from_source_id TEXT NOT NULL,
             to_source_id TEXT NOT NULL,
             relation_type TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS temp.idx_import_sense_relations_from
             ON import_sense_relations(from_source_id);
         CREATE INDEX IF NOT EXISTS temp.idx_import_sense_relations_to
             ON import_sense_relations(to_source_id);
         CREATE INDEX IF NOT EXISTS temp.idx_import_sense_relations_type
             ON import_sense_relations(relation_type);
         DELETE FROM import_sense_relations;",
    )?;

    let mut source = "oewn:unknown".to_owned();
    let mut current_entry: Option<LexicalEntryDraft> = None;
    let mut current_sense_id: Option<String> = None;
    let mut current_synset: Option<SynsetDraft> = None;
    let mut reading_definition = false;
    let mut buffer = Vec::new();

    loop {
        match reader.read_event_into(&mut buffer)? {
            Event::Start(tag) => match tag.local_name().as_ref() {
                b"Lexicon" => {
                    if let Some(version) = attribute(&reader, &tag, b"version")? {
                        source = format!("oewn:{version}");
                    }
                }
                b"LexicalEntry" => current_entry = Some(LexicalEntryDraft::default()),
                b"Lemma" => apply_lemma(&reader, &tag, current_entry.as_mut())?,
                b"Sense" => {
                    current_sense_id = Some(apply_sense(&reader, &tag, current_entry.as_mut())?)
                }
                b"SenseRelation" => {
                    stage_sense_relation(&transaction, &reader, &tag, current_sense_id.as_deref())?
                }
                b"Synset" => {
                    current_synset = Some(SynsetDraft {
                        id: required_attribute(&reader, &tag, b"id")?,
                        part_of_speech: attribute(&reader, &tag, b"partOfSpeech")?
                            .map(|value| display_part_of_speech(&value)),
                        lexname: attribute(&reader, &tag, b"lexfile")?,
                        definition: String::new(),
                    });
                }
                b"Definition" => reading_definition = true,
                b"SynsetRelation" => {
                    stage_relation(&transaction, &reader, &tag, current_synset.as_ref())?
                }
                _ => {}
            },
            Event::Empty(tag) => match tag.local_name().as_ref() {
                b"Lemma" => apply_lemma(&reader, &tag, current_entry.as_mut())?,
                b"Sense" => {
                    apply_sense(&reader, &tag, current_entry.as_mut())?;
                }
                b"SenseRelation" => {
                    stage_sense_relation(&transaction, &reader, &tag, current_sense_id.as_deref())?
                }
                b"SynsetRelation" => {
                    stage_relation(&transaction, &reader, &tag, current_synset.as_ref())?
                }
                _ => {}
            },
            Event::Text(text) if reading_definition => {
                let decoded = text.decode()?.into_owned();
                let decoded = quick_xml::escape::unescape(&decoded)?.into_owned();
                if let Some(synset) = current_synset.as_mut() {
                    synset.definition.push_str(&decoded);
                }
            }
            Event::CData(text) if reading_definition => {
                if let Some(synset) = current_synset.as_mut() {
                    synset.definition.push_str(&text.decode()?);
                }
            }
            Event::GeneralRef(reference) if reading_definition => {
                let encoded = format!("&{};", reference.decode()?);
                let resolved = quick_xml::escape::unescape(&encoded)?;
                if let Some(synset) = current_synset.as_mut() {
                    synset.definition.push_str(&resolved);
                }
            }
            Event::End(tag) => match tag.local_name().as_ref() {
                b"Definition" => reading_definition = false,
                b"Sense" => current_sense_id = None,
                b"LexicalEntry" => {
                    let entry = current_entry
                        .take()
                        .ok_or("LexicalEntry ended without a matching start tag")?;
                    upsert_lexical_entry(&transaction, &source, entry)?;
                }
                b"Synset" => {
                    let synset = current_synset
                        .take()
                        .ok_or("Synset ended without a matching start tag")?;
                    upsert_synset(&transaction, synset)?;
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }

    finalize_import(&transaction, &source)?;
    let stats = import_stats(&transaction, &source)?;
    transaction.commit()?;
    Ok(stats)
}

fn open_input(path: &Path) -> ImportResult<Box<dyn BufRead + Send>> {
    let file = File::open(path)?;
    if path.extension().is_some_and(|extension| extension == "gz") {
        Ok(Box::new(BufReader::new(GzDecoder::new(BufReader::new(
            file,
        )))))
    } else {
        Ok(Box::new(BufReader::new(file)))
    }
}

fn attribute<R: BufRead>(
    reader: &Reader<R>,
    tag: &quick_xml::events::BytesStart<'_>,
    name: &[u8],
) -> ImportResult<Option<String>> {
    for attribute in tag.attributes().with_checks(false) {
        let attribute = attribute?;
        if attribute.key.as_ref() == name {
            return Ok(Some(
                attribute
                    .decode_and_unescape_value(reader.decoder())?
                    .into_owned(),
            ));
        }
    }
    Ok(None)
}

fn required_attribute<R: BufRead>(
    reader: &Reader<R>,
    tag: &quick_xml::events::BytesStart<'_>,
    name: &[u8],
) -> ImportResult<String> {
    attribute(reader, tag, name)?.ok_or_else(|| {
        format!(
            "{} is missing required attribute {}",
            String::from_utf8_lossy(tag.local_name().as_ref()),
            String::from_utf8_lossy(name)
        )
        .into()
    })
}

fn apply_lemma<R: BufRead>(
    reader: &Reader<R>,
    tag: &quick_xml::events::BytesStart<'_>,
    entry: Option<&mut LexicalEntryDraft>,
) -> ImportResult<()> {
    let entry = entry.ok_or("Lemma found outside LexicalEntry")?;
    entry.lemma = Some(required_attribute(reader, tag, b"writtenForm")?);
    entry.part_of_speech =
        attribute(reader, tag, b"partOfSpeech")?.map(|value| display_part_of_speech(&value));
    Ok(())
}

fn apply_sense<R: BufRead>(
    reader: &Reader<R>,
    tag: &quick_xml::events::BytesStart<'_>,
    entry: Option<&mut LexicalEntryDraft>,
) -> ImportResult<String> {
    let entry = entry.ok_or("Sense found outside LexicalEntry")?;
    let id = required_attribute(reader, tag, b"id")?;
    entry.senses.push(SenseDraft {
        id: id.clone(),
        synset_id: required_attribute(reader, tag, b"synset")?,
    });
    Ok(id)
}

fn stage_sense_relation<R: BufRead>(
    transaction: &Transaction<'_>,
    reader: &Reader<R>,
    tag: &quick_xml::events::BytesStart<'_>,
    from_sense_id: Option<&str>,
) -> ImportResult<()> {
    let from_sense_id = from_sense_id.ok_or("SenseRelation found outside Sense")?;
    transaction.execute(
        "INSERT INTO import_sense_relations(from_source_id, to_source_id, relation_type)
         VALUES (?1, ?2, ?3)",
        params![
            from_sense_id,
            required_attribute(reader, tag, b"target")?,
            required_attribute(reader, tag, b"relType")?,
        ],
    )?;
    Ok(())
}

fn stage_relation<R: BufRead>(
    transaction: &Transaction<'_>,
    reader: &Reader<R>,
    tag: &quick_xml::events::BytesStart<'_>,
    synset: Option<&SynsetDraft>,
) -> ImportResult<()> {
    let synset = synset.ok_or("SynsetRelation found outside Synset")?;
    transaction.execute(
        "INSERT INTO import_relations(from_source_id, to_source_id, relation_type)
         VALUES (?1, ?2, ?3)",
        params![
            synset.id,
            required_attribute(reader, tag, b"target")?,
            required_attribute(reader, tag, b"relType")?,
        ],
    )?;
    Ok(())
}

fn upsert_lexical_entry(
    transaction: &Transaction<'_>,
    source: &str,
    entry: LexicalEntryDraft,
) -> ImportResult<()> {
    let lemma = entry.lemma.ok_or("LexicalEntry has no Lemma")?;
    let normalized = lemma.trim().to_lowercase();
    if normalized.is_empty() {
        return Err("LexicalEntry has an empty Lemma".into());
    }
    transaction.execute(
        "INSERT INTO words(lemma, normalized_lemma, language)
         VALUES (?1, ?2, 'en')
         ON CONFLICT(normalized_lemma, language) DO UPDATE SET lemma = excluded.lemma",
        params![lemma, normalized],
    )?;
    let word_id: i64 = transaction.query_row(
        "SELECT id FROM words WHERE normalized_lemma = ?1 AND language = 'en'",
        [normalized],
        |row| row.get(0),
    )?;

    for (sort_order, sense) in entry.senses.into_iter().enumerate() {
        transaction.execute(
            "INSERT INTO senses
                (source, source_sense_id, word_id, part_of_speech, source_synset_id,
                 short_gloss, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, '', ?6)
             ON CONFLICT(source_sense_id) DO UPDATE SET
                 source = excluded.source,
                 word_id = excluded.word_id,
                 part_of_speech = excluded.part_of_speech,
                 source_synset_id = excluded.source_synset_id,
                 sort_order = excluded.sort_order",
            params![
                source,
                sense.id,
                word_id,
                entry.part_of_speech,
                sense.synset_id,
                sort_order as i64,
            ],
        )?;
    }
    Ok(())
}

fn upsert_synset(transaction: &Transaction<'_>, synset: SynsetDraft) -> ImportResult<()> {
    transaction.execute(
        "INSERT INTO synsets(source_synset_id, part_of_speech, lexname, definition)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(source_synset_id) DO UPDATE SET
             part_of_speech = excluded.part_of_speech,
             lexname = excluded.lexname,
             definition = excluded.definition",
        params![
            synset.id,
            synset.part_of_speech,
            synset.lexname,
            synset.definition
        ],
    )?;
    transaction.execute(
        "INSERT INTO categories(slug, name, description)
         VALUES (?1, ?1, ?2)
         ON CONFLICT(slug) DO UPDATE SET description = excluded.description",
        params![synset.id, synset.definition],
    )?;
    Ok(())
}

fn finalize_import(transaction: &Transaction<'_>, source: &str) -> ImportResult<()> {
    transaction.execute(
        "INSERT OR IGNORE INTO sense_synsets(sense_id, synset_id)
         SELECT s.id, sy.id
         FROM senses s
         JOIN synsets sy ON sy.source_synset_id = s.source_synset_id
         WHERE s.source = ?1",
        [source],
    )?;
    transaction.execute(
        "UPDATE senses
         SET short_gloss = COALESCE(
             (SELECT sy.definition FROM synsets sy
              WHERE sy.source_synset_id = senses.source_synset_id),
             short_gloss)
         WHERE source = ?1",
        [source],
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO sense_categories
             (sense_id, category_id, assignment_type, confidence, is_primary)
         SELECT s.id, c.id, 'source', 1.0, 1
         FROM senses s
         JOIN categories c ON c.slug = s.source_synset_id
         WHERE s.source = ?1",
        [source],
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO source_relations
             (from_synset_id, to_synset_id, relation_type, source)
         SELECT source_synset.id, target_synset.id, staged.relation_type, ?1
         FROM import_relations staged
         JOIN synsets source_synset ON source_synset.source_synset_id = staged.from_source_id
         JOIN synsets target_synset ON target_synset.source_synset_id = staged.to_source_id",
        [source],
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO source_sense_relations
             (from_sense_id, to_sense_id, relation_type, source)
         SELECT source_sense.id, target_sense.id, staged.relation_type, ?1
         FROM import_sense_relations staged
         JOIN senses source_sense ON source_sense.source_sense_id = staged.from_source_id
         JOIN senses target_sense ON target_sense.source_sense_id = staged.to_source_id",
        [source],
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO category_edges
             (parent_category_id, child_category_id, relation_type, is_primary)
         SELECT parent_category.id, child_category.id, 'source-hypernym', 0
         FROM import_relations staged
         JOIN categories child_category ON child_category.slug = staged.from_source_id
         JOIN categories parent_category ON parent_category.slug = staged.to_source_id
         WHERE staged.relation_type IN ('hypernym', 'instance_hypernym')",
        [],
    )?;
    transaction.execute(
        "UPDATE category_edges
         SET is_primary = 0
         WHERE child_category_id IN (
             SELECT id FROM categories WHERE slug LIKE 'oewn-%'
         )",
        [],
    )?;
    transaction.execute(
        "UPDATE category_edges
         SET is_primary = 1
         WHERE rowid IN (
             SELECT MIN(edges.rowid)
             FROM category_edges edges
             JOIN categories child ON child.id = edges.child_category_id
             WHERE child.slug LIKE 'oewn-%'
             GROUP BY edges.child_category_id
         )",
        [],
    )?;
    transaction.execute(
        "UPDATE categories
         SET name = COALESCE(
             (SELECT w.lemma
              FROM senses s
              JOIN words w ON w.id = s.word_id
              WHERE s.source_synset_id = categories.slug
              ORDER BY s.id
              LIMIT 1),
             name)
         WHERE slug LIKE 'oewn-%'",
        [],
    )?;
    connect_user_facing_categories(transaction)?;
    Ok(())
}

/// Connect stable product categories to equivalent source-taxonomy roots.
/// This lets `emotion` browse the complete OEWN emotion subtree while the
/// source synset identity remains intact and replaceable.
fn connect_user_facing_categories(transaction: &Transaction<'_>) -> ImportResult<()> {
    // OEWN's narrow `emotion` synset excludes several families that people
    // ordinarily understand as emotions. Keep the product category coherent
    // by explicitly joining those source-backed roots without pulling in the
    // whole `feeling` tree (which also contains bodily sensations).
    const BRIDGES: [(&str, &str); 7] = [
        ("emotion", "oewn-07495208-n"), // emotion: anger, fear, anxiety, joy, love…
        ("emotion", "oewn-07499405-n"), // desire
        ("emotion", "oewn-07518499-n"), // disgust
        ("emotion", "oewn-07521808-n"), // shame
        ("emotion", "oewn-07525587-n"), // surprise
        ("emotion", "oewn-07541996-n"), // happiness
        ("emotion", "oewn-07547828-n"), // sadness
    ];
    for (parent_slug, child_slug) in BRIDGES {
        transaction.execute(
            "UPDATE category_edges
             SET is_primary = 0
             WHERE child_category_id = (SELECT id FROM categories WHERE slug = ?2)
               AND parent_category_id <> (SELECT id FROM categories WHERE slug = ?1)",
            params![parent_slug, child_slug],
        )?;
        transaction.execute(
            "INSERT INTO category_edges
                 (parent_category_id, child_category_id, relation_type, is_primary)
             SELECT parent.id, child.id, 'source-equivalent-subtree', 1
             FROM categories parent, categories child
             WHERE parent.slug = ?1 AND child.slug = ?2
             ON CONFLICT(parent_category_id, child_category_id) DO UPDATE SET
                 relation_type = excluded.relation_type,
                 is_primary = excluded.is_primary",
            params![parent_slug, child_slug],
        )?;
    }
    Ok(())
}

fn import_stats(transaction: &Transaction<'_>, source: &str) -> ImportResult<ImportStats> {
    let words = transaction.query_row(
        "SELECT COUNT(DISTINCT word_id) FROM senses WHERE source = ?1",
        [source],
        |row| row.get(0),
    )?;
    let senses = transaction.query_row(
        "SELECT COUNT(*) FROM senses WHERE source = ?1",
        [source],
        |row| row.get(0),
    )?;
    let synsets = transaction.query_row(
        "SELECT COUNT(DISTINCT source_synset_id) FROM senses WHERE source = ?1",
        [source],
        |row| row.get(0),
    )?;
    let relations = transaction.query_row(
        "SELECT COUNT(*) FROM source_relations WHERE source = ?1",
        [source],
        |row| row.get(0),
    )?;
    let sense_relations = transaction.query_row(
        "SELECT COUNT(*) FROM source_sense_relations WHERE source = ?1",
        [source],
        |row| row.get(0),
    )?;
    let categories = transaction.query_row(
        "SELECT COUNT(DISTINCT sc.category_id)
         FROM sense_categories sc
         JOIN senses s ON s.id = sc.sense_id
         WHERE s.source = ?1",
        [source],
        |row| row.get(0),
    )?;
    let unresolved_relations = transaction.query_row(
        "SELECT COUNT(*)
         FROM import_relations staged
         LEFT JOIN synsets source_synset ON source_synset.source_synset_id = staged.from_source_id
         LEFT JOIN synsets target_synset ON target_synset.source_synset_id = staged.to_source_id
         WHERE source_synset.id IS NULL OR target_synset.id IS NULL",
        [],
        |row| row.get(0),
    )?;
    let unresolved_sense_relations = transaction.query_row(
        "SELECT COUNT(*)
         FROM import_sense_relations staged
         LEFT JOIN senses source_sense ON source_sense.source_sense_id = staged.from_source_id
         LEFT JOIN senses target_sense ON target_sense.source_sense_id = staged.to_source_id
         WHERE source_sense.id IS NULL OR target_sense.id IS NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(ImportStats {
        source: source.to_owned(),
        words,
        senses,
        synsets,
        relations,
        sense_relations,
        categories,
        unresolved_relations,
        unresolved_sense_relations,
    })
}

fn display_part_of_speech(value: &str) -> String {
    match value {
        "n" => "noun",
        "v" => "verb",
        "a" | "s" => "adjective",
        "r" => "adverb",
        other => other,
    }
    .to_owned()
}
