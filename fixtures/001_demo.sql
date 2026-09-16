INSERT OR IGNORE INTO generation_runs
    (id, kind, model, prompt_version, started_at, completed_at, status, metadata_json)
VALUES
    (1, 'fixture', 'deterministic-hand-authored', 'v1', '2026-09-16T00:00:00Z', '2026-09-16T00:00:00Z', 'completed', '{"purpose":"interaction-model fixture"}');

INSERT OR IGNORE INTO categories (id, slug, name) VALUES
    (1, 'state', 'state'),
    (2, 'mental-state', 'mental state'),
    (3, 'emotion', 'emotion'),
    (4, 'anger-family', 'anger family'),
    (10, 'entity', 'entity'),
    (11, 'physical-object', 'physical object'),
    (12, 'artifact', 'artifact'),
    (13, 'furniture', 'furniture'),
    (14, 'seating-furniture', 'seating furniture'),
    (20, 'organization', 'organization'),
    (21, 'financial-institution', 'financial institution'),
    (30, 'physical-feature', 'physical feature'),
    (31, 'landform', 'landform'),
    (32, 'river-edge', 'river edge'),
    (40, 'communication', 'communication'),
    (41, 'modality', 'modality'),
    (42, 'epistemic-modality', 'epistemic modality');

INSERT OR IGNORE INTO category_edges (parent_category_id, child_category_id) VALUES
    (1, 2), (2, 3), (3, 4),
    (10, 11), (11, 12), (12, 13), (13, 14),
    (10, 20), (20, 21),
    (10, 30), (30, 31), (31, 32),
    (40, 41), (41, 42);

INSERT OR IGNORE INTO words (id, lemma, normalized_lemma) VALUES
    (1, 'annoyance', 'annoyance'), (2, 'irritation', 'irritation'),
    (3, 'anger', 'anger'), (4, 'fury', 'fury'), (5, 'rage', 'rage'),
    (6, 'resentment', 'resentment'), (7, 'bitterness', 'bitterness'),
    (8, 'indignation', 'indignation'), (9, 'outrage', 'outrage'),
    (10, 'stool', 'stool'), (11, 'chair', 'chair'), (12, 'armchair', 'armchair'),
    (13, 'recliner', 'recliner'), (14, 'loveseat', 'loveseat'), (15, 'bench', 'bench'),
    (16, 'bank', 'bank'), (17, 'credit union', 'credit union'),
    (18, 'central bank', 'central bank'), (19, 'shore', 'shore'), (20, 'bluff', 'bluff'),
    (21, 'maybe', 'maybe'), (22, 'perhaps', 'perhaps'),
    (23, 'probably', 'probably'), (24, 'certainly', 'certainly');

INSERT OR IGNORE INTO senses
    (id, source, source_sense_id, word_id, part_of_speech, short_gloss, sort_order)
VALUES
    (101, 'fixture', 'fixture:annoyance:emotion', 1, 'noun', 'a mild feeling of irritation or displeasure', 0),
    (102, 'fixture', 'fixture:irritation:emotion', 2, 'noun', 'the state of feeling annoyed or impatient', 0),
    (103, 'fixture', 'fixture:anger:emotion', 3, 'noun', 'a strong feeling of displeasure or hostility', 0),
    (104, 'fixture', 'fixture:fury:emotion', 4, 'noun', 'wild or violent anger', 0),
    (105, 'fixture', 'fixture:rage:emotion', 5, 'noun', 'intense, uncontrolled anger', 0),
    (106, 'fixture', 'fixture:resentment:emotion', 6, 'noun', 'persistent bitterness at unfair treatment', 0),
    (107, 'fixture', 'fixture:bitterness:emotion', 7, 'noun', 'lasting anger and disappointment', 0),
    (108, 'fixture', 'fixture:indignation:emotion', 8, 'noun', 'anger provoked by perceived injustice', 0),
    (109, 'fixture', 'fixture:outrage:emotion', 9, 'noun', 'shock and anger at a serious wrong', 0),
    (110, 'fixture', 'fixture:stool:furniture', 10, 'noun', 'a simple seat without a back or arms', 0),
    (111, 'fixture', 'fixture:chair:furniture', 11, 'noun', 'a seat for one person, typically with a back', 0),
    (112, 'fixture', 'fixture:armchair:furniture', 12, 'noun', 'a comfortable chair with side supports for the arms', 0),
    (113, 'fixture', 'fixture:recliner:furniture', 13, 'noun', 'an upholstered chair whose back can be lowered', 0),
    (114, 'fixture', 'fixture:loveseat:furniture', 14, 'noun', 'a small sofa for two people', 0),
    (115, 'fixture', 'fixture:bench:furniture', 15, 'noun', 'a long seat for several people', 0),
    (116, 'fixture', 'fixture:bank:financial', 16, 'noun', 'an institution that holds and lends money', 0),
    (117, 'fixture', 'fixture:bank:river-edge', 16, 'noun', 'the land alongside or sloping down to a river', 1),
    (118, 'fixture', 'fixture:credit-union:financial', 17, 'noun', 'a member-owned financial cooperative', 0),
    (119, 'fixture', 'fixture:central-bank:financial', 18, 'noun', 'a national institution that manages currency and monetary policy', 0),
    (120, 'fixture', 'fixture:shore:landform', 19, 'noun', 'land along the edge of a body of water', 0),
    (121, 'fixture', 'fixture:bluff:landform', 20, 'noun', 'a steep cliff or bank', 0),
    (122, 'fixture', 'fixture:maybe:epistemic', 21, 'adverb', 'used to express uncertainty or possibility', 0),
    (123, 'fixture', 'fixture:perhaps:epistemic', 22, 'adverb', 'used to express uncertainty or possibility', 0),
    (124, 'fixture', 'fixture:probably:epistemic', 23, 'adverb', 'with a high degree of likelihood', 0),
    (125, 'fixture', 'fixture:certainly:epistemic', 24, 'adverb', 'with complete conviction or without doubt', 0);

