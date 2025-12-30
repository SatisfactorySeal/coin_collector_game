use macroquad::prelude::*;
use macroquad::math::Vec2;

use crate::player as player;

/*
 * A struct that represents the camera.
 * It has a Camera2D and a size
 */
pub struct Camera {
    cam: Camera2D,
    size: Vec2,
}

impl Camera {
    /*
     * Constructor for the Camera struct. Creates a macroquad 2D camera and the screen size
     */
    pub fn new(location: Vec2, screen_size: Vec2) -> Camera {
        let x_pos = location.x - screen_size.x / 2.0 - (player::TILE_WIDTH as f32) / 2.0;
        let y_pos: f32 = location.y + 320.0;
        let camera: Camera2D = Camera2D::from_display_rect(Rect::new(x_pos, y_pos, screen_size.x, -screen_size.y));
        Camera {
            cam: camera,
            size: screen_size
        }
    }

    /*
     * Update the camera with the current position of the player
     */
    pub fn update(& mut self, location: Vec2) {
        let x_pos = location.x - self.size.x / 2.0 - (player::TILE_WIDTH as f32) / 2.0;
        let y_pos: f32 = location.y + 320.0;
        self.cam = Camera2D::from_display_rect(Rect::new(x_pos, y_pos, self.size.x, -self.size.y));
    }

    /* 
     * Returns a reference to the camera
     */
    pub fn get_camera_ref(&self) -> &Camera2D {
        return &self.cam;
    }
}