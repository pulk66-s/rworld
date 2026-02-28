use crate::{AlbumRenderOptions, AlbumWithCards, Card, CardRarity};
use common::NamedEntity;
use image::{ImageBuffer, ImageEncoder, Rgba, RgbaImage};
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut, draw_hollow_rect_mut};
use imageproc::rect::Rect;
use ab_glyph::{FontVec, PxScale};

pub struct AlbumRenderer;

impl AlbumRenderer {
    /// Render an album to a PNG image
    pub fn render_album(album: &AlbumWithCards, options: &AlbumRenderOptions) -> Result<Vec<u8>, String> {
        let mut img: RgbaImage = ImageBuffer::new(options.width, options.height);
        
        // Parse background color or use default
        let bg_color = Self::parse_color(options.background_color.as_deref().unwrap_or("#2c3e50"))?;
        
        // Fill background
        for pixel in img.pixels_mut() {
            *pixel = bg_color;
        }

        // Load font for text
        let font_data = include_bytes!("../assets/fonts/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec())
            .map_err(|_| "Failed to load font".to_string())?;

        // Draw album title at the top
        let title_scale = PxScale::from(32.0);
        let title_color = Rgba([255, 255, 255, 255]);
        draw_text_mut(&mut img, title_color, 20, 20, title_scale, &font, &album.album.name);

        // Calculate card slot dimensions
        let margin = 40;
        let top_margin = 80; // Space for title
        let card_spacing = 20;
        let cards_per_row = options.cards_per_row as usize;
        
        let available_width = options.width - (2 * margin);
        let card_width = (available_width - (card_spacing * (cards_per_row as u32 - 1))) / cards_per_row as u32;
        let card_height = (card_width as f32 * 1.4) as u32; // Standard card aspect ratio

        // Calculate number of rows
        let total_slots = album.album.max_slots as usize;
        let rows = (total_slots + cards_per_row - 1) / cards_per_row;

        // Create a map of slot position to card
        let card_map: std::collections::HashMap<i32, &Card> = album.cards
            .iter()
            .map(|(pos, card)| (*pos, card))
            .collect();

        // Draw each slot
        for slot in 0..total_slots {
            let row = slot / cards_per_row;
            let col = slot % cards_per_row;
            
            let x = margin + (col as u32 * (card_width + card_spacing));
            let y = top_margin + (row as u32 * (card_height + card_spacing));

            if let Some(card) = card_map.get(&(slot as i32)) {
                // Draw filled card slot
                Self::draw_card(&mut img, x, y, card_width, card_height, card, &font)?;
            } else if options.show_empty_slots {
                // Draw empty slot
                Self::draw_empty_slot(&mut img, x, y, card_width, card_height);
            }
        }

        // Draw album info at the bottom
        let info_y = (top_margin + (rows as u32 * (card_height + card_spacing)) + 20) as i32;
        let info_text = format!("Cards: {}/{}", album.cards.len(), album.album.max_slots);
        let info_scale = PxScale::from(20.0);
        draw_text_mut(&mut img, title_color, 20, info_y, info_scale, &font, &info_text);

        // Encode to PNG
        let mut buffer = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut buffer);
        encoder.write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgba8,
        ).map_err(|e| format!("Failed to encode PNG: {}", e))?;

        Ok(buffer)
    }

    fn draw_card(
        img: &mut RgbaImage,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        card: &Card,
        font: &FontVec,
    ) -> Result<(), String> {
        // Determine card color based on rarity
        let rarity = card.rarity().unwrap_or(CardRarity::Common);
        let card_color = Self::get_rarity_color(&rarity);
        
        // Draw card background
        let rect = Rect::at(x as i32, y as i32).of_size(width, height);
        draw_filled_rect_mut(img, rect, card_color);

        // Draw border
        let border_color = Self::lighten_color(card_color, 40);
        for i in 0..3 {
            let border_rect = Rect::at((x + i) as i32, (y + i) as i32)
                .of_size(width - 2 * i, height - 2 * i);
            draw_hollow_rect_mut(img, border_rect, border_color);
        }

        // Draw card name (wrap text if too long)
        let name_scale = PxScale::from(18.0);
        let text_color = Rgba([255, 255, 255, 255]);
        
        let name = if card.name().len() > 15 {
            format!("{}...", &card.name()[..12])
        } else {
            card.name().clone()
        };
        
        draw_text_mut(img, text_color, (x + 10) as i32, (y + 10) as i32, name_scale, font, &name);

        // Draw rarity at bottom
        let rarity_scale = PxScale::from(14.0);
        let rarity_text = rarity.as_str();
        draw_text_mut(
            img,
            text_color,
            (x + 10) as i32,
            (y + height - 25) as i32,
            rarity_scale,
            font,
            rarity_text,
        );

        Ok(())
    }

    fn draw_empty_slot(img: &mut RgbaImage, x: u32, y: u32, width: u32, height: u32) {
        let empty_color = Rgba([60, 60, 60, 255]);
        let border_color = Rgba([100, 100, 100, 255]);

        // Draw empty slot background
        let rect = Rect::at(x as i32, y as i32).of_size(width, height);
        draw_filled_rect_mut(img, rect, empty_color);

        // Draw dashed border
        let border_rect = Rect::at(x as i32, y as i32).of_size(width, height);
        draw_hollow_rect_mut(img, border_rect, border_color);
    }

    fn get_rarity_color(rarity: &CardRarity) -> Rgba<u8> {
        match rarity {
            CardRarity::Common => Rgba([169, 169, 169, 255]),    // Gray
            CardRarity::Uncommon => Rgba([30, 144, 255, 255]),   // Blue
            CardRarity::Rare => Rgba([138, 43, 226, 255]),       // Purple
            CardRarity::Epic => Rgba([218, 165, 32, 255]),       // Gold
            CardRarity::Legendary => Rgba([255, 140, 0, 255]),   // Orange
        }
    }

    fn lighten_color(color: Rgba<u8>, amount: u8) -> Rgba<u8> {
        Rgba([
            color[0].saturating_add(amount),
            color[1].saturating_add(amount),
            color[2].saturating_add(amount),
            color[3],
        ])
    }

    fn parse_color(hex: &str) -> Result<Rgba<u8>, String> {
        let hex = hex.trim_start_matches('#');
        
        if hex.len() != 6 {
            return Err("Invalid color format. Use #RRGGBB".to_string());
        }

        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| "Invalid hex color".to_string())?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| "Invalid hex color".to_string())?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| "Invalid hex color".to_string())?;

        Ok(Rgba([r, g, b, 255]))
    }
}