INSERT OR IGNORE INTO sense_categories
    (sense_id, category_id, assignment_type, confidence, generation_run_id, is_primary)
VALUES
    (101, 4, 'manual', 1.0, 1, 1), (102, 4, 'manual', 1.0, 1, 1),
    (103, 4, 'manual', 1.0, 1, 1), (104, 4, 'manual', 1.0, 1, 1),
    (105, 4, 'manual', 1.0, 1, 1), (106, 4, 'manual', 1.0, 1, 1),
    (107, 4, 'manual', 1.0, 1, 1), (108, 4, 'manual', 1.0, 1, 1),
    (109, 4, 'manual', 1.0, 1, 1),
    (110, 14, 'manual', 1.0, 1, 1), (111, 14, 'manual', 1.0, 1, 1),
    (112, 14, 'manual', 1.0, 1, 1), (113, 14, 'manual', 1.0, 1, 1),
    (114, 14, 'manual', 1.0, 1, 1), (115, 14, 'manual', 1.0, 1, 1),
    (116, 21, 'manual', 1.0, 1, 1), (117, 32, 'manual', 1.0, 1, 1),
    (118, 21, 'manual', 1.0, 1, 1), (119, 21, 'manual', 1.0, 1, 1),
    (120, 32, 'manual', 1.0, 1, 1), (121, 32, 'manual', 1.0, 1, 1),
    (122, 42, 'manual', 1.0, 1, 1), (123, 42, 'manual', 1.0, 1, 1),
    (124, 42, 'manual', 1.0, 1, 1), (125, 42, 'manual', 1.0, 1, 1);

INSERT OR IGNORE INTO directions (id, slug, name, kind, low_label, high_label) VALUES
    (1, 'intensity', 'Intensity', 'ordered', 'weaker', 'stronger'),
    (2, 'persistence', 'Persistence', 'ordered', 'more transient', 'more persistent'),
    (3, 'injustice-orientation', 'Injustice orientation', 'ordered', 'less injustice-specific', 'more injustice-specific'),
    (4, 'comfort', 'Comfort', 'ordered', 'less comfortable', 'more comfortable'),
    (5, 'capacity', 'Capacity', 'ordered', 'fewer people', 'more people'),
    (6, 'portability', 'Portability', 'ordered', 'less portable', 'more portable'),
    (7, 'institutional-scope', 'Institutional scope', 'ordered', 'narrower scope', 'broader scope'),
    (8, 'terrain-steepness', 'Terrain steepness', 'ordered', 'gentler edge', 'steeper edge'),
    (9, 'certainty', 'Epistemic certainty', 'ordered', 'less certain', 'more certain');

INSERT OR IGNORE INTO category_directions
    (category_id, direction_id, inherit_to_children, priority, confidence, generation_run_id)
VALUES
    (4, 1, 1, 100, 1.0, 1), (4, 2, 1, 90, 1.0, 1), (4, 3, 1, 80, 1.0, 1),
    (14, 4, 1, 100, 1.0, 1), (14, 5, 1, 90, 1.0, 1),
    (11, 6, 1, 50, 1.0, 1),
    (21, 7, 1, 100, 1.0, 1), (32, 8, 1, 100, 1.0, 1),
    (42, 9, 1, 100, 1.0, 1);

INSERT OR IGNORE INTO direction_rankings (id, category_id, direction_id, generation_run_id) VALUES
    (1001, 4, 1, 1), (1002, 4, 2, 1), (1003, 4, 3, 1),
    (1004, 14, 4, 1), (1005, 14, 5, 1), (1006, 14, 6, 1),
    (1007, 21, 7, 1), (1008, 32, 8, 1), (1009, 42, 9, 1);

INSERT OR IGNORE INTO direction_ranking_members
    (ranking_id, sense_id, rank_group, position_hint, confidence)
VALUES
    (1001, 101, 10, 0.0, 1.0), (1001, 102, 20, 0.25, 1.0),
    (1001, 103, 30, 0.5, 1.0), (1001, 104, 40, 0.75, 1.0), (1001, 105, 50, 1.0, 1.0),
    (1002, 103, 10, 0.0, 1.0), (1002, 106, 20, 0.5, 1.0), (1002, 107, 30, 1.0, 1.0),
    (1003, 103, 10, 0.0, 1.0), (1003, 108, 20, 0.5, 1.0), (1003, 109, 30, 1.0, 1.0),
    (1004, 110, 10, 0.0, 1.0), (1004, 111, 20, 0.33, 1.0),
    (1004, 112, 30, 0.67, 1.0), (1004, 113, 40, 1.0, 1.0),
    (1005, 111, 10, 0.0, 1.0), (1005, 114, 20, 0.5, 1.0), (1005, 115, 30, 1.0, 1.0),
    (1006, 115, 10, 0.0, 1.0), (1006, 114, 20, 0.25, 1.0),
    (1006, 112, 30, 0.5, 1.0), (1006, 111, 40, 0.75, 1.0), (1006, 110, 50, 1.0, 1.0),
    (1007, 118, 10, 0.0, 1.0), (1007, 116, 20, 0.5, 1.0), (1007, 119, 30, 1.0, 1.0),
    (1008, 120, 10, 0.0, 1.0), (1008, 117, 20, 0.5, 1.0), (1008, 121, 30, 1.0, 1.0),
    (1009, 122, 10, 0.0, 1.0), (1009, 123, 20, 0.33, 1.0),
    (1009, 124, 30, 0.67, 1.0), (1009, 125, 40, 1.0, 1.0);
