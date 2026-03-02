use crate::{Card, CardStorage, CardTagFilter, CardWithTags, Tag, TagFilterMode, TagStatistics, TagStorage, TagType};
use common::Storage;

/// Comprehensive service for managing tags and card-tag associations
pub struct TagService {
    tag_storage: TagStorage,
    card_storage: CardStorage,
}

impl TagService {
    pub fn new(tag_storage: TagStorage, card_storage: CardStorage) -> Self {
        Self { tag_storage, card_storage }
    }

    // ========== Tag CRUD Operations ==========

    /// Create a new tag
    pub async fn create_tag(
        &self,
        name: String,
        tag_type: TagType,
        description: Option<String>,
    ) -> Result<Tag, String> {
        let tag = Tag::new(name, tag_type, description);
        self.tag_storage.save_one(tag).await
    }

    /// Update an existing tag
    pub async fn update_tag(&self, tag: Tag) -> Result<Tag, String> {
        self.tag_storage.update_tag(tag).await
    }

    /// Get a tag by ID
    pub async fn get_tag(&self, tag_id: u32) -> Result<Option<Tag>, String> {
        self.tag_storage.find_one(tag_id).await
    }

    /// Get all tags
    pub async fn get_all_tags(&self) -> Result<Vec<Tag>, String> {
        self.tag_storage.find_all_tags().await
    }

    /// Get tags by specific IDs
    pub async fn get_tags_by_ids(&self, tag_ids: Vec<u32>) -> Result<Vec<Tag>, String> {
        self.tag_storage.find_many(tag_ids).await
    }

    /// Delete a tag (will also remove all card associations due to CASCADE)
    pub async fn delete_tag(&self, tag_id: u32) -> Result<(), String> {
        self.tag_storage.delete(tag_id).await?;
        Ok(())
    }

    /// Batch delete multiple tags
    pub async fn delete_tags(&self, tag_ids: Vec<u32>) -> Result<(), String> {
        self.tag_storage.delete_many(tag_ids).await?;
        Ok(())
    }

    // ========== Tag Query Operations ==========

    /// Get all tags of a specific type
    pub async fn get_tags_by_type(&self, tag_type: TagType) -> Result<Vec<Tag>, String> {
        self.tag_storage.find_by_type(tag_type.as_str()).await
    }

    /// Get all series tags
    pub async fn get_all_series(&self) -> Result<Vec<Tag>, String> {
        self.get_tags_by_type(TagType::Series).await
    }

    /// Get all character tags
    pub async fn get_all_characters(&self) -> Result<Vec<Tag>, String> {
        self.get_tags_by_type(TagType::Character).await
    }

    /// Get all place tags
    pub async fn get_all_places(&self) -> Result<Vec<Tag>, String> {
        self.get_tags_by_type(TagType::Place).await
    }

    /// Search tags by name (partial, case-insensitive match)
    pub async fn search_tags(&self, search_term: &str) -> Result<Vec<Tag>, String> {
        self.tag_storage.search_tags(search_term).await
    }

    /// Find a tag by exact name and type
    pub async fn find_tag_by_name(
        &self,
        name: &str,
        tag_type: TagType,
    ) -> Result<Option<Tag>, String> {
        self.tag_storage
            .find_by_name_and_type(name, tag_type.as_str())
            .await
    }

    /// Find or create a tag by name and type
    pub async fn find_or_create_tag(
        &self,
        name: String,
        tag_type: TagType,
        description: Option<String>,
    ) -> Result<Tag, String> {
        // Try to find existing tag
        if let Some(existing) = self
            .tag_storage
            .find_by_name_and_type(&name, tag_type.as_str())
            .await?
        {
            return Ok(existing);
        }

        // Create new tag if not found
        self.create_tag(name, tag_type, description).await
    }

    // ========== Tag Statistics ==========

    /// Get usage count for a specific tag
    pub async fn get_tag_usage_count(&self, tag_id: i32) -> Result<i64, String> {
        self.tag_storage.get_tag_usage_count(tag_id).await
    }

    /// Get statistics for all tags (including usage counts)
    pub async fn get_all_tag_statistics(&self) -> Result<Vec<TagStatistics>, String> {
        self.tag_storage.get_all_tag_statistics().await
    }

