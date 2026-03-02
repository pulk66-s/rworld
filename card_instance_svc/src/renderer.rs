use crate::CardInstance;
use card::CardCondition;
use common::NamedEntity;
use frame::Frame;
use image::{DynamicImage, ImageBuffer, ImageEncoder, Rgba, RgbaImage};
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut};
use imageproc::rect::Rect;
use ab_glyph::{FontVec, PxScale};

pub struct CardInstanceRenderer {
    font: FontVec,
}

#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Width of the output image
    pub width: u32,
    /// Height of the output image
    pub height: u32,
    /// Whether to show the card name
    pub show_name: bool,
    /// Whether to apply condition filter
    pub apply_condition_filter: bool,
    /// Font size for the card name
    pub name_font_size: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 600,
            height: 840, // Standard card aspect ratio (5:7)
            show_name: true,
            apply_condition_filter: true,
            name_font_size: 32.0,
        }
    }
}

impl CardInstanceRenderer {
    /// Create a new renderer with the default font
    pub fn new() -> Result<Self, String> {
        let font_data = include_bytes!("../assets/fonts/DejaVuSans.ttf");
        let font = FontVec::try_from_vec(font_data.to_vec())
            .map_err(|_| "Failed to load font".to_string())?;
        Ok(Self { font })
    }

    /// Create a renderer with a custom font
    pub fn with_font(font_data: Vec<u8>) -> Result<Self, String> {
        let font = FontVec::try_from_vec(font_data)
            .map_err(|_| "Failed to load font".to_string())?;
        Ok(Self { font })
    }

    /// Render a card instance with a frame to a PNG image
    pub fn render(
        &self,
        card_instance: &CardInstance,
        frame: &Frame,
        options: &RenderOptions,
    ) -> Result<Vec<u8>, String> {
        // Load the card image
        let card_img = self.load_image_from_url(
            card_instance.card().image_url()
                .ok_or("Card has no image URL")?,
        )?;

        // Load the frame image
        let frame_img = self.load_image_from_url(frame.media_url())?;

        // Create the composite image
        let mut composite = self.composite_images(card_img, frame_img, options)?;

        // Apply condition filter if enabled
        if options.apply_condition_filter {
            self.apply_condition_filter(&mut composite, card_instance.condition());
        }

        // Draw card name if enabled
        if options.show_name {
            self.draw_card_name(&mut composite, card_instance.card().name(), options);
        }

        // Draw condition badge
        self.draw_condition_badge(&mut composite, card_instance.condition(), options);

        // Encode to PNG
        self.encode_to_png(composite)
    }

    /// Load an image from a URL (supports both http(s) and local file paths)
    fn load_image_from_url(&self, url: &str) -> Result<DynamicImage, String> {
        if url.starts_with("http://") || url.starts_with("https://") {
            // Fetch from HTTP(S)
            let response = reqwest::blocking::get(url)
                .map_err(|e| format!("Failed to fetch image from {}: {}", url, e))?;
            
            let bytes = response.bytes()
                .map_err(|e| format!("Failed to read image bytes: {}", e))?;
            
            image::load_from_memory(&bytes)
                .map_err(|e| format!("Failed to load image: {}", e))
        } else {
            // Load from local file path
            image::open(url)
                .map_err(|e| format!("Failed to load image from {}: {}", url, e))
        }
    }

    /// Composite the card image with the frame
    fn composite_images(
        &self,
        card_img: DynamicImage,
        frame_img: DynamicImage,
        options: &RenderOptions,
    ) -> Result<RgbaImage, String> {
        // Create base canvas
        let mut canvas: RgbaImage = ImageBuffer::new(options.width, options.height);

        // Resize card image to fit the canvas
        let card_resized = card_img.resize_exact(
            options.width,
            options.height,
            image::imageops::FilterType::Lanczos3,
        );

        // Copy card image to canvas
        for (x, y, pixel) in card_resized.to_rgba8().enumerate_pixels() {
            if x < options.width && y < options.height {
                canvas.put_pixel(x, y, *pixel);
            }
        }

        // Resize frame to match canvas size
        let frame_resized = frame_img.resize_exact(
            options.width,
            options.height,
            image::imageops::FilterType::Lanczos3,
        );

        // Overlay frame with alpha blending
        for (x, y, frame_pixel) in frame_resized.to_rgba8().enumerate_pixels() {
            if x < options.width && y < options.height {
                let base_pixel = canvas.get_pixel(x, y);
                let blended = self.alpha_blend(*base_pixel, *frame_pixel);
                canvas.put_pixel(x, y, blended);
            }
        }

        Ok(canvas)
    }

    /// Alpha blend two pixels
    fn alpha_blend(&self, base: Rgba<u8>, overlay: Rgba<u8>) -> Rgba<u8> {
        let alpha = overlay[3] as f32 / 255.0;
        let inv_alpha = 1.0 - alpha;

        Rgba([
            ((overlay[0] as f32 * alpha) + (base[0] as f32 * inv_alpha)) as u8,
            ((overlay[1] as f32 * alpha) + (base[1] as f32 * inv_alpha)) as u8,
            ((overlay[2] as f32 * alpha) + (base[2] as f32 * inv_alpha)) as u8,
            255, // Fully opaque result
        ])
    }

