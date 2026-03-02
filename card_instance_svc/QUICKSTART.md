# Card Instance Renderer - Quick Start Guide

This guide will help you quickly get started with the card instance rendering system.

## Installation

Add the dependency to your `Cargo.toml`:

```toml
[dependencies]
card_instance = { path = "../card_instance_svc" }
frame = { path = "../frame_svc" }
card = { path = "../card_svc" }
```

## Basic Usage - 3 Steps

### Step 1: Create the Renderer

```rust
use card_instance::CardInstanceRenderer;

let renderer = CardInstanceRenderer::new()?;
```

### Step 2: Prepare Your Data

You need:
- A `CardInstance` (contains the card, owner, and condition)
- A `Frame` (the decorative frame to overlay)

```rust
use card_instance::CardInstance;
use card::{Card, CardCondition};
use frame::Frame;

// Your card instance
let card_instance = /* get from database or create */;

// Your frame
let frame = Frame::new(
    "Gold Frame".to_string(),
    "path/to/frame.png".to_string(),
);
```

### Step 3: Render!

```rust
use card_instance::RenderOptions;

let png_bytes = renderer.render(
    &card_instance,
    &frame,
    &RenderOptions::default(),
)?;

// Save to file
std::fs::write("output.png", &png_bytes)?;
```

## Complete Example

```rust
use card_instance::{CardInstance, CardInstanceRenderer, RenderOptions};
use card::{Card, CardCondition, CardRarity};
use frame::Frame;
use user::User;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Create renderer
    let renderer = CardInstanceRenderer::new()?;
    
    // 2. Create sample data
    let user = User::with_id(1, "player".to_string(), "player@example.com".to_string());
    
    let card = Card::new(
        "Fire Dragon".to_string(),
        "A legendary dragon".to_string(),
        CardRarity::Legendary,
        Some("https://example.com/dragon.png".to_string()),
    );
    
    let mut card_instance = CardInstance::new(card, user);
    card_instance.set_condition(CardCondition::Mint);
    
    let frame = Frame::new(
        "Gold".to_string(),
        "https://example.com/gold-frame.png".to_string(),
    );
    
    // 3. Render
    let png_bytes = renderer.render(
        &card_instance,
        &frame,
        &RenderOptions::default(),
    )?;
    
    // 4. Save
    std::fs::write("card_output.png", &png_bytes)?;
    
    println!("Card rendered successfully!");
    Ok(())
}
```

## Customizing the Output

### Change Size

```rust
let options = RenderOptions {
    width: 800,
    height: 1120,
    ..Default::default()
};
```

### Hide Card Name

```rust
let options = RenderOptions {
    show_name: false,
    ..Default::default()
};
```

### Disable Condition Effects

```rust
let options = RenderOptions {
    apply_condition_filter: false,
    ..Default::default()
};
```

### Larger Text

```rust
let options = RenderOptions {
    name_font_size: 48.0,
    ..Default::default()
};
```

## Working with Different Conditions

```rust
// Render the same card in different conditions
let conditions = [
    CardCondition::Mint,
    CardCondition::Played,
    CardCondition::Damaged,
];

for condition in conditions {
    card_instance.set_condition(condition);
    let png = renderer.render(&card_instance, &frame, &RenderOptions::default())?;
    std::fs::write(format!("card_{}.png", condition.as_str()), &png)?;
}
```

## Image Sources

The renderer supports multiple image sources:

### HTTP URLs
```rust
let card = Card::new(
    "Dragon".to_string(),
    "Description".to_string(),
    CardRarity::Rare,
    Some("https://example.com/dragon.png".to_string()),
);
```

### Local Files
```rust
let frame = Frame::new(
    "Gold".to_string(),
    "/path/to/frames/gold.png".to_string(),
);
```

## Running the Example

Try the included example:

```bash
cd card_instance_svc
cargo run --example render_card_instance
```

This will generate multiple PNG files showing different conditions.

## Common Issues

### "Card has no image URL"
- Ensure your card has an `image_url` set
- Check that the URL is valid and accessible

### "Failed to fetch image"
- Verify the URL is correct
- Check network connectivity for HTTP(S) URLs
- Ensure local file paths exist

### "Failed to load font"
- Verify `assets/fonts/DejaVuSans.ttf` exists
- Check file permissions

## Next Steps

- Read the full [README.md](./README.md) for detailed documentation
- Check [examples/render_card_instance.rs](./examples/render_card_instance.rs) for more examples
- Integrate with your HTTP API or service layer

## API Integration Example

```rust
use axum::{Router, routing::get, extract::Path, response::IntoResponse};
use axum::http::header;

async fn get_card_image(
    Path((card_id, frame_id)): Path<(u32, u32)>,
) -> Result<impl IntoResponse, String> {
    // Get data from storage
    let card_instance = storage.get_card_instance(card_id)?;
    let frame = frame_storage.get_frame(frame_id)?;
    
    // Render
    let renderer = CardInstanceRenderer::new()?;
    let png_bytes = renderer.render(
        &card_instance,
        &frame,
        &RenderOptions::default(),
    )?;
    
    // Return as PNG response
    Ok((
        [(header::CONTENT_TYPE, "image/png")],
        png_bytes,
    ))
}
```

## Performance Tips

1. **Reuse the renderer**: Create it once and reuse for multiple renders
2. **Cache rendered images**: Store frequently requested renders
3. **Consider async**: For HTTP fetching, consider async/await patterns
4. **Optimize image sizes**: Use smaller source images when possible

## Support

For more help, see:
- [README.md](./README.md) - Full documentation
- [Condition Guide](../card_svc/CARD_CONDITION_GUIDE.md) - Card condition details