    /// Get the most used tags (top N)
    pub async fn get_most_used_tags(&self, limit: usize) -> Result<Vec<TagStatistics>, String> {
        let mut stats = self.get_all_tag_statistics().await?;
        stats.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));
        stats.truncate(limit);
        Ok(stats)
    }

    /// Get unused tags (tags with no cards)
    pub async fn get_unused_tags(&self) -> Result<Vec<Tag>, String> {
        let stats = self.get_all_tag_statistics().await?;
        Ok(stats
            .into_iter()
            .filter(|s| s.usage_count == 0)
            .map(|s| s.tag)
            .collect())
    }

    // ========== Card Tagging Operations ==========

    /// Tag a card with a tag (by tag name and type, creates tag if needed)
    pub async fn tag_card(
        &self,
        card_id: i32,
        tag_name: String,
        tag_type: TagType,
        tag_description: Option<String>,
    ) -> Result<Tag, String> {
        // Find or create the tag
        let tag = self
            .find_or_create_tag(tag_name, tag_type, tag_description)
            .await?;

        // Associate tag with card
        self.tag_storage.add_tag_to_card(card_id, tag.tag_id()).await?;

        Ok(tag)
    }

    /// Tag a card with an existing tag ID
    pub async fn tag_card_by_id(&self, card_id: i32, tag_id: i32) -> Result<(), String> {
        self.tag_storage.add_tag_to_card(card_id, tag_id).await?;
        Ok(())
    }

    /// Remove a specific tag from a card
    pub async fn untag_card(&self, card_id: i32, tag_id: i32) -> Result<(), String> {
        self.tag_storage.remove_tag_from_card(card_id, tag_id).await
    }

    /// Remove all tags from a card
    pub async fn remove_all_tags(&self, card_id: i32) -> Result<(), String> {
        self.tag_storage.remove_all_tags_from_card(card_id).await
    }

    /// Bulk tag a card with multiple tags (by names and types)
    pub async fn bulk_tag_card(
        &self,
        card_id: i32,
        tags: Vec<(String, TagType, Option<String>)>,
    ) -> Result<Vec<Tag>, String> {
        let mut created_tags = Vec::new();
        for (name, tag_type, description) in tags {
            let tag = self.tag_card(card_id, name, tag_type, description).await?;
            created_tags.push(tag);
        }
        Ok(created_tags)
    }

    /// Bulk tag a card with multiple existing tag IDs
    pub async fn bulk_tag_card_by_ids(
        &self,
        card_id: i32,
        tag_ids: Vec<i32>,
    ) -> Result<(), String> {
        for tag_id in tag_ids {
            self.tag_card_by_id(card_id, tag_id).await?;
        }
        Ok(())
    }

    /// Replace all tags on a card with a new set of tags
    pub async fn replace_card_tags(
        &self,
        card_id: i32,
        tag_ids: Vec<i32>,
    ) -> Result<(), String> {
        // Remove all existing tags
        self.remove_all_tags(card_id).await?;
        
        // Add new tags
        self.bulk_tag_card_by_ids(card_id, tag_ids).await
    }

    // ========== Card-Tag Query Operations ==========

    /// Get all tags for a card
    pub async fn get_card_tags(&self, card_id: i32) -> Result<Vec<Tag>, String> {
        self.tag_storage.find_tags_for_card(card_id).await
    }

    /// Get a card with all its tags
    pub async fn get_card_with_tags(&self, card_id: i32) -> Result<Option<CardWithTags>, String> {
        self.tag_storage.find_card_with_tags(card_id).await
    }

    /// Get tags grouped by type for a card
    pub async fn get_card_tags_grouped(&self, card_id: i32) -> Result<TagsGrouped, String> {
        let tags = self.get_card_tags(card_id).await?;
        
        let mut series = Vec::new();
        let mut characters = Vec::new();
        let mut places = Vec::new();

        for tag in tags {
            match tag.tag_type() {
                Ok(TagType::Series) => series.push(tag),
                Ok(TagType::Character) => characters.push(tag),
                Ok(TagType::Place) => places.push(tag),
                Err(_) => continue,
            }
        }

        Ok(TagsGrouped {
            series,
            characters,
            places,
        })
    }

    /// Get all card IDs that have a specific tag
    pub async fn get_cards_with_tag(&self, tag_id: i32) -> Result<Vec<i32>, String> {
        self.tag_storage.find_cards_with_tag(tag_id).await
    }

    // ========== Card Filtering Operations ==========

    /// Filter cards by tags (with AND/OR logic)
    pub async fn filter_cards_by_tags(
        &self,
        filter: CardTagFilter,
    ) -> Result<Vec<i32>, String> {
        match filter.mode {
            TagFilterMode::All => {
                self.tag_storage.find_cards_with_all_tags(filter.tag_ids).await
            }
            TagFilterMode::Any => {
                self.tag_storage.find_cards_with_any_tags(filter.tag_ids).await
            }
        }
    }

    /// Filter and retrieve full card objects by tags
    pub async fn get_cards_by_tags(
        &self,
        filter: CardTagFilter,
    ) -> Result<Vec<Card>, String> {
        let card_ids = self.filter_cards_by_tags(filter).await?;
        if card_ids.is_empty() {
            return Ok(Vec::new());
        }
        
        let card_ids_u32: Vec<u32> = card_ids
            .into_iter()
            .map(|id| id as u32)
            .collect();
        
        self.card_storage.find_many(card_ids_u32).await
    }

    /// Filter and retrieve cards with tags by tag filter
    pub async fn get_cards_with_tags_by_filter(
        &self,
        filter: CardTagFilter,
    ) -> Result<Vec<CardWithTags>, String> {
        let card_ids = self.filter_cards_by_tags(filter).await?;
        
        let mut results = Vec::new();
        for card_id in card_ids {
            if let Some(card_with_tags) = self.get_card_with_tags(card_id).await? {
                results.push(card_with_tags);
            }
        }
        
        Ok(results)
    }

    /// Get all cards that belong to a specific series
    pub async fn get_cards_by_series(&self, series_name: &str) -> Result<Vec<Card>, String> {
        if let Some(tag) = self.find_tag_by_name(series_name, TagType::Series).await? {
            let card_ids = self.get_cards_with_tag(tag.tag_id()).await?;
            let card_ids_u32: Vec<u32> = card_ids.into_iter().map(|id| id as u32).collect();
            self.card_storage.find_many(card_ids_u32).await
        } else {
            Ok(Vec::new())
        }
    }

    /// Get all cards that feature a specific character
    pub async fn get_cards_by_character(&self, character_name: &str) -> Result<Vec<Card>, String> {
        if let Some(tag) = self.find_tag_by_name(character_name, TagType::Character).await? {
            let card_ids = self.get_cards_with_tag(tag.tag_id()).await?;
            let card_ids_u32: Vec<u32> = card_ids.into_iter().map(|id| id as u32).collect();
            self.card_storage.find_many(card_ids_u32).await
        } else {
            Ok(Vec::new())
        }
    }

    /// Get all cards associated with a specific place
    pub async fn get_cards_by_place(&self, place_name: &str) -> Result<Vec<Card>, String> {
        if let Some(tag) = self.find_tag_by_name(place_name, TagType::Place).await? {
            let card_ids = self.get_cards_with_tag(tag.tag_id()).await?;
            let card_ids_u32: Vec<u32> = card_ids.into_iter().map(|id| id as u32).collect();
            self.card_storage.find_many(card_ids_u32).await
        } else {
            Ok(Vec::new())
        }
    }

    // ========== Batch Operations ==========

    /// Tag multiple cards with the same tag
    pub async fn tag_multiple_cards(
        &self,
        card_ids: Vec<i32>,
        tag_id: i32,
    ) -> Result<(), String> {
        for card_id in card_ids {
            self.tag_card_by_id(card_id, tag_id).await?;
        }
        Ok(())
    }

    /// Copy all tags from one card to another
    pub async fn copy_tags(&self, from_card_id: i32, to_card_id: i32) -> Result<(), String> {
        let tags = self.get_card_tags(from_card_id).await?;
        for tag in tags {
            self.tag_card_by_id(to_card_id, tag.tag_id()).await?;
        }
        Ok(())
    }
}

/// Tags grouped by type for easier consumption
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TagsGrouped {
    pub series: Vec<Tag>,
    pub characters: Vec<Tag>,
    pub places: Vec<Tag>,
}
