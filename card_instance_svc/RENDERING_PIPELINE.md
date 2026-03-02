# Card Instance Rendering Pipeline

## Overview

The card instance rendering system creates composite images by layering multiple elements together with visual effects based on the card's condition.

## Rendering Pipeline

```
┌─────────────────────────────────────────────────────────────────┐
│                    CARD INSTANCE RENDERER                       │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 1: Load Source Images       │
         │                                     │
         │  • Card Image (from URL/path)      │
         │  • Frame Image (from URL/path)     │
         └────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 2: Resize Images            │
         │                                     │
         │  • Scale card to target size       │
         │  • Scale frame to match card       │
         │  • Use Lanczos3 filter (quality)   │
         └────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 3: Composite Base           │
         │                                     │
         │  Card Image + Frame (alpha blend)  │
         │  ═══════════════════════════════   │
         │  Result: Card with frame overlay   │
         └────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 4: Apply Condition Filter   │
         │            (if enabled)             │
         │  ┌──────────────────────────────┐  │
         │  │ Mint: No filter              │  │
         │  │ Near Mint: Subtle overlay    │  │
         │  │ Excellent: Light filter      │  │
         │  │ Lightly Played: Color tint   │  │
         │  │ Played: Brown + 3 scratches  │  │
         │  │ Damaged: Heavy + 8 scratches │  │
         │  └──────────────────────────────┘  │
         └────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 5: Draw Card Name           │
         │            (if enabled)             │
         │  • Semi-transparent black bar      │
         │  • White text at bottom            │
         │  • Configurable font size          │
         └────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 6: Draw Condition Badge     │
         │                                     │
         │  • Top-right corner                │
         │  • Color-coded by condition        │
         │  • Condition text label            │
         └────────────────────────────────────┘
                              │
                              ▼
         ┌────────────────────────────────────┐
         │   Step 7: Encode to PNG            │
         │                                     │
         │  Output: PNG byte array            │
         └────────────────────────────────────┘
                              │
                              ▼
                      ┌───────────────┐
                      │  PNG Output   │
                      └───────────────┘
```

## Visual Layer Breakdown

```
Top Layer:    ┌─────────────────────────────┐
              │  [MINT] ← Condition Badge   │  Layer 4
              ├─────────────────────────────┤
              │                             │
              │                             │
              │    Frame Overlay            │  Layer 2
              │    (Semi-transparent)       │
              │                             │
              │      Card Image             │  Layer 1 (Base)
              │                             │
              ├─────────────────────────────┤
              │ █████████████████████████   │  Layer 5
              │ █ "Dragon's Fury"      █   │  (Name bar)
Bottom Layer: └─────────────────────────────┘

              Plus: Condition Filter (Layer 3 - overlay on all)
```

## Condition Effects Matrix

| Condition      | Filter α | Color Tint | Scratches | Badge Color |
|----------------|----------|------------|-----------|-------------|
| Mint           | 0%       | None       | 0         | Green       |
| Near Mint      | 0%       | None       | 0         | Blue        |
| Excellent      | 5%       | Yellow     | 0         | Lt Blue     |
| Lightly Played | 10%      | Brown      | 0         | Yellow      |
| Played         | 20%      | Brown      | 3         | Orange      |
| Damaged        | 30%      | Dark Brown | 8         | Red         |

α = Alpha opacity for color filter

## Data Flow

```
┌────────────┐     ┌──────────┐     ┌────────────────┐
│ CardInstance│────▶│ Renderer │────▶│ PNG Bytes      │
│  + Card     │     │          │     │ (ready to save │
│  + Owner    │     │  Needs:  │     │  or transmit)  │
│  + Condition│     │  + Frame │     └────────────────┘
└────────────┘     │  + Options│
                   └──────────┘
```

## Image Sources

```
Card Image URL:  https://example.com/cards/dragon.png
                 OR
                 /local/path/to/card.png
                        │
                        ▼
                 ┌─────────────┐
                 │  HTTP GET   │  (for https://)
                 │     or      │
                 │  File Read  │  (for local paths)
                 └─────────────┘
                        │
                        ▼
                 Image Decoder
                        │
                        ▼
                 DynamicImage (in memory)
```

## Alpha Blending Formula

For overlaying frame on card:

```
result_pixel = (overlay × α) + (base × (1 - α))

Where:
  α = overlay pixel alpha / 255
  overlay = frame pixel RGB
  base = card pixel RGB
```

