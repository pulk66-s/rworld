# Complete Tag Management System

The card service now features a comprehensive tag management system that allows you to categorize cards with series, characters, and places. The system includes advanced filtering, statistics, search capabilities, and batch operations.

## Tag Types

There are three types of tags available:

- **Series**: The series or franchise a card belongs to (e.g., "Dragon Ball", "One Piece", "Naruto")
- **Character**: Characters featured in the card (e.g., "Goku", "Luffy", "Naruto")
- **Place**: Locations or places associated with the card (e.g., "Namek", "Konoha", "Grand Line")

## Database Setup

Run the migration to add the tags tables:

```bash
psql -d your_database -f migrations/add_tags.sql
```

This creates:
- `tags` table: Stores all available tags with unique constraint on (name, type)
- `card_tags` table: Many-to-many relationship between cards and tags with CASCADE delete

## Service Initialization

```rust
use card_svc::{TagService, TagStorage, CardStorage};

// Initialize storages
let tag_storage = TagStorage::new(db_connector.clone());
let card_storage = CardStorage::new(db_connector.clone());

// Initialize the comprehensive tag service
let tag_service = TagService::new(tag_storage, card_storage);

// Ensure schema exists
tag_storage.ensure_schema().await?;
```

## Feature Overview

### 1. Tag CRUD Operations

#### Create Tags

### 1. Tag CRUD Operations

#### Create Tags

```rust
use card_svc::{TagType};

// Create a series tag
let dragon_ball = tag_service.create_tag(
    "Dragon Ball".to_string(),
    TagType::Series,
    Some("The legendary Dragon Ball series".to_string()),
).await?;

// Create a character tag
let goku = tag_service.create_tag(
    "Goku".to_string(),
    TagType::Character,
    Some("The main protagonist of Dragon Ball".to_string()),
).await?;

// Create a place tag
let namek = tag_service.create_tag(
    "Namek".to_string(),
    TagType::Place,
    None,
).await?;
```

#### Update, Read, and Delete Tags

```rust
// Get a tag by ID
let tag = tag_service.get_tag(tag_id).await?;

// Update a tag
if let Some(mut tag) = tag {
    tag.set_description(Some("Updated description".to_string()));
    let updated = tag_service.update_tag(tag).await?;
}

// Delete a single tag
tag_service.delete_tag(tag_id).await?;

// Batch delete multiple tags
tag_service.delete_tags(vec![tag_id_1, tag_id_2, tag_id_3]).await?;
```

### 2. Tag Query & Search

#### Get All Tags

```rust
// Get all tags
let all_tags = tag_service.get_all_tags().await?;

// Get tags by type
let series = tag_service.get_all_series().await?;
let characters = tag_service.get_all_characters().await?;
let places = tag_service.get_all_places().await?;

// Get specific tags by IDs
let tags = tag_service.get_tags_by_ids(vec![1, 2, 3]).await?;
```

#### Search Tags

```rust
// Search tags by name (partial, case-insensitive)
let results = tag_service.search_tags("gok").await?;  // Finds "Goku"

// Find exact tag by name and type
let tag = tag_service.find_tag_by_name("Goku", TagType::Character).await?;

// Find or create tag (creates if doesn't exist)
let tag = tag_service.find_or_create_tag(
    "Vegeta".to_string(),
    TagType::Character,
    Some("Prince of Saiyans".to_string()),
).await?;
```

### 3. Tag Statistics

```rust
// Get usage count for a specific tag
let count = tag_service.get_tag_usage_count(goku_tag_id).await?;
println!("Goku appears on {} cards", count);

// Get statistics for all tags
let all_stats = tag_service.get_all_tag_statistics().await?;
for stat in all_stats {
    println!("{}: {} cards", stat.tag.name(), stat.usage_count);
}

// Get the most used tags (top 10)
let top_tags = tag_service.get_most_used_tags(10).await?;

// Get unused tags
let unused = tag_service.get_unused_tags().await?;
println!("Found {} unused tags", unused.len());
```

### 4. Card Tagging Operations

#### Tag Individual Cards

