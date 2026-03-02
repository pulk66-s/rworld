# Card Tag Management System - Quick Reference

A comprehensive tagging system for categorizing cards by series, characters, and places.

## Quick Start

```rust
use card::*;
use common::{NamedEntity, SQLConnector, Storage};

// Initialize
let db = SQLConnector::connect(&database_url).await?;
let tag_storage = TagStorage::new(db.clone());
let card_storage = CardStorage::new(db.clone());
let tag_service = TagService::new(tag_storage, card_storage);

// Ensure schema
tag_storage.ensure_schema().await?;
```

## Core Features

### 1. Create & Manage Tags

```rust
// Create tag
let tag = tag_service.create_tag(
    "Dragon Ball".to_string(),
    TagType::Series,
    Some("Description".to_string())
).await?;

// Search tags
let results = tag_service.search_tags("gok").await?;

// Get by type
let all_series = tag_service.get_all_series().await?;
let all_characters = tag_service.get_all_characters().await?;
let all_places = tag_service.get_all_places().await?;
```

### 2. Tag Cards

```rust
// Single tag
tag_service.tag_card(
    card_id,
    "Goku".to_string(),
    TagType::Character,
    None
).await?;

// Bulk tag
tag_service.bulk_tag_card(
    card_id,
    vec![
        ("Dragon Ball".to_string(), TagType::Series, None),
        ("Goku".to_string(), TagType::Character, None),
    ]
).await?;
```

### 3. Filter Cards by Tags

```rust
use card::{CardTagFilter, TagFilterMode};

// Cards with ALL tags (AND)
let filter = CardTagFilter {
    tag_ids: vec![series_id, character_id],
    mode: TagFilterMode::All,
};
let cards = tag_service.get_cards_by_tags(filter).await?;

// Cards with ANY tag (OR)
let filter = CardTagFilter {
    tag_ids: vec![goku_id, vegeta_id],
    mode: TagFilterMode::Any,
};
let cards = tag_service.get_cards_by_tags(filter).await?;

// By specific type
let db_cards = tag_service.get_cards_by_series("Dragon Ball").await?;
let goku_cards = tag_service.get_cards_by_character("Goku").await?;
```

### 4. Query Card Tags

```rust
// Get tags for a card
let tags = tag_service.get_card_tags(card_id).await?;

// Get card with all tags
let card_with_tags = tag_service.get_card_with_tags(card_id).await?;

// Get tags grouped by type
let grouped = tag_service.get_card_tags_grouped(card_id).await?;
println!("Series: {:?}", grouped.series);
println!("Characters: {:?}", grouped.characters);
println!("Places: {:?}", grouped.places);
```

### 5. Tag Statistics

```rust
// Usage count
let count = tag_service.get_tag_usage_count(tag_id).await?;

// All tag stats
let stats = tag_service.get_all_tag_statistics().await?;

// Top N tags
let top_10 = tag_service.get_most_used_tags(10).await?;

// Unused tags
let unused = tag_service.get_unused_tags().await?;
```

### 6. Batch Operations

```rust
// Tag multiple cards
tag_service.tag_multiple_cards(
    vec![card1, card2, card3],
    dragon_ball_tag_id
).await?;

// Copy tags
tag_service.copy_tags(from_card_id, to_card_id).await?;

// Replace all tags
tag_service.replace_card_tags(card_id, vec![tag1, tag2]).await?;
```

## Tag Types

- **Series** (`TagType::Series`): Franchise/series (e.g., "Dragon Ball", "One Piece")
- **Character** (`TagType::Character`): Characters (e.g., "Goku", "Luffy")
- **Place** (`TagType::Place`): Locations (e.g., "Namek", "Grand Line")

## API Response Types

### Tag
```json
{
  "id": 1,
  "name": "Dragon Ball",
  "tag_type": "series",
  "description": "Description text"
}
```

### CardWithTags
```json
{
  "card_id": 1,
  "name": "Super Saiyan Goku",
  "description": "Card description",
  "rarity": "legendary",
  "condition": "mint",
  "image_url": "https://...",
  "tags": [...]
}
```

### TagStatistics
```json
{
  "tag": {...},
  "usage_count": 42
}
```

## Database Schema

```sql
-- Tags table
CREATE TABLE tags (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    tag_type TEXT NOT NULL,
    description TEXT,
    UNIQUE(name, tag_type)
);

-- Card-tag associations
CREATE TABLE card_tags (
    card_id BIGINT NOT NULL,
    tag_id BIGINT NOT NULL,
    PRIMARY KEY (card_id, tag_id),
    FOREIGN KEY (card_id) REFERENCES cards(id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);
```

## Example

See `examples/tag_management_example.rs` for a complete working example:

```bash
DATABASE_URL=postgresql://localhost/helio cargo run --example tag_management_example
```

## Documentation

For detailed documentation, see [TAG_SYSTEM_GUIDE.md](TAG_SYSTEM_GUIDE.md)
