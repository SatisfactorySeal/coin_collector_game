use macroquad::prelude::*;

use crate::player as player;
use crate::level as level;
use crate::player::State;

const PLAYER_SPEED: f32 = player::PLAYER_SPEED;
const PLAYER_WIDTH: u32 = player::TILE_WIDTH;
const PLAYER_HEIGHT: u32 = player::TILE_HEIGHT;
const WALL_WIDTH: u32 = level::TILE_WIDTH;
const WALL_HEIGHT: u32 = level::TILE_HEIGHT;
const SPIKE_WIDTH: u32 = level::SPIKE_WIDTH;
const SPIKE_HEIGHT: u32 = level::SPIKE_HEIGHT;
const BULLET_WIDTH: u32 = level::BULLET_WIDTH;
const BULLET_HEIGHT: u32 = level::BULLET_HEIGHT;
const SPIKY_WIDTH: u32 = level::SPIKY_WIDTH;
const SPIKY_HEIGHT: u32 = level::SPIKY_HEIGHT;
const COIN_WIDTH: u32 = level::COIN_WIDTH;
const COIN_HEIGHT: u32 = level::COIN_HEIGHT;
const GRAVITY: i32 = 1;
const DEATH_RESET_COUNTER: u32 = 108;

/*
 * A struct that represents the game world.
 * It contains a reference to the player character and the level
 */
pub struct World<'a> {
    player_character: &'a mut player::Player,
    main_level: &'a mut level::Level,
    score: u32,
    counter: u32,
    found: bool
}

