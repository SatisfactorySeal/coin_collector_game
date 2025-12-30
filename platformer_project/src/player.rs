use macroquad::prelude::*;
use macroquad::math::Vec2;
use macroquad::experimental::animation::*;

pub const PLAYER_SPEED: f32 = 6.0;
pub const TILE_WIDTH: u32 = 40;
pub const TILE_HEIGHT: u32 = 80;
const JUMP_SPEED: i32 = -20;
const TERMINAL_VELOCITY: i32 = 30;
const WALLSLIDE_SPEED: i32 = 10;
const FRAMES_TO_COUNT: u8 = 20;
const PLAYER_START_X: f32 = 400.;
const PLAYER_START_Y: f32 = 560.;

/*
 * A struct that represents the player.
 * Contains the location of the player, the player's texture, an AnimatedSprite,
 * a boolean that represents whether or not they were flipped, the vertical speed,
 * and the State
 */
pub struct Player {
    loc: Vec2,
    tex: Texture2D,
    spr: AnimatedSprite,
    flip: bool,
    vspeed: i32,
    state: State,
    counter: u8
}

/*
 * enum for the State
 * IDLE - player not moving
 * WALK - player walking on the ground
 * MIDAIR - player falling
 * WALLSLIDE - player sliding down a wall
 * WALLJUMP - player coming out of a wall jump
 * DYING - player is dying (animation)
 * DEAD - player is dead
 */
#[derive(PartialEq)]
#[derive(Debug)]
pub enum State {
    IDLE,
    WALK,
    MIDAIR,
    WALLSLIDE,
    WALLJUMP,
    DYING,
    DEAD
}

impl Player {
    /*
     * Constructor for the Player struct. Sets up the AnimatedSprite
     */    
    pub fn new(xloc: f32, yloc: f32, texture: Texture2D) -> Player {
        let sprite = AnimatedSprite::new(
            TILE_WIDTH,
            TILE_HEIGHT,
            // set up the 4 basic player animations for idling, walking, wallsliding, and walljumping
            &[
                Animation {
                    name: String::from("idle"),
                    row: 0,
                    frames: 1,
                    fps: 1,
                },
                Animation {
                    name: String::from("run"),
                    row: 0,
                    frames: 4,
                    fps: 8,
                },
                Animation {
                    name: String::from("wallslide"),
                    row: 1,
                    frames: 1,
                    fps: 1,
                },
                Animation {
                    name: String::from("walljump"),
                    row: 2,
                    frames: 1,
                    fps: 1,
                },
                Animation {
                    name: String::from("dying"),
                    row: 3,
                    frames: 4,
                    fps: 4,
                },
                Animation {
                    name: String::from("dead"),
                    row: 4,
                    frames: 1,
                    fps: 1,
                }
            ],
            true,
        );
        Player {loc: Vec2 {x: xloc, y: yloc},
                tex: texture,
                spr: sprite,
                flip: false,
                vspeed: 0,
                state: State::IDLE,
                counter: 0}
    }

    /*
     * Update the x coordinate after collision checking in world.rs
     * Updates the animation and the flip bool when not in a wallslide
     */
    pub fn update_x(&mut self, new_x_loc: f32, dir: i32) {
        match dir {
            -1 => {
                if self.spr.current_animation() != 1 && self.state != State::WALLSLIDE {
                    self.update_animation(1);
                }
                self.set_flip(true);
            },
            1  => {
                if self.spr.current_animation() != 1 && self.state != State::WALLSLIDE {
                    self.update_animation(1);
                }
                self.set_flip(false);
            },
            _  => {
                if self.state != State::WALLSLIDE {
                    self.update_animation(0);
                }
            }
        };
        self.loc.x = new_x_loc;
    }

    /*
     * Update the y coordinate after collision checking in world.rs
     * Updates the animation to idle if midair
     * State updates occur in world.rs
     */
    pub fn update_y(&mut self, new_y_loc: f32) {
        self.loc.y = new_y_loc;
        if self.state == State::MIDAIR {
            self.update_animation(0);
        }
    }