## Performance Profile

```
Operation         Time (approx)   Memory
─────────────────────────────────────────
Load Image (HTTP)  100-500ms      Variable
Load Image (Local)   1-10ms       Variable
Resize (Lanczos3)   10-50ms       Width×Height×4 bytes
Alpha Blend          5-20ms       Width×Height×4 bytes
Draw Text            1-5ms        Minimal
PNG Encode          20-100ms      ~Output size×1.5
─────────────────────────────────────────
Total (w/o HTTP)    ~35-185ms     Width×Height×8 bytes
Total (w/ HTTP)    ~135-685ms     Width×Height×8 bytes
```

*Times for 600×840 image on moderate hardware*

## Optimization Strategies

```
┌───────────────────────────────────────────────┐
│  Single Render (No Optimization)              │
│  ═══════════════════════════════════════      │
│  Load → Resize → Composite → Encode           │
│  ~150ms per card                              │
└───────────────────────────────────────────────┘

┌───────────────────────────────────────────────┐
│  With Caching                                 │
│  ═══════════════════════════════════════      │
│  Cache Key: card_id + frame_id + condition    │
│  First: 150ms, Subsequent: <1ms               │
└───────────────────────────────────────────────┘

┌───────────────────────────────────────────────┐
│  Batch Rendering (Future)                     │
│  ═══════════════════════════════════════      │
│  Process multiple cards in parallel           │
│  Potential: ~90ms per card (parallel I/O)     │
└───────────────────────────────────────────────┘
```

## Integration Points

```
┌──────────────────┐
│  HTTP API        │
│  GET /cards/{id} │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐      ┌─────────────┐
│  Card Service    │─────▶│  Renderer   │
│  (Get Instance)  │      │  (Compose)  │
└──────────────────┘      └─────────────┘
         │                        │
         ▼                        ▼
┌──────────────────┐      ┌─────────────┐
│  Frame Service   │      │ PNG Response│
│  (Get Frame)     │      │  (Return)   │
└──────────────────┘      └─────────────┘
```

## File Structure

```
card_instance_svc/
├── src/
│   ├── lib.rs              (exports)
│   ├── instance.rs         (CardInstance type)
│   └── renderer.rs         (★ Rendering logic)
├── assets/
│   └── fonts/
│       └── DejaVuSans.ttf  (required font)
├── examples/
│   └── render_card_instance.rs
└── Cargo.toml              (dependencies)
```

## Dependencies Graph

```
CardInstanceRenderer
    │
    ├─── image (load, resize, encode)
    ├─── imageproc (drawing primitives)
    ├─── ab_glyph (font rendering)
    ├─── reqwest (HTTP fetching)
    │
    └─── Consumes:
            ├─── CardInstance
            │       └─── Card (name, image_url)
            │       └─── Condition (visual effects)
            │
            └─── Frame (media_url)
```

## Example Output Comparison

```
┌──────────────┬──────────────┬──────────────┐
│     MINT     │   PLAYED     │   DAMAGED    │
├──────────────┼──────────────┼──────────────┤
│ [GREEN]      │ [ORANGE]     │ [RED]        │
│ ┌──────────┐ │ ┌──────────┐ │ ┌──────────┐ │
│ │          │ │ │ ─────    │ │ │ ─── ──   │ │
│ │  Clear   │ │ │  Brown   │ │ │  Dark    │ │
│ │  Image   │ │ │  Tint    │ │ │  Brown   │ │
│ │          │ │ │ ──────   │ │ │ ─── ──── │ │
│ │  Frame   │ │ │  Frame   │ │ │  Frame   │ │
│ └──────────┘ │ └──────────┘ │ └──────────┘ │
│ ▓▓▓▓▓▓▓▓▓▓▓▓ │ ▓▓▓▓▓▓▓▓▓▓▓▓ │ ▓▓▓▓▓▓▓▓▓▓▓▓ │
│ ▓ Name Bar ▓ │ ▓ Name Bar ▓ │ ▓ Name Bar ▓ │
└──────────────┴──────────────┴──────────────┘
```

## Error Handling

```
render() Result<Vec<u8>, String>
    │
    ├─ Image Load Error
    │   └─ "Failed to fetch/load image: {url}"
    │
    ├─ Font Error
    │   └─ "Failed to load font"
    │
    └─ Encode Error
        └─ "Failed to encode PNG: {error}"
```

Each error is wrapped in a descriptive string for easy debugging.