impl World<'_> {
    /*
     * Constructor for the World struct. Creates a new World object with a reference to a player and a level
     */
    pub fn new<'a>(player_ref: &'a mut player::Player, level_ref: &'a mut level::Level) -> World<'a> {
        World {player_character: player_ref, main_level: level_ref, score: 0, counter: DEATH_RESET_COUNTER, found: false}
    }

    /*
     * Update the game state. This is called each frame.
     * Handles movement of the player and some state changes
     */
    pub fn update(&mut self) {
        // Reset the game with the R button
        if is_key_pressed(KeyCode::R) {
            self.reset_world();
            return;
        }

        if self.main_level.get_current_room() == 0 {
            if self.found {
                self.score += 1;
                self.found = false;
            }
            self.main_level.spawn_coin();
        }

        // Check for player death
        if self.player_character.get_dead() {
            if self.counter > 0 {
                self.counter -= 1;
            }
            if self.counter == 64 {
                self.player_character.start_dead();
            }
            if self.counter == 0 {
                self.reset_world();
            }
            return;
        }

        // Update the cannons
        self.main_level.update_cannons(self.get_player_loc());

        // Update the bullets
        self.main_level.update_bullets();

        // Update the spiky balls
        self.main_level.update_spiky_balls();

        // Horizontal player movement
        let mut dx: i32 = match(is_key_down(KeyCode::Left), is_key_down(KeyCode::Right)) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0
        };

        // Movement is locked during a walljump
        if *self.player_character.get_state() == State::WALLJUMP {
            if self.player_character.get_flip() {
                dx = -1;
            }
            else {
                dx = 1;
            }
        }

        // Exit wall slide by moving off the wall
        if *self.player_character.get_state() == State::WALLSLIDE {
            if dx == 1 && !self.player_character.get_flip() {
                self.player_character.set_state(State::MIDAIR);
            }
            if dx == -1 && self.player_character.get_flip() {
                self.player_character.set_state(State::MIDAIR);
            }
        }

        // Update the x coordinate with the horizontal movement
        let new_x: f32 = self.find_new_x(dx);
        self.player_character.update_x(new_x, dx);

        // Vertical player movement
        let dy = self.player_character.get_vspeed();
        if !self.player_character.get_grounded() {
            self.player_character.set_vspeed(self.player_character.get_vspeed() + GRAVITY);
        }

        // Jump if on the ground
        if (self.player_character.get_grounded() || *self.player_character.get_state() == State::WALLSLIDE) && is_key_pressed(KeyCode::Space) {
                self.player_character.jump();
        }

        // Update the y coordinate with the vertical movement
        let new_y = self.find_new_y(dy);
        self.player_character.update_y(new_y);

        // Check if midair and set grounded variable if not already set
        let on_ground: bool = self.check_ground();
        if self.player_character.get_grounded() && !on_ground {
            self.player_character.set_state(State::MIDAIR);
        }

        // Set the state of the player when on the ground
        if on_ground {
            if dx != 0 {
                self.player_character.set_state(State::WALK);
            }
            else {
                self.player_character.set_state(State::IDLE);
            }
        }

        // Set the state of the player to midair when no longer wall sliding
        if *self.player_character.get_state() == State::WALLSLIDE {
            let next_to_wall: bool = self.check_wall();
            if !next_to_wall {
                self.player_character.set_state(State::MIDAIR);
            }
        }

        // Check if the player has touched something deadly
        self.check_death();

        // Check if the player has touched the coin
        let coin_found: bool = self.check_coin();
        if coin_found {
            self.main_level.destroy_coin();
            self.found = true;
        }

        // Check which room the player is currently in and set that variable
        self.set_current_room();

        // Reduce the counter for walljump (does nothing if not in a walljump)
        self.player_character.reduce_counter()
    }

    /*
     * Calls the draw functions of the player and level
     */
    pub fn draw(&mut self) {
        self.main_level.draw();
        self.player_character.draw();
    }

    /*
     * Get the player's location (oriented at the top left)
     */
    pub fn get_player_loc(&self) -> Vec2 {
        self.player_character.get_loc()
    }

    /*
     * Get the player's current state
     */
    pub fn get_player_state(&self) -> &State {
        self.player_character.get_state()
    }

    /*
     * Find an updated x coordinate after movement
     */
    pub fn find_new_x(&mut self, dx: i32) -> f32 {
        let wall_list: Option<&Vec<level::Wall>> = self.main_level.get_walls();
        let old_loc: Vec2 = self.player_character.get_loc();
        let mut new_x: f32 = old_loc.x + (dx as f32) * PLAYER_SPEED;
        // Search through all walls in the room and check for collision. Push the player horizontally if needed
        match wall_list {
            Some(walls) => {
                for wall in walls {
                    let wall_loc = wall.get_loc();
                    if self.overlap(vec2(new_x, old_loc.y),
                                vec2(new_x - 1.0 + PLAYER_WIDTH as f32, old_loc.y - 1.0 + PLAYER_HEIGHT as f32),
                                vec2(wall_loc.x, wall_loc.y),
                                vec2(wall_loc.x - 1.0 + WALL_WIDTH as f32, wall_loc.y - 1.0 + WALL_HEIGHT as f32)) {
                        // Push the player, start a wallslide if off the ground
                        if dx > 0 {
                            new_x = wall_loc.x - PLAYER_WIDTH as f32;
                            self.player_character.start_wallslide(dx);
                        }
                        if dx < 0 {
                            new_x = wall_loc.x + WALL_WIDTH as f32;
                            self.player_character.start_wallslide(dx);
                        }
                    }
                }
            },
            _ => ()
        }
        new_x
    }

    /*
     * Find an updated y coordinate after movement
     */
    pub fn find_new_y(&mut self, dy: i32) -> f32 {
        let wall_list: Option<&Vec<level::Wall>> = self.main_level.get_walls();
        let old_loc: Vec2 = self.player_character.get_loc();
        let mut new_y: f32 = old_loc.y + (dy as f32);
        // Search through all walls in the room and check for collision. Push the player vertically if needed
        match wall_list {
            Some(walls) => {
                for wall in walls {
                    let wall_loc = wall.get_loc();
                    if self.overlap(vec2(old_loc.x, new_y),
                                vec2(old_loc.x - 1.0 + PLAYER_WIDTH as f32, new_y - 1.0 + PLAYER_HEIGHT as f32),
                                vec2(wall_loc.x, wall_loc.y),
                                vec2(wall_loc.x - 1.0 + WALL_WIDTH as f32, wall_loc.y - 1.0 + WALL_HEIGHT as f32)) {
                        if dy > 0 {
                            new_y = wall_loc.y - PLAYER_HEIGHT as f32;
                        }
                        if dy < 0 {
                            new_y = wall_loc.y + WALL_HEIGHT as f32;
                        }
                        // Vertical speed should be set to 0 any time a wall is hit vertically 
                        self.player_character.set_vspeed(0);
                    }
                }
            },
            _ => ()
        }
        new_y
    }

    /*
     * Check the ground one pixel lower. Return true if the player is on the ground and false otherwise
     */
    pub fn check_ground(&mut self) -> bool {
        let wall_list: Option<&Vec<level::Wall>> = self.main_level.get_walls();
        let loc: Vec2 = self.player_character.get_loc();
        match wall_list {
            Some(walls) => {
                for wall in walls {
                    let wall_loc = wall.get_loc();
                    // Difference is in the overlap function. Bottom right of the player is extended by 1 pixel to check collision with floor
                    if self.overlap(vec2(loc.x, loc.y),
                                vec2(loc.x - 1.0 + PLAYER_WIDTH as f32, loc.y + PLAYER_HEIGHT as f32),
                                vec2(wall_loc.x, wall_loc.y),
                                vec2(wall_loc.x - 1.0 + WALL_WIDTH as f32, wall_loc.y - 1.0 + WALL_HEIGHT as f32)) {
                        return true;
                    }
                }
            }
            _ => ()
        }
        false
    }

    /*
     * Check for walls one pixel to the left and right. Return turn if the player is next to a wall and false otherwise
     * Used for exiting wallslides when the wall ends
     */
    pub fn check_wall(&mut self) -> bool {
        let wall_list: Option<&Vec<level::Wall>> = self.main_level.get_walls();
        let loc: Vec2 = self.player_character.get_loc();
        match wall_list {
            Some(walls) => {
                for wall in walls {
                    let wall_loc = wall.get_loc();
                    // In the overlap function, make the player 1 pixel larger in each direction
                    if self.overlap(vec2(loc.x - 1.0, loc.y),
                                vec2(loc.x + PLAYER_WIDTH as f32, loc.y - 1.0 + PLAYER_HEIGHT as f32),
                                vec2(wall_loc.x, wall_loc.y),
                                vec2(wall_loc.x - 1.0 + WALL_WIDTH as f32, wall_loc.y - 1.0 + WALL_HEIGHT as f32)) {
                        return true;
                    }
                }
            }
            _ => ()
        }
        false
    }

    // Check if the player is touching a something deadly and kill them if needed
    pub fn check_death(&mut self) {
        // Check for collision with spikes
        let spike_list: Option<&Vec<level::Spike>> = self.main_level.get_spikes();
        let loc: Vec2 = self.player_character.get_loc();
        match spike_list {
            Some(spikes) => {
                for spike in spikes {
                    let spike_loc = spike.get_loc();
                    if self.overlap(vec2(loc.x, loc.y),
                                vec2(loc.x - 1.0 + PLAYER_WIDTH as f32, loc.y - 1.0 + PLAYER_HEIGHT as f32),
                                vec2(spike_loc.x, spike_loc.y),
                                vec2(spike_loc.x - 1.0 + SPIKE_WIDTH as f32, spike_loc.y - 1.0 + SPIKE_HEIGHT as f32)) {
                        self.player_character.start_dying();
                    }
                }
            }
            _ => ()
        }

        // Check for collision with bullets
        let bullet_list: &Vec<level::Bullet> = self.main_level.get_bullets();
        for bullet in bullet_list {
            let bullet_loc = bullet.get_loc();
            if self.overlap(vec2(loc.x, loc.y),
                            vec2(loc.x - 1.0 + PLAYER_WIDTH as f32, loc.y - 1.0 + PLAYER_HEIGHT as f32),
                            vec2(bullet_loc.x, bullet_loc.y),
                            vec2(bullet_loc.x - 1.0 + BULLET_WIDTH as f32, bullet_loc.y - 1.0 + BULLET_HEIGHT as f32)) {
                self.player_character.start_dying();
            }
        }

        // Check for collision with spiky balls
        let spiky_list: &Vec<level::SpikyBall> = self.main_level.get_spiky_balls();
        for spiky in spiky_list {
            let spiky_loc = spiky.get_loc();
            if self.overlap(vec2(loc.x, loc.y),
                            vec2(loc.x - 1.0 + PLAYER_WIDTH as f32, loc.y - 1.0 + PLAYER_HEIGHT as f32),
                            vec2(spiky_loc.x, spiky_loc.y),
                            vec2(spiky_loc.x - 1.0 + SPIKY_WIDTH as f32, spiky_loc.y - 1.0 + SPIKY_HEIGHT as f32)) {
                self.player_character.start_dying();
            }
        }
    }

    // Check if the player is touching a coin
    pub fn check_coin(&mut self) -> bool {
        let coin: &Option<level::Coin> = self.main_level.get_coin();
        let loc: Vec2 = self.player_character.get_loc(); 
        match coin {
            Some(c) => {
                let coin_loc = c.get_loc();
                if self.overlap(vec2(loc.x, loc.y),
                        vec2(loc.x - 1.0 + PLAYER_WIDTH as f32, loc.y - 1.0 + PLAYER_HEIGHT as f32),
                        vec2(coin_loc.x, coin_loc.y),
                        vec2(coin_loc.x - 1.0 + COIN_WIDTH as f32, coin_loc.y - 1.0 + COIN_HEIGHT as f32)) {
                    return true;
                }
            },
            _ => ()
        }
        false
    }

    // Get a vector of the distance between the player and the coin
    pub fn coin_distance(&mut self) -> Option<Vec2> {
        let coin: &Option<level::Coin> = self.main_level.get_coin();
        let loc: Vec2 = self.player_character.get_loc();
        match coin {
            Some(c) => {
                let coin_loc = c.get_loc();
                return Some(vec2(coin_loc.x - loc.x, coin_loc.y - loc.y));
            },
            _ => ()
        }
        None
    }

    // Get the coin location
    pub fn coin_location(&mut self) -> Option<Vec2> {
        let coin: &Option<level::Coin> = self.main_level.get_coin();
        match coin {
            Some(c) => Some(c.get_loc()),
            _ => None
        }
    } 

    /* 
     * Overlap function between two rectangular bounding boxes
     * Compares the top left and bottom right corners of the two rectangles
     */
    pub fn overlap(&self, top_left1: Vec2, bottom_right1: Vec2, top_left2: Vec2, bottom_right2: Vec2) -> bool {
        if top_left1.x > bottom_right2.x || top_left2.x > bottom_right1.x {
            return false;
        }
        if bottom_right1.y < top_left2.y || bottom_right2.y < top_left1.y {
            return false;
        }
        return true;
    }

    /*
     * Check the coordinates of each room to figure out where the player is
     */
    pub fn set_current_room(&mut self) {
        let rooms: &[Option<level::Room>; 32] = self.main_level.get_rooms();
        let loc: Vec2 = self.player_character.get_loc();
        for room in rooms {
            match room {
                Some(rm) => {
                    let rm_tl: Vec2 = rm.get_top_left();
                    let rm_br: Vec2 = rm.get_bottom_right();
                    if loc.x >= rm_tl.x && loc.x <= rm_br.x && loc.y >= rm_tl.y && loc.y <= rm_br.y {
                        self.main_level.set_current_room(rm.get_index() as usize);
                        return;
                    }
                },
                _ => ()
            }
        }
    }
    
    pub fn reset_world(&mut self) {
        self.player_character.return_to_start();
        self.main_level.set_current_room(0);
        self.counter = DEATH_RESET_COUNTER;
        self.main_level.destroy_coin();
        self.found = false;
        self.score = 0;
    }

    // Returns the current score
    pub fn get_score(&self) -> u32 {
        self.score
    }

    // Returns the found variable
    pub fn get_found(&self) -> bool {
        self.found
    }

    // Reset the score to 0
    pub fn reset_score(&mut self) {
        self.score = 0;
    }

}