    /// Apply a visual filter based on the card condition
    fn apply_condition_filter(&self, img: &mut RgbaImage, condition: CardCondition) {
        let (filter_color, filter_alpha) = match condition {
            CardCondition::Mint => return, // No filter for mint condition
            CardCondition::NearMint => (Rgba([255, 255, 255, 0]), 0.0), // Minimal filter
            CardCondition::Excellent => (Rgba([240, 240, 200, 10]), 0.05),
            CardCondition::LightlyPlayed => (Rgba([220, 200, 180, 20]), 0.10),
            CardCondition::Played => (Rgba([180, 160, 140, 40]), 0.20),
            CardCondition::Damaged => (Rgba([140, 120, 100, 60]), 0.30),
        };

        // Apply a subtle overlay to show wear
        if filter_alpha > 0.0 {
            for pixel in img.pixels_mut() {
                *pixel = self.apply_filter(*pixel, filter_color, filter_alpha);
            }
        }

        // Add scratches or damage marks for worse conditions
        if matches!(condition, CardCondition::Played | CardCondition::Damaged) {
            self.add_wear_marks(img, condition);
        }
    }

    /// Apply a color filter to a pixel
    fn apply_filter(&self, base: Rgba<u8>, filter: Rgba<u8>, strength: f32) -> Rgba<u8> {
        Rgba([
            ((base[0] as f32 * (1.0 - strength)) + (filter[0] as f32 * strength)) as u8,
            ((base[1] as f32 * (1.0 - strength)) + (filter[1] as f32 * strength)) as u8,
            ((base[2] as f32 * (1.0 - strength)) + (filter[2] as f32 * strength)) as u8,
            base[3],
        ])
    }

    /// Add wear marks for damaged cards
    fn add_wear_marks(&self, img: &mut RgbaImage, condition: CardCondition) {
        let wear_color = Rgba([100, 80, 60, 180]);
        let num_marks = match condition {
            CardCondition::Played => 3,
            CardCondition::Damaged => 8,
            _ => 0,
        };

        // Add some random-looking scratches (using deterministic positions for consistency)
        let positions = [
            (50, 100, 120, 105),
            (200, 300, 350, 310),
            (400, 150, 450, 160),
            (100, 600, 180, 610),
            (300, 700, 400, 705),
            (450, 400, 520, 405),
            (150, 250, 200, 255),
            (350, 500, 420, 510),
        ];

        for i in 0..num_marks.min(positions.len()) {
            let (x1, y1, x2, y2) = positions[i];
            if x2 < img.width() && y2 < img.height() {
                // Draw a simple line as a scratch
                draw_filled_rect_mut(
                    img,
                    Rect::at(x1 as i32, y1 as i32).of_size((x2 - x1) as u32, (y2 - y1) as u32),
                    wear_color,
                );
            }
        }
    }

    /// Draw the card name at the bottom of the image
    fn draw_card_name(&self, img: &mut RgbaImage, name: &str, options: &RenderOptions) {
        let scale = PxScale::from(options.name_font_size);
        let text_color = Rgba([255, 255, 255, 255]);
        
        // Calculate text position (bottom center with background)
        let text_y = (options.height as f32 * 0.88) as i32;
        let text_x = 20;

        // Draw semi-transparent background for text
        let bg_height = (options.name_font_size * 1.8) as u32;
        let bg_rect = Rect::at(0, (options.height - bg_height) as i32)
            .of_size(options.width, bg_height);
        let bg_color = Rgba([0, 0, 0, 180]);
        draw_filled_rect_mut(img, bg_rect, bg_color);

        // Draw text
        draw_text_mut(img, text_color, text_x, text_y, scale, &self.font, name);
    }

    /// Draw a condition badge in the top-right corner
    fn draw_condition_badge(&self, img: &mut RgbaImage, condition: CardCondition, options: &RenderOptions) {
        let badge_width = 120;
        let badge_height = 40;
        let margin = 10;
        
        let badge_x = (options.width - badge_width - margin) as i32;
        let badge_y = margin as i32;

        // Draw badge background with condition-specific color
        let bg_color = self.get_condition_color(condition);
        let rect = Rect::at(badge_x, badge_y).of_size(badge_width, badge_height);
        draw_filled_rect_mut(img, rect, bg_color);

        // Draw condition text
        let scale = PxScale::from(16.0);
        let text_color = Rgba([255, 255, 255, 255]);
        let condition_text = self.get_condition_display_name(condition);
        
        draw_text_mut(
            img,
            text_color,
            badge_x + 5,
            badge_y + 12,
            scale,
            &self.font,
            condition_text,
        );
    }

    /// Get display color for condition badge
    fn get_condition_color(&self, condition: CardCondition) -> Rgba<u8> {
        match condition {
            CardCondition::Mint => Rgba([0, 200, 100, 230]),        // Green
            CardCondition::NearMint => Rgba([0, 150, 200, 230]),    // Blue
            CardCondition::Excellent => Rgba([100, 100, 200, 230]), // Light Blue
            CardCondition::LightlyPlayed => Rgba([200, 200, 0, 230]), // Yellow
            CardCondition::Played => Rgba([255, 140, 0, 230]),      // Orange
            CardCondition::Damaged => Rgba([200, 50, 50, 230]),     // Red
        }
    }

    /// Get display name for condition
    fn get_condition_display_name(&self, condition: CardCondition) -> &'static str {
        match condition {
            CardCondition::Mint => "MINT",
            CardCondition::NearMint => "NEAR MINT",
            CardCondition::Excellent => "EXCELLENT",
            CardCondition::LightlyPlayed => "LT PLAYED",
            CardCondition::Played => "PLAYED",
            CardCondition::Damaged => "DAMAGED",
        }
    }

    /// Encode image to PNG bytes
    fn encode_to_png(&self, img: RgbaImage) -> Result<Vec<u8>, String> {
        let mut buffer = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut buffer);
        encoder
            .write_image(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|e| format!("Failed to encode PNG: {}", e))?;
        Ok(buffer)
    }
}

impl Default for CardInstanceRenderer {
    fn default() -> Self {
        Self::new().expect("Failed to create default renderer")
    }
}
