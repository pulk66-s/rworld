use card::{Card, CardCondition, CardRarity};
use card_instance::{CardInstance, CardInstanceRenderer, RenderOptions};
use frame::Frame;
use user::User;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Card Instance Renderer Example");
    println!("==============================\n");

    // Create a sample user
    let user = User::with_id(1, "player1".to_string(), "player1@example.com".to_string());

    // Create a sample card
    let card = Card::new(
        "Dragon's Fury".to_string(),
        "A powerful dragon card that deals massive damage".to_string(),
        CardRarity::Legendary,
        Some("https://example.com/cards/dragons-fury.png".to_string()),
    );

    // Create a card instance with different conditions
    let conditions = [
        CardCondition::Mint,
        CardCondition::NearMint,
        CardCondition::Excellent,
        CardCondition::LightlyPlayed,
        CardCondition::Played,
        CardCondition::Damaged,
    ];

    // Create a sample frame
    let frame = Frame::new(
        "Gold Frame".to_string(),
        "https://example.com/frames/gold-frame.png".to_string(),
    );

    // Initialize renderer
    let renderer = CardInstanceRenderer::new()?;

    // Default render options
    let default_options = RenderOptions::default();

    // Render the card in each condition
    for condition in conditions.iter() {
        let mut card_instance = CardInstance::new(card.clone(), user.clone());
        card_instance.set_condition(*condition);

        println!("Rendering card in {} condition...", condition.as_str());

        let rendered_bytes = renderer.render(
            &card_instance,
            &frame,
            &default_options,
        )?;

        // Save to file
        let filename = format!("card_instance_{}.png", condition.as_str());
        fs::write(&filename, &rendered_bytes)?;
        println!("  Saved to: {}", filename);
    }

    println!("\n=== Custom Render Options Example ===\n");

    // Example with custom options
    let custom_options = RenderOptions {
        width: 800,
        height: 1120,
        show_name: true,
        apply_condition_filter: true,
        name_font_size: 40.0,
    };

    let mut mint_instance = CardInstance::new(card.clone(), user.clone());
    mint_instance.set_condition(CardCondition::Mint);

    println!("Rendering card with custom size (800x1120)...");
    let custom_rendered = renderer.render(
        &mint_instance,
        &frame,
        &custom_options,
    )?;

    fs::write("card_instance_custom_size.png", &custom_rendered)?;
    println!("  Saved to: card_instance_custom_size.png");

    println!("\n=== Rendering without condition filter ===\n");

    let no_filter_options = RenderOptions {
        apply_condition_filter: false,
        ..Default::default()
    };

    let mut damaged_instance = CardInstance::new(card.clone(), user.clone());
    damaged_instance.set_condition(CardCondition::Damaged);

    println!("Rendering damaged card without filter...");
    let no_filter_rendered = renderer.render(
        &damaged_instance,
        &frame,
        &no_filter_options,
    )?;

    fs::write("card_instance_no_filter.png", &no_filter_rendered)?;
    println!("  Saved to: card_instance_no_filter.png");

    println!("\nAll renders completed successfully!");
    println!("\nNote: This example uses placeholder URLs. In production:");
    println!("  - Ensure card.image_url points to a valid image");
    println!("  - Ensure frame.media_url points to a valid frame image");
    println!("  - Images can be local file paths or HTTP(S) URLs");

    Ok(())
}
