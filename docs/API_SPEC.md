# HTTP API

All API responses are JSON.

Prefix endpoints with `/api`.

Word, sense, and category endpoints accept an optional `?run=<semantic-mapping-run-id>`
to preview stored generated data from that run. Without `run`, they read the active
generated run. Manual and source lexical data remain available in either view.
An unknown or non-semantic run ID returns a structured bad request. Previewing
does not validate, activate, or modify the selected run.

## `GET /api/health`

Response:

```json
{"status":"ok"}
```

## `GET /api/search?q=<prefix>`

Purpose: search lemmas for the home and top search boxes.

Requirements:

- case-insensitive normalized prefix matching first
- optionally add substring/fuzzy behavior later
- return distinct display lemmas
- limit results

Example:

```json
{
  "query": "ang",
  "results": [
    {"word":"anger"},
    {"word":"angry"},
    {"word":"anguish"}
  ]
}
```

## `GET /api/word/:word`

Returns senses for a searched word plus enough summary data to render the word page.

Example:

```json
{
  "word": "bank",
  "senses": [
    {
      "id": "...",
      "partOfSpeech": "noun",
      "gloss": "a financial institution...",
      "categoryPath": ["entity", "organization", "financial institution"]
    },
    {
      "id": "...",
      "partOfSpeech": "noun",
      "gloss": "sloping land beside a body of water...",
      "categoryPath": ["entity", "physical feature", "landform"]
    }
  ],
  "defaultSenseId": "..."
}
```

This endpoint may include full navigation for the default sense, or the frontend may call a second endpoint.

## `GET /api/sense/:sense_id`

Returns complete word-page navigation data for one sense.

Suggested shape:

```json
{
  "sense": {
    "id": "...",
    "word": "anger",
    "partOfSpeech": "noun",
    "gloss": "..."
  },
  "categoryPath": [
    {"id":"...", "name":"state"},
    {"id":"...", "name":"mental state"},
    {"id":"...", "name":"emotion"}
  ],
  "directions": [
    {
      "id":"intensity",
      "name":"Intensity",
      "lowLabel":"weaker",
      "highLabel":"stronger",
      "lower": [
        {"senseId":"...", "word":"irritation", "gloss":"the state of feeling annoyed or impatient"},
        {"senseId":"...", "word":"annoyance", "gloss":"a mild feeling of irritation or displeasure"}
      ],
      "focus": {"senseId":"...", "word":"anger", "gloss":"a strong feeling of displeasure or hostility"},
      "higher": [
        {"senseId":"...", "word":"fury", "gloss":"wild or violent anger"},
        {"senseId":"...", "word":"rage", "gloss":"intense, uncontrolled anger"}
      ]
    }
  ],
  "relations": []
}
```

Ordering in `lower` and `higher` must be documented: nearest-first is recommended for UI rendering. Every neighbor includes the complete available sense gloss so hover/focus UI can explain the exact meaning without another request.

## `GET /api/category/:category_id?page=N`

Required for clickable breadcrumb navigation and the category map described in `UI_SPEC.md` section 8.

The public `category_id` is the stable category slug supplied by breadcrumb items, such as `emotion` or `seating-furniture`, rather than the internal SQLite integer ID. For example: `/api/category/emotion`.

Return:

- `category`: the selected category's stable ID and name.
- `categoryPath`: its primary breadcrumb path, with stable IDs and names.
- `words`: up to **100** category-matching sense cards on the requested page, each containing `word`, `senseId`, `partOfSpeech`, and the complete available `gloss`.
- `total`: the count of matching distinct sense nodes across all pages.
- `limit`: `100`.
- `page`: the current one-based page (defaults to `1`).
- `truncated`: whether another page follows this one.

Membership includes senses assigned directly to the category and to any descendant category. Traverse the hierarchy safely and deduplicate by sense ID across multiple paths/assignments. Order broad/direct category members before increasingly deep descendants, then by normalized lemma and stable sense ID within each depth before applying the 100-card page window. Exclude senses that do not belong to this category subtree, even if they share a spelling with a matching sense.

Return an existing empty category successfully on page 1 with `words: []`, `total: 0`, and `truncated: false`. Return a structured 404 with code `category_not_found` for an unknown category ID. Invalid, zero or out-of-range page numbers return structured 400 errors.

The endpoint must work for categorized senses without generated directional enrichment. The frontend must not fetch the entire category and paginate only in the browser.

## Errors

Use structured errors:

```json
{
  "error": {
    "code": "word_not_found",
    "message": "No matching word was found."
  }
}
```

Reasonable status codes:

- 400 malformed request
- 404 unknown word/sense
- 500 internal failure

## API invariants

The frontend should not need to understand WordNet internals.

Expose stable application-level IDs and semantic objects.