```rust
// Tag a card (creates tag if it doesn't exist)
let tag = tag_service.tag_card(
    card_id,
    "Dragon Ball".to_string(),
    TagType::Series,
    None,
).await?;

// Tag using an existing tag ID
tag_service.tag_card_by_id(card_id, goku_tag_id).await?;

// Remove a specific tag from a card
tag_service.untag_card(card_id, tag_id).await?;

// Remove ALL tags from a card
tag_service.remove_all_tags(card_id).await?;
```

#### Bulk Tag Operations

```rust
// Bulk tag a card with multiple tags (creates tags if needed)
let tags = tag_service.bulk_tag_card(
    card_id,
    vec![
        ("Dragon Ball".to_string(), TagType::Series, None),
        ("Goku".to_string(), TagType::Character, None),
        ("Vegeta".to_string(), TagType::Character, None),
        ("Namek".to_string(), TagType::Place, None),
    ],
).await?;

// Bulk tag using existing tag IDs
tag_service.bulk_tag_card_by_ids(
    card_id,
    vec![series_id, character_id, place_id],
).await?;

// Replace all tags on a card
tag_service.replace_card_tags(card_id, vec![new_tag_id_1, new_tag_id_2]).await?;

// Tag multiple cards with the same tag
tag_service.tag_multiple_cards(
    vec![card_id_1, card_id_2, card_id_3],
    dragon_ball_tag_id,
).await?;

// Copy all tags from one card to another
tag_service.copy_tags(source_card_id, target_card_id).await?;
```

### 5. Card-Tag Queries

```rust
// Get all tags for a card
let tags = tag_service.get_card_tags(card_id).await?;

// Get a card with all its tags in one query
let card_with_tags = tag_service.get_card_with_tags(card_id).await?;
if let Some(card) = card_with_tags {
    println!("Card: {}", card.name);
    println!("Tags: {:?}", card.tags);
}

// Get tags grouped by type
let grouped = tag_service.get_card_tags_grouped(card_id).await?;
println!("Series: {:?}", grouped.series);
println!("Characters: {:?}", grouped.characters);
println!("Places: {:?}", grouped.places);

// Get all card IDs with a specific tag
let card_ids = tag_service.get_cards_with_tag(dragon_ball_tag_id).await?;
```

### 6. Advanced Card Filtering

#### Filter by Tags with AND/OR Logic

```rust
use card_svc::{CardTagFilter, TagFilterMode};

// Find cards that have ALL specified tags (AND logic)
let filter = CardTagFilter {
    tag_ids: vec![dragon_ball_id, goku_id, namek_id],
    mode: TagFilterMode::All,
};
let card_ids = tag_service.filter_cards_by_tags(filter).await?;
// Returns cards tagged with Dragon Ball AND Goku AND Namek

// Find cards that have ANY of the specified tags (OR logic)
let filter = CardTagFilter {
    tag_ids: vec![goku_id, vegeta_id, gohan_id],
    mode: TagFilterMode::Any,
};
let card_ids = tag_service.filter_cards_by_tags(filter).await?;
// Returns cards tagged with Goku OR Vegeta OR Gohan
```

#### Get Full Card Objects by Filter

```rust
// Get full card objects matching filter
let cards = tag_service.get_cards_by_tags(CardTagFilter {
    tag_ids: vec![dragon_ball_id, goku_id],
    mode: TagFilterMode::All,
}).await?;

// Get cards with all their tags by filter
let cards_with_tags = tag_service.get_cards_with_tags_by_filter(CardTagFilter {
    tag_ids: vec![legendary_id],
    mode: TagFilterMode::Any,
}).await?;
```

#### Convenient Type-Specific Filters

```rust
// Get all cards from a specific series
let db_cards = tag_service.get_cards_by_series("Dragon Ball").await?;

// Get all cards featuring a specific character
let goku_cards = tag_service.get_cards_by_character("Goku").await?;

// Get all cards associated with a specific place
let namek_cards = tag_service.get_cards_by_place("Namek").await?;
```

## API Response Examples

### Tag