    /*
     * Update the animation to the parameter
     * 0: idle
     * 1: run
     * 2: wallslide
     * 3: walljump
     * 4: dying
     * 5: dead
     */
    pub fn update_animation(&mut self, animation: usize) {
        if animation <= 5 {
            self.spr.set_animation(animation);
            self.spr.set_frame(0);
        }
    }

    /*
     * Draw the player sprite to its location
     */
    pub fn draw(&mut self) {
        draw_texture_ex(&self.tex, self.loc.x, self.loc.y, WHITE,
                        DrawTextureParams {
                            source: Some(self.spr.frame().source_rect),
                            dest_size: Some(self.spr.frame().dest_size),
                            flip_x: self.flip,
                            ..Default::default()
                        });
        // Update the sprite to the next frame
        self.spr.update();
    }

    // Get the location (oriented at top left corner)
    pub fn get_loc(&self) -> Vec2 {
        self.loc
    }

    // Get the vertical speed of the player
    pub fn get_vspeed(&self) -> i32 {
        self.vspeed
    }

    /*
     * Set the vspeed to the speed parameter
     * Don't allow the speed to exceed the terminal velocity (depends on context)
     */ 
    pub fn set_vspeed(&mut self, speed: i32) {
        self.vspeed = speed;
        let mut max_velocity = TERMINAL_VELOCITY;
        if self.state == State::WALLSLIDE {
            max_velocity = WALLSLIDE_SPEED;
        }
        if self.vspeed > max_velocity {
            self.vspeed = max_velocity;
        }
    }

    // Get the state of the player
    pub fn get_state(&self) -> &State {
        &self.state
    }

    // Return a bool that checks if the player is on the ground
    pub fn get_grounded(&self) -> bool {
        self.state == State::WALK || self.state == State::IDLE
    }

    // Return a bool that checks if the player sprite is currently flipped
    pub fn get_flip(&self) -> bool {
        self.flip
    }

    // Set the state to _state
    pub fn set_state(&mut self, _state: State) {
        self.state = _state;
    }

    /*
     * Execute a jump from either on the ground or a walljump from a wallslide
     */
    pub fn jump(&mut self) {
        if (self.state == State::IDLE || self.state == State::WALK) && self.vspeed == 0 {
            self.state = State::MIDAIR;
            self.vspeed = JUMP_SPEED;
        }
        if self.state == State::WALLSLIDE {
            self.set_flip(!self.flip);
            self.vspeed = JUMP_SPEED;
            self.state = State::WALLJUMP;
            self.counter = FRAMES_TO_COUNT;
            self.update_animation(3);
        }
    }

    /*
     * If not on the ground and moving into a wall, enter a wallslide
     */
    pub fn start_wallslide(&mut self, dx: i32) {
        if !self.get_grounded() {
            self.state = State::WALLSLIDE;
            if dx < 0 {
                self.set_flip(false);
            }
            else {
                self.set_flip(true);
            }
            self.update_animation(2);
        }
    }

    // Start the death cycle
    pub fn start_dying(&mut self) {
        self.state = State::DYING;
        self.update_animation(4);
    }

    // Kill the player
    pub fn start_dead(&mut self) {
        self.state = State::DEAD;
        self.update_animation(5);
    }

    // Get the counter variable
    pub fn get_counter(&mut self) -> u8 {
        self.counter
    }

    /*
     * Sets the flip variable
     * Frozen during a walljump
     */
    pub fn set_flip(&mut self, _flip: bool) {
        if self.counter == 0 {
            self.flip = _flip;
        }
    }

    // Variable to indicate if the player has died
    pub fn get_dead(&self) -> bool {
        self.state == State::DEAD || self.state == State::DYING
    }

    /*
     * Reduce the counter if its bigger than 0
     * Used to lock movement during a walljump
     */
    pub fn reduce_counter(&mut self) {
        if self.counter > 0 {
            self.counter -= 1;
            if self.counter == 0 {
                self.state = State::MIDAIR;
            }
        }
    }

    /*
     * Returns the player to the starting location
     */
    pub fn return_to_start(&mut self) {
        self.state = State::IDLE;
        self.loc.x = PLAYER_START_X;
        self.loc.y = PLAYER_START_Y;
        self.flip = false;
        self.vspeed = 0;
        self.counter = 0;
    }

}