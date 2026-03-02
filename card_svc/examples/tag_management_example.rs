/// Example demonstrating the comprehensive Tag Management System
/// 
/// This example shows how to:
/// - Create and manage tags
/// - Tag cards with series, characters, and places
/// - Filter cards by tags
/// - Get tag statistics
/// - Search for tags
/// - Perform batch operations
///
/// Run with: cargo run --example tag_management_example

use card::*;
use common::{NamedEntity, SQLConnector, Storage};

#[tokio::main]
async fn main() -> Result<(), String> {
    println!("=== Tag Management System Example ===\n");

    // Initialize database connection
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://localhost/helio".to_string());
    let db = SQLConnector::connect(&db_url).await
        .map_err(|e| e.to_string())?;

    // Initialize storages and service
    let card_storage = CardStorage::new(db.clone());
    let tag_storage = TagStorage::new(db.clone());
    let tag_service = TagService::new(tag_storage.clone(), card_storage.clone());

    // Ensure schemas exist
    card_storage.ensure_schema().await?;
    tag_storage.ensure_schema().await?;

    println!("✓ Database initialized\n");

    // ========== 1. Create Tags ==========
    println!("--- Creating Tags ---");

    let dragon_ball = tag_service.create_tag(
        "Dragon Ball".to_string(),
        TagType::Series,
        Some("The legendary Dragon Ball anime series".to_string()),
    ).await?;
    println!("Created series tag: {:?}", dragon_ball.name());

    let one_piece = tag_service.create_tag(
        "One Piece".to_string(),
        TagType::Series,
        Some("The epic pirate adventure series".to_string()),
    ).await?;
    println!("Created series tag: {:?}", one_piece.name());

    let goku = tag_service.find_or_create_tag(
        "Goku".to_string(),
        TagType::Character,
        Some("Main protagonist of Dragon Ball".to_string()),
    ).await?;
    println!("Created character tag: {:?}", goku.name());

    let luffy = tag_service.find_or_create_tag(
        "Luffy".to_string(),
        TagType::Character,
        Some("Captain of the Straw Hat Pirates".to_string()),
    ).await?;
    println!("Created character tag: {:?}", luffy.name());

    let namek = tag_service.create_tag(
        "Namek".to_string(),
        TagType::Place,
        Some("Planet where Goku fought Frieza".to_string()),
    ).await?;
    println!("Created place tag: {:?}\n", namek.name());

    // ========== 2. Create Sample Cards ==========
    println!("--- Creating Sample Cards ---");

    let card1 = card_storage.save_one(Card::new(
        "Super Saiyan Goku".to_string(),
        "Goku in his legendary Super Saiyan form".to_string(),
        CardRarity::Legendary,
        Some("https://example.com/goku_ssj.png".to_string()),
    )).await?;
    println!("Created card: {}", card1.name());

    let card2 = card_storage.save_one(Card::new(
        "Monkey D. Luffy".to_string(),
        "The future Pirate King".to_string(),
        CardRarity::Epic,
        Some("https://example.com/luffy.png".to_string()),
    )).await?;
    println!("Created card: {}\n", card2.name());

    // ========== 3. Tag Cards ==========
    println!("--- Tagging Cards ---");

    // Bulk tag first card
    tag_service.bulk_tag_card(
        card1.card_id(),
        vec![
            ("Dragon Ball".to_string(), TagType::Series, None),
            ("Goku".to_string(), TagType::Character, None),
            ("Namek".to_string(), TagType::Place, None),
        ],
    ).await?;
    println!("Tagged '{}' with Dragon Ball, Goku, and Namek", card1.name());

    // Tag second card
    tag_service.bulk_tag_card_by_ids(
        card2.card_id(),
        vec![one_piece.tag_id(), luffy.tag_id()],
    ).await?;
    println!("Tagged '{}' with One Piece and Luffy\n", card2.name());

    // ========== 4. Query Tagged Information ==========
    println!("--- Querying Card Tags ---");

    let card1_tags = tag_service.get_card_tags(card1.card_id()).await?;
    println!("{} has {} tags:", card1.name(), card1_tags.len());
    for tag in &card1_tags {
        println!("  - {} ({})", tag.name(), tag.tag_type_str());
    }

    let grouped = tag_service.get_card_tags_grouped(card1.card_id()).await?;
    println!("\nGrouped tags for {}:", card1.name());
    println!("  Series: {:?}", grouped.series.iter().map(|t| t.name()).collect::<Vec<_>>());
    println!("  Characters: {:?}", grouped.characters.iter().map(|t| t.name()).collect::<Vec<_>>());
    println!("  Places: {:?}\n", grouped.places.iter().map(|t| t.name()).collect::<Vec<_>>());

    // ========== 5. Search Tags ==========
    println!("--- Searching Tags ---");

    let search_results = tag_service.search_tags("gok").await?;
    println!("Search for 'gok' found {} tags:", search_results.len());
    for tag in &search_results {
        println!("  - {}", tag.name());
    }
    println!();

    // ========== 6. Filter Cards by Tags ==========
    println!("--- Filtering Cards ---");

    // Find all Dragon Ball cards
    let db_cards = tag_service.get_cards_by_series("Dragon Ball").await?;
    println!("Dragon Ball series has {} cards:", db_cards.len());
    for card in &db_cards {
        println!("  - {}", card.name());
    }

    // Find cards with Goku character
    let goku_cards = tag_service.get_cards_by_character("Goku").await?;
    println!("\nGoku appears in {} cards:", goku_cards.len());
    for card in &goku_cards {
        println!("  - {}", card.name());
    }

    // Advanced filtering with AND logic
    let filter = CardTagFilter {
        tag_ids: vec![dragon_ball.tag_id(), goku.tag_id()],
        mode: TagFilterMode::All,
    };
    let filtered_cards = tag_service.get_cards_by_tags(filter).await?;
    println!("\nCards with BOTH Dragon Ball AND Goku: {}", filtered_cards.len());
    for card in &filtered_cards {
        println!("  - {}", card.name());
    }

    // OR logic example
    let filter_or = CardTagFilter {
        tag_ids: vec![goku.tag_id(), luffy.tag_id()],
        mode: TagFilterMode::Any,
    };
    let or_cards = tag_service.get_cards_by_tags(filter_or).await?;
    println!("\nCards with Goku OR Luffy: {}", or_cards.len());
    for card in &or_cards {
        println!("  - {}", card.name());
    }
    println!();

    // ========== 7. Tag Statistics ==========
    println!("--- Tag Statistics ---");

    let all_stats = tag_service.get_all_tag_statistics().await?;
    println!("All tag statistics:");
    for stat in &all_stats {
        println!("  {} ({}): {} cards", 
            stat.tag.name(), 
            stat.tag.tag_type_str(), 
            stat.usage_count
        );
    }

    let top_tags = tag_service.get_most_used_tags(3).await?;
    println!("\nTop 3 most used tags:");
    for (i, stat) in top_tags.iter().enumerate() {
        println!("  {}. {} - {} cards", i + 1, stat.tag.name(), stat.usage_count);
    }

    let unused = tag_service.get_unused_tags().await?;
    println!("\nUnused tags: {}", unused.len());
    for tag in &unused {
        println!("  - {}", tag.name());
    }
    println!();

    // ========== 8. Batch Operations ==========
    println!("--- Batch Operations ---");

    // Create another Dragon Ball card
    let card3 = card_storage.save_one(Card::new(
        "Vegeta".to_string(),
        "The Prince of Saiyans".to_string(),
        CardRarity::Legendary,
        None,
    )).await?;
    println!("Created card: {}", card3.name());

    // Copy tags from card1 to card3
    tag_service.copy_tags(card1.card_id(), card3.card_id()).await?;
    println!("Copied tags from {} to {}", card1.name(), card3.name());

    let card3_tags = tag_service.get_card_tags(card3.card_id()).await?;
    println!("{} now has {} tags:", card3.name(), card3_tags.len());
    for tag in &card3_tags {
        println!("  - {}", tag.name());
    }
    println!();

    // ========== 9. Get All Tags by Type ==========
    println!("--- All Tags by Type ---");

    let all_series = tag_service.get_all_series().await?;
    println!("All series tags ({}): {:?}", 
        all_series.len(), 
        all_series.iter().map(|t| t.name()).collect::<Vec<_>>()
    );

    let all_characters = tag_service.get_all_characters().await?;
    println!("All character tags ({}): {:?}", 
        all_characters.len(), 
        all_characters.iter().map(|t| t.name()).collect::<Vec<_>>()
    );

    let all_places = tag_service.get_all_places().await?;
    println!("All place tags ({}): {:?}", 
        all_places.len(), 
        all_places.iter().map(|t| t.name()).collect::<Vec<_>>()
    );

    println!("\n=== Example Complete! ===");

    Ok(())
}
