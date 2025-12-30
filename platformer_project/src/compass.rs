use std::f32::consts::PI;

use macroquad::prelude::*;
use macroquad::math::Vec2;

const COMPASS_WIDTH: u32 = 26;
const COMPASS_HEIGHT: u32 = 60;

/*
 * A struct that represents the compass.
 * It has a texture and a location
 */
pub struct Compass {
    tex: Texture2D,
    loc: Vec2
}

impl Compass {
    /*
     * Constructor for the Compass struct. Creates a new compass object with a default location and a texture
     */
    pub fn new(compass_texture: Texture2D) -> Compass {
        Compass {tex: compass_texture, loc: vec2(640., 30.)}
    }

    /*
     * Draw the compass to the screen
     */
    pub fn draw(&self, direction: Vec2) {
        let rot: f32 = (-direction.y / direction.x).atan() + PI;

        draw_texture_ex(&self.tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new(0., 0., COMPASS_WIDTH as f32, COMPASS_HEIGHT as f32)),
                rotation: rot,
                ..Default::default()
            });
    }    
}