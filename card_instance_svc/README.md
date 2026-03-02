# Card Instance Rendering System

A comprehensive rendering system for compositing card instances with frames, names, and condition filters.

## Features

- **Image Composition**: Combines card image, frame overlay, and text elements
- **Condition Filters**: Visual effects that show card wear based on condition
- **Flexible Options**: Customizable dimensions, text size, and rendering features
- **Multiple Image Sources**: Supports both HTTP(S) URLs and local file paths
- **Condition Badge**: Visual indicator showing the card's condition

## Card Conditions

The renderer supports six condition levels, each with unique visual effects:

1. **Mint** - Perfect condition, no visual effects
2. **Near Mint** - Minimal wear, subtle overlay
3. **Excellent** - Light wear with slight color filter
4. **Lightly Played** - Noticeable wear with stronger filter
5. **Played** - Visible wear with scratches and marks
6. **Damaged** - Heavy wear with multiple damage marks

## Usage

### Basic Example

```rust
use card_instance::{CardInstance, CardInstanceRenderer, RenderOptions};
use frame::Frame;

// Create renderer
let renderer = CardInstanceRenderer::new()?;

// Render card instance
let rendered_bytes = renderer.render(
    &card_instance,
    &frame,
    &RenderOptions::default(),
)?;

// Save to file
std::fs::write("output.png", &rendered_bytes)?;
```

### Custom Options

```rust
let options = RenderOptions {
    width: 800,
    height: 1120,
    show_name: true,
    apply_condition_filter: true,
    name_font_size: 40.0,
};

let rendered = renderer.render(&card_instance, &frame, &options)?;
```

### Using Custom Fonts

```rust
let font_data = std::fs::read("path/to/font.ttf")?;
let renderer = CardInstanceRenderer::with_font(font_data)?;
```

## Render Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `width` | `u32` | 600 | Output image width in pixels |
| `height` | `u32` | 840 | Output image height (5:7 ratio) |
| `show_name` | `bool` | `true` | Display card name at bottom |
| `apply_condition_filter` | `bool` | `true` | Apply visual condition effects |
| `name_font_size` | `f32` | 32.0 | Font size for card name |

## Image Composition Process

1. **Load Images**: Fetch card and frame images from URLs or local paths
2. **Resize**: Scale both images to target dimensions
3. **Composite**: Overlay frame on card using alpha blending
4. **Condition Filter**: Apply wear effects based on card condition
5. **Text Overlay**: Draw card name with semi-transparent background
6. **Condition Badge**: Add condition indicator in top-right corner
7. **Encode**: Convert to PNG format

## Condition Visual Effects

### Color Filters

Each condition applies a different color overlay:
- **Excellent**: Slight yellow tint
- **Lightly Played**: Warmer brown tones
- **Played**: Noticeable brown/sepia filter
- **Damaged**: Heavy brown filter with reduced brightness

### Wear Marks

Cards in Played and Damaged condition show physical wear:
- **Played**: 3 scratch marks
- **Damaged**: 8 scratch marks scattered across the image

### Condition Badge Colors

- **Mint**: Green (#00C864)
- **Near Mint**: Blue (#0096C8)
- **Excellent**: Light Blue (#6464C8)
- **Lightly Played**: Yellow (#C8C800)
- **Played**: Orange (#FF8C00)
- **Damaged**: Red (#C83232)

## Running the Example

```bash
cargo run --example render_card_instance
```

This will generate multiple PNG files showing the same card in different conditions.

## Integration with Services

### With Album Service

```rust
// Render all cards in an album
for (position, card) in album.cards.iter() {
    let card_instance = CardInstance::new(card.clone(), owner.clone());
    let rendered = renderer.render(&card_instance, &frame, &options)?;
    // Save or transmit rendered image
}
```

### With Frame Service

```rust
// Get frame from frame service
let frame = frame_storage.get_frame_by_id(frame_id)?;

// Render card with selected frame
let rendered = renderer.render(&card_instance, &frame, &options)?;
```

### HTTP API Integration

```rust
use axum::{Router, routing::get, response::IntoResponse};
use axum::http::header;

async fn render_card_endpoint(
    Path((card_id, frame_id)): Path<(u32, u32)>,
) -> impl IntoResponse {
    let renderer = CardInstanceRenderer::new()?;
    let card_instance = get_card_instance(card_id)?;
    let frame = get_frame(frame_id)?;
    
    let png_bytes = renderer.render(
        &card_instance,
        &frame,
        &RenderOptions::default(),
    )?;

    (
        [(header::CONTENT_TYPE, "image/png")],
        png_bytes,
    )
}
```

## Dependencies

The renderer requires the following crates:
- `image` - Image processing and encoding
- `imageproc` - Drawing primitives and text
- `ab_glyph` - Font rendering
- `reqwest` - HTTP image fetching (with `blocking` feature)

## Asset Requirements

The renderer requires a TrueType font file at:
```
card_instance_svc/assets/fonts/DejaVuSans.ttf
```

This font is used for rendering card names and condition badges.

## Performance Considerations

- **Image Loading**: HTTP fetches may be slow; consider caching
- **Memory Usage**: High-resolution images require more memory
- **Encoding**: PNG encoding is CPU-intensive for large images

## Future Enhancements

Potential improvements:
- [ ] Async rendering support
- [ ] Image caching layer
- [ ] More condition visual effects (tears, bends, etc.)
- [ ] Custom frame positioning/sizing
- [ ] Holographic/foil card effects
- [ ] Multiple text fields (description, stats, etc.)
- [ ] Watermark support
- [ ] Batch rendering optimization