```json
{
  "id": 1,
  "name": "Dragon Ball",
  "tag_type": "series",
  "description": "The legendary Dragon Ball series"
}
```

### TagStatistics

```json
{
  "tag": {
    "id": 1,
    "name": "Dragon Ball",
    "tag_type": "series",
    "description": "The legendary Dragon Ball series"
  },
  "usage_count": 42
}
```

### CardWithTags

```json
{
  "card_id": 1,
  "name": "Super Saiyan Goku",
  "description": "Goku in his Super Saiyan form",
  "rarity": "legendary",
  "condition": "mint",
  "image_url": "https://example.com/goku.png",
  "tags": [
    {
      "id": 1,
      "name": "Dragon Ball",
      "tag_type": "series",
      "description": "The legendary Dragon Ball series"
    },
    {
      "id": 2,
      "name": "Goku",
      "tag_type": "character",
      "description": "The main protagonist of Dragon Ball"
    },
    {
      "id": 3,
      "name": "Planet Namek",
      "tag_type": "place",
      "description": "Where Goku first transformed"
    }
  ]
}
```

### TagsGrouped

```json
{
  "series": [
    {
      "id": 1,
      "name": "Dragon Ball",
      "tag_type": "series",
      "description": "The legendary Dragon Ball series"
    }
  ],
  "characters": [
    {
      "id": 2,
      "name": "Goku",
      "tag_type": "character",
      "description": "The main protagonist"
    },
    {
      "id": 5,
      "name": "Vegeta",
      "tag_type": "character",
      "description": "The Prince of Saiyans"
    }
  ],
  "places": [
    {
      "id": 3,
      "name": "Planet Namek",
      "tag_type": "place",
      "description": "A peaceful planet"
    }
  ]
}
```

### CardTagFilter

```json
{
  "tag_ids": [1, 2, 3],
  "mode": "all"
}
```

## Common Use Cases

### Building a Card Browser with Filters

```rust
// Get all available filters
let all_series = tag_service.get_all_series().await?;
let all_characters = tag_service.get_all_characters().await?;
let all_places = tag_service.get_all_places().await?;

// User selects: Dragon Ball series + Goku character
let selected_tags = vec![dragon_ball_id, goku_id];

// Find matching cards (must have both)
let matching_cards = tag_service.get_cards_by_tags(CardTagFilter {
    tag_ids: selected_tags,
    mode: TagFilterMode::All,
}).await?;
```

### Autocomplete Tag Search

```rust
// User types "dra" in search box
let suggestions = tag_service.search_tags("dra").await?;
// Returns tags like "Dragon Ball", "Dragon", "Draconic Plains", etc.
```

### Tag Management Dashboard

```rust
// Show most popular tags
let top_10 = tag_service.get_most_used_tags(10).await?;

// Find tags that need cleanup
let unused = tag_service.get_unused_tags().await?;

// Get comprehensive statistics
let all_stats = tag_service.get_all_tag_statistics().await?;
```

### Batch Import Cards with Tags

```rust
// Import multiple cards at once
for card_data in import_batch {
    let card = card_storage.save_one(card_data.card).await?;
    
    // Tag with series, characters, and places
    tag_service.bulk_tag_card(
        card.card_id(),
        card_data.tags,
    ).await?;
}
```

## Integration with Existing Services

The tagging system is fully integrated with the card service and works alongside:

- Card storage (`CardStorage`)
- Burning service (`BurningService`)
- Upgrade service (`UpgradeService`)
- Dust storage (`DustStorage`)

All tag operations are database-backed with:
- Transaction support
- Foreign key constraints
- Cascading deletes (when a card or tag is deleted)
- Unique constraints (no duplicate tag names within same type)
- Optimized indexes for fast queries

## Performance Considerations

- Use `get_cards_with_tags_by_filter` sparingly for large result sets
- For displaying card lists, filter first, then fetch tags on-demand
- Tag searches use LIKE with indexes; keep search terms specific
- Bulk operations are more efficient than individual calls
- Consider caching frequently accessed tags (series list, character list)
