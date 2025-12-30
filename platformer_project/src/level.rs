use std::fs::File;
use std::io::{BufRead, BufReader};
use ::rand::{thread_rng, Rng};

use macroquad::prelude::*;
use macroquad::math::Vec2;

pub const TILE_WIDTH: u32 = 80;
pub const TILE_HEIGHT: u32 = 80;
pub const SPIKE_WIDTH: u32 = 20;
pub const SPIKE_HEIGHT: u32 = 20;
const BULLET_SPEED: f32 = 5.;
const CANNON_WIDTH: u32 = 40;
const CANNON_HEIGHT: u32 = 40;
pub const BULLET_WIDTH: u32 = 10;
pub const BULLET_HEIGHT: u32 = 10;
pub const SPIKY_WIDTH: u32 = 40;
pub const SPIKY_HEIGHT: u32 = 40;
pub const COIN_WIDTH: u32 = 32;
pub const COIN_HEIGHT: u32 = 32;

/*
 * A struct that represents the level.
 * Contains an option for 32 different rooms for loading and a texture for the walls
 */
pub struct Level {
    rooms: [Option<Room>; 32],
    current_room: usize,
    wall_tex: Texture2D,
    spike_tex: Texture2D,
    cannon_tex: Texture2D,
    bullet_tex: Texture2D,
    spiky_tex: Texture2D,
    coin_tex: Texture2D,
    cannons: Vec<Cannon>,
    bullets: Vec<Bullet>,
    spiky_balls: Vec<SpikyBall>,
    current_coin: Option<Coin>
}

impl Level {
    /*
     * Construct for the level class. It only sets up the level. Generating rooms comes elsewhere
     */
    pub fn new(start_room: usize, wall_texture: Texture2D, spike_texture: Texture2D, cannon_texture: Texture2D, bullet_texture: Texture2D, spiky_texture: Texture2D, coin_texture: Texture2D) -> Level {
        let empty_rooms: [Option<Room>; 32] = Default::default();
        let mut empty_cannons: Vec<Cannon> = Vec::new();
        let empty_bullets: Vec<Bullet> = Vec::new();
        let mut empty_spiky_balls: Vec<SpikyBall> = Vec::new();
        
        // Add cannons. There are only a few throughout the level so it doesn't need to be done by loading files
        empty_cannons.push(Cannon::new(vec2(500., 2360.), 0, 60, 100));
        empty_cannons.push(Cannon::new(vec2(3000., 2180.), 1, 100, 235));
        empty_cannons.push(Cannon::new(vec2(2560., -60.), 3, 120, 100));
        empty_cannons.push(Cannon::new(vec2(3080., -300.), 1, 60, 100));
        empty_cannons.push(Cannon::new(vec2(3940., 80.), 2, 15, 100));
        empty_cannons.push(Cannon::new(vec2(-2300., -240.), 2, 60, 60));
        empty_cannons.push(Cannon::new(vec2(-2220., -240.), 2, 60, 60));
        empty_cannons.push(Cannon::new(vec2(-2140., -240.), 2, 60, 60));
        empty_cannons.push(Cannon::new(vec2(-1820., -240.), 2, 60, 60));
        empty_cannons.push(Cannon::new(vec2(-1740., -240.), 2, 60, 60));
        empty_cannons.push(Cannon::new(vec2(-1420., -240.), 2, 60, 60));

        // Add spiky balls. There are only a few throughout the level so it doesn't need to be done by loading files
        empty_spiky_balls.push(SpikyBall::new(vec2(2020., 2260.), 0., -4., 100));
        empty_spiky_balls.push(SpikyBall::new(vec2(2340., 1860.), 0., 4., 100));
        empty_spiky_balls.push(SpikyBall::new(vec2(2660., 2260.), 0., -4., 100));
        empty_spiky_balls.push(SpikyBall::new(vec2(5380., -660.), -16., 0., 115));
        empty_spiky_balls.push(SpikyBall::new(vec2(5380., -620.), -16., 0., 115));


        Level {rooms: empty_rooms, 
               current_room: start_room, 
               wall_tex: wall_texture, 
               spike_tex: spike_texture, 
               cannon_tex: cannon_texture, 
               bullet_tex: bullet_texture, 
               spiky_tex: spiky_texture,
               coin_tex: coin_texture,
               cannons: empty_cannons,
               bullets: empty_bullets,
               spiky_balls: empty_spiky_balls,
               current_coin: None}
    }

    /*
     * Generates a Room for each room that is in the game.
     * These rooms are semi-hard coded for simplicity.
     * Future implementations would want to create these from another resource
     */
    pub fn generate_level(&mut self) {
        // Starting room
        let mut adj0: Vec<usize> = Vec::new();
        adj0.push(0);
        adj0.push(1);
        adj0.push(10);
        self.rooms[0] = Some(Room::new(0, vec2(0., 0.), vec2(1280., 720.), adj0));
        // Big drop
        let mut adj1: Vec<usize> = Vec::new();
        adj1.push(1);
        adj1.push(0);
        adj1.push(2);
        adj1.push(3);
        self.rooms[1] = Some(Room::new(1, vec2(1200., 400.), vec2(560., 1920.), adj1));
        // Left side entrance
        let mut adj2: Vec<usize> = Vec::new();
        adj2.push(2);
        adj2.push(1);
        adj2.push(3);
        adj2.push(7);
        self.rooms[2] = Some(Room::new(2, vec2(-640., 1840.), vec2(1840., 640.), adj2));
        // Right side entrance
        let mut adj3: Vec<usize> = Vec::new();
        adj3.push(3);
        adj3.push(1);
        adj3.push(2);
        adj3.push(4);
        adj3.push(5);
        self.rooms[3] = Some(Room::new(3, vec2(1760., 1760.), vec2(1360., 640.), adj3));
        // Right upwards path
        let mut adj4: Vec<usize> = Vec::new();
        adj4.push(4);
        adj4.push(3);
        adj4.push(5);
        adj4.push(6);
        adj4.push(10);
        self.rooms[4] = Some(Room::new(4, vec2(2480., -880.), vec2(800., 2640.), adj4));
        // Spike drop room 
        let mut adj5: Vec<usize> = Vec::new();
        adj5.push(5);
        adj5.push(3);
        adj5.push(4);
        adj5.push(6);
        self.rooms[5] = Some(Room::new(5, vec2(3280., -320.), vec2(1280., 2560.), adj5));
        // Fast spiky ball room
        let mut adj6: Vec<usize> = Vec::new();
        adj6.push(6);
        adj6.push(5);
        adj6.push(4);
        adj6.push(10);
        self.rooms[6] = Some(Room::new(6, vec2(3280., -1200.), vec2(2320., 720.), adj6));
        // Left upwards path
        let mut adj7: Vec<usize> = Vec::new();
        adj7.push(7);
        adj7.push(2);
        adj7.push(8);
        adj7.push(9);
        adj7.push(10);
        self.rooms[7] = Some(Room::new(7, vec2(-1120., -800.), vec2(800., 2640.), adj7));
        // Cannon room
        let mut adj8: Vec<usize> = Vec::new();
        adj8.push(8);
        adj8.push(7);
        adj8.push(9);
        adj8.push(10);
        self.rooms[8] = Some(Room::new(8, vec2(-2560., -320.), vec2(1440., 480.), adj8));
        // Spike box room
        let mut adj9: Vec<usize> = Vec::new();
        adj9.push(9);
        adj9.push(7);
        adj9.push(8);
        adj9.push(10);
        self.rooms[9] = Some(Room::new(9, vec2(-2880., -1200.), vec2(1760., 800.), adj9));
        // Return home room
        let mut adj10: Vec<usize> = Vec::new();
        adj10.push(10);
        adj10.push(0);
        adj10.push(4);
        adj10.push(6);
        adj10.push(7);
        adj10.push(8);
        adj10.push(9);
        self.rooms[10] = Some(Room::new(10, vec2(-320., -880.), vec2(2800., 880.), adj10));
        

    }

    /*
     * Draw the current room and all rooms that are adjacent to it.
     * Not drawing all rooms saves on resources since it must be done every frame.
     * Rooms are adjacent to themselves for easier drawing
     */
    pub fn draw(&self) {
        // Draw bullets
        for bullet in &self.bullets {
            bullet.draw(&self.bullet_tex);
        }

        // Draw spiky balls
        for spiky in &self.spiky_balls {
            spiky.draw(&self.spiky_tex);
        }

        // Draw walls and spikes
        let current_room: &Option<Room> = &self.rooms[self.current_room];
        match current_room {
            Some(rm) => {
                let adj_rooms: &Vec<usize> = rm.get_adj();
                for index in adj_rooms {
                    let rm_to_draw: &Option<Room> = &self.rooms[*index];
                    match rm_to_draw {
                        Some(room) => room.draw(&self.wall_tex, &self.spike_tex),
                        _ => ()
                    }
                }
            }
            _ => (),
        }
        // Draw cannons
        for cannon in &self.cannons {
            cannon.draw(&self.cannon_tex);
        }
        // Draw coin
        match &self.current_coin {
            Some(coin) => coin.draw(&self.coin_tex),
            _ => ()
        }
    }

    // Returns an option to a reference to a vector of walls that are in the current room
    pub fn get_walls(&self) -> Option<&Vec<Wall>> {
        let room_data = &self.rooms[self.current_room];
        match room_data {
            Some(rm) => Some(rm.walls_ref()),
            _ => None
        }
    }

    // Returns an option to a reference to a vector of spikes that are in the current room
    pub fn get_spikes(&self) -> Option<&Vec<Spike>> {
        let room_data = &self.rooms[self.current_room];
        match room_data {
            Some(rm) => Some(rm.spikes_ref()),
            _ => None
        }
    }

    // Returns a reference to all bullets in the level
    pub fn get_bullets(&self) -> &Vec<Bullet> {
        &self.bullets
    }

    // Returns a reference to all spiky balls in the level
    pub fn get_spiky_balls(&self) -> &Vec<SpikyBall> {
        &self.spiky_balls
    }

    // Updates all the cannons in the level
    pub fn update_cannons(&mut self, loc: Vec2) {
        for cannon in &mut self.cannons {
            if loc.distance(cannon.loc) < 2000. {
                let new_bullet: Option<Bullet> = cannon.update_counter();
                match new_bullet {
                    Some(bullet) => self.bullets.push(bullet),
                    _ => ()
                }
            }
        }
    }

    // Updates all the bullets in the level
    pub fn update_bullets(&mut self) {
        for bullet in &mut self.bullets {
            bullet.update();
        }
        // delete any bullets out of life
        self.bullets.retain(|x| x.get_lifetime() > 0);
    }

    // Updates all spiky balls in the level
    pub fn update_spiky_balls(&mut self) {
        for spiky in &mut self.spiky_balls {
            spiky.update();
        }
    }

    // Function to spawn a coin in the level. Only called in room 0
    pub fn spawn_coin(&mut self) {
        if self.current_room != 0 {
            return;
        }
        match self.current_coin {
            None => {
                let coin_locations: [Vec2; 4] = [vec2(-2776., -1096.),
                                                 vec2(-2416., -16.),
                                                 vec2(4144., 1984.),
                                                 vec2(5376., -1104.)];
                let choice = thread_rng().gen_range(0..=3);
                self.current_coin = Some(Coin::new(coin_locations[choice]));
            }
            _ => ()
        }
    }

    // Function to destroy the coin
    pub fn destroy_coin(&mut self) {
        self.current_coin = None;
    }

    // Returns a reference to the array of rooms
    pub fn get_rooms(&self) -> &[Option<Room>; 32] {
        &self.rooms
    }

    // Returns a reference to the coin if it exists
    pub fn get_coin(&self) -> &Option<Coin> {
        &self.current_coin
    }

    // Get the current room
    pub fn get_current_room(&self) -> usize {
        self.current_room
    }

    // Set the current room
    pub fn set_current_room(&mut self, room: usize) {
        self.current_room = room;
    }

}

/*
 * A struct that represents a room.
 * A room has an index, a location, a size, a vector of walls, and a vector of adjacent rooms (indicated by their indices)
 */
pub struct Room {
    index: u32,
    loc: Vec2,
    size: Vec2,
    walls: Vec<Wall>,
    spikes: Vec<Spike>,
    adj: Vec<usize>,
}

impl Room {
    /*
     * Constructor for the Room struct
     * The constructor calls generate_walls to generate the walls in the struct with an appropriate filename
     */
    pub fn new(ind: u32, location: Vec2, room_size: Vec2, adjacent: Vec<usize>) -> Room {
        let empty_walls: Vec<Wall> = Vec::new();
        let empty_spikes: Vec<Spike> = Vec::new();

        let mut new_room = Room {index: ind,
                                       loc: location,
                                       size: room_size,
                                       walls: empty_walls,
                                       spikes: empty_spikes,
                                       adj: adjacent};

        // Load walls and spikes from text files
        let filename: &str = &("res/room".to_owned() + ind.to_string().as_str() + "walls.txt");
        let info: Result<(), std::io::Error> = new_room.generate_walls(filename);
        match info {
            Ok(_rm) => (),
            _ => ()
        }

        let filename: &str = &("res/room".to_owned() + ind.to_string().as_str() + "spikes.txt");
        let info: Result<(), std::io::Error> = new_room.generate_spikes(filename);
        match info {
            Ok(_rm) => (),
            _ => ()
        }
        new_room
    }

    /*
     * Function to read a file and generate walls from it
     * This function is messy with a lot of if let statements but works for now
     */
    pub fn generate_walls(&mut self, filename: &str) -> Result<(), std::io::Error> {
        let data: File = File::open(filename)?;
        
        let br: BufReader<File> = BufReader::new(data);
        for line in br.lines() {
            if let Ok(line_contents) = line {
                let mut split_line = line_contents.split(' ');
                if let Some(x) = split_line.next() {
                    if let Some(y) = split_line.next() {
                        if let Some(z) = split_line.next() {
                            if let Ok(xco) = x.parse::<i32>() {
                                if let Ok(yco) = y.parse::<i32>() {
                                    if let Ok(spr) = z.parse::<i32>() {
                                        self.walls.push(Wall::new(vec2(xco as f32 + self.loc.x, yco as f32 + self.loc.y), spr as u32));
                                    }
                                }
                            }
                        }
                    }
                } 
            }
        }
        Ok(())
    }

    /*
     * Function to read a file and generate spikes from it
     * This function is messy with a lot of if let statements but works for now
     */
    pub fn generate_spikes(&mut self, filename: &str) -> Result<(), std::io::Error> {
        let data: File = File::open(filename)?;
        
        let br: BufReader<File> = BufReader::new(data);
        for line in br.lines() {
            if let Ok(line_contents) = line {
                let mut split_line = line_contents.split(' ');
                if let Some(x) = split_line.next() {
                    if let Some(y) = split_line.next() {
                        if let Some(z) = split_line.next() {
                            if let Ok(xco) = x.parse::<i32>() {
                                if let Ok(yco) = y.parse::<i32>() {
                                    if let Ok(spr) = z.parse::<i32>() {
                                        self.spikes.push(Spike::new(vec2(xco as f32 + self.loc.x, yco as f32 + self.loc.y), spr as u32));
                                    }
                                }
                            }
                        }
                    }
                } 
            }
        }
        Ok(())
    }

    // Draw each wall and spike in the room
    pub fn draw(&self, wall_tex: &Texture2D, spike_tex: &Texture2D) {
        for wall in &self.walls {
            wall.draw(wall_tex);
        }
        for spike in &self.spikes {
            spike.draw(spike_tex);
        }
    }

    // Returns a reference to the vector of walls
    pub fn walls_ref(&self) -> &Vec<Wall> {
        &self.walls
    }

    // Returns a reference to the vector of spikes
    pub fn spikes_ref(&self) -> &Vec<Spike> {
        &self.spikes
    }

    // Returns the size of the room
    pub fn get_size(&self) -> Vec2 {
        self.size
    }

    // Returns a vec2 giving the top left corner of the room
    pub fn get_top_left(&self) -> Vec2 {
        self.loc
    }

    // Returns a vec2 giving the bottom right corner of the room
    pub fn get_bottom_right(&self) -> Vec2 {
        vec2(self.loc.x + self.size.x, self.loc.y + self.size.y)
    }

    // Returns the index of the room
    pub fn get_index(&self) -> u32 {
        self.index
    }

    // Returns a reference to the vector of adjacent room indices
    pub fn get_adj(&self) -> &Vec<usize> {
        &self.adj
    }

}

/*
 * A struct that represents a wall.
 * Walls have a location (relative to their room top left corner) and a sprite index
 */
pub struct Wall {
    loc: Vec2,
    spr_index: u32,
}

impl Wall {
    /*
     * Constructor for the wall struct
     * Checks that index is between 0 and 16 since there are only 17 sprites on the sheet
     */
    pub fn new(location: Vec2, mut index: u32) -> Wall {
        if index > 16 {
            index = 0;
        }
        Wall {loc: location, spr_index: index}
    }

    /*
     * Draws a wall in the correct location with the correct sprite
     */
    pub fn draw(&self, tex: &Texture2D) {
        let x_index: u32 = self.spr_index % 4;
        let y_index: u32 = self.spr_index / 4;
        draw_texture_ex(tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new((x_index * TILE_WIDTH) as f32, (y_index * TILE_HEIGHT) as f32, TILE_WIDTH as f32, TILE_HEIGHT as f32)),
                ..Default::default()
            });
    }

    // Returns the location of the wall
    pub fn get_loc(&self) -> Vec2 {
        self.loc
    }
}

/*
 * A struct that represents a spike.
 * Spikes have a location (relative to their room top left corner) and a sprite index
 */
pub struct Spike {
    loc: Vec2,
    spr_index: u32,
}

impl Spike {
    // Constructor for the spike struct
    pub fn new(location: Vec2, mut spr: u32) -> Spike {
        if spr > 3 {
            spr = 0;
        }
        Spike {loc: location, spr_index: spr}
    }

    /*
     * Draws a spike in the correct location with the correct rotation
     */
    pub fn draw(&self, tex: &Texture2D) {
        draw_texture_ex(tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new((SPIKE_WIDTH * self.spr_index) as f32, 0., SPIKE_WIDTH as f32, SPIKE_HEIGHT as f32)),
                ..Default::default()
            });
    }

    // Returns the location of the spike
    pub fn get_loc(&self) -> Vec2 {
        self.loc
    }
}

/*
 * A struct that represents a cannon
 * Contains the location of the cannon, the fire rate, bullet speed, sprite index, and a counter to track the next fire time
 */
pub struct Cannon {
    loc: Vec2,
    fire_rate: u32,
    bullet_x_speed: f32,
    bullet_y_speed: f32,
    spr_index: u32,
    fire_counter: u32,
    life: u32
}

impl Cannon {
    /*
     * Constructor for the Cannon struct
     */    
    pub fn new(location: Vec2, mut spr: u32, fire: u32, lifetime: u32) -> Cannon {
        if spr > 3 {
            spr = 0;
        }
        let mut x: f32 = 0.;
        let mut y: f32 = 0.;
        match spr {
            0 => y = -BULLET_SPEED,
            1 => x = -BULLET_SPEED,
            2 => y = BULLET_SPEED,
            3 => x = BULLET_SPEED,
            _ => ()
        }
        Cannon {loc: location, fire_rate: fire, bullet_x_speed: x, bullet_y_speed: y, spr_index: spr, fire_counter: 0, life: lifetime}
    }

    /*
     * Draws a cannon in the correct location with the correct rotation
     */
    pub fn draw(&self, tex: &Texture2D) {
        draw_texture_ex(tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new((CANNON_WIDTH * self.spr_index) as f32, 0., CANNON_WIDTH as f32, CANNON_HEIGHT as f32)),
                ..Default::default()
            });
    }

    // Updates the counter and fires the cannon when it goes off
    pub fn update_counter(&mut self) -> Option<Bullet> {
        self.fire_counter += 1;
        match self.fire_counter {
            _ if self.fire_counter > self.fire_rate => {
                self.fire_counter = 0;
                Some(Bullet::new(vec2(self.loc.x + CANNON_WIDTH as f32 / 2. - BULLET_WIDTH as f32 / 2., self.loc.y + CANNON_HEIGHT as f32 / 2. - BULLET_HEIGHT as f32 / 2.), 
                                 self.bullet_x_speed,
                                 self.bullet_y_speed,
                                 self.life))
            },
            _ => None
        }
    }
}

/*
 * A struct that represents a bullet
 * Contains the location of the bullet, the x speed, and the y speed
 */
 pub struct Bullet {
    loc: Vec2,
    x_speed: f32,
    y_speed: f32,
    lifetime: u32
}

impl Bullet {
    /*
     * Constructor for the Bullet struct
     */    
    pub fn new(location: Vec2, x: f32, y: f32, life: u32) -> Bullet {
        Bullet {loc: location, x_speed: x, y_speed: y, lifetime: life}
    }

    /*
     * Draws a bullet in the correct location
     */
    pub fn draw(&self, tex: &Texture2D) {
        draw_texture_ex(tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new(0., 0., BULLET_WIDTH as f32, BULLET_HEIGHT as f32)),
                ..Default::default()
            });
    }    

    /*
     * Update location and lifetime counter
     */
    pub fn update(&mut self) {
        self.loc.x += self.x_speed;
        self.loc.y += self.y_speed;
        self.lifetime -= 1;
    }

    // Returns the location of the bullet
    pub fn get_loc(&self) -> Vec2 {
        self.loc
    }

    // Returns the remaining lifetime of the bullet
    pub fn get_lifetime(&self) -> u32 {
        self.lifetime
    }

}

/*
 * A struct that represents a spiky ball
 * Contains the location of the spiky ball, the x speed, the y speed, and the time until switching directions
 */
pub struct SpikyBall {
    loc: Vec2,
    x_speed: f32,
    y_speed: f32,
    switch_time: u32,
    counter: u32,
}

impl SpikyBall {
    /*
     * Constructor for the Spiky Ball struct
     */    
    pub fn new(location: Vec2, x: f32, y: f32, switch: u32) -> SpikyBall {
        SpikyBall {loc: location, x_speed: x, y_speed: y, switch_time: switch, counter: 0}
    }

    /*
     * Draws a spiky ball in the correct location
     */
    pub fn draw(&self, tex: &Texture2D) {
        draw_texture_ex(tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new(0., 0., SPIKY_WIDTH as f32, SPIKY_HEIGHT as f32)),
                ..Default::default()
            });
    }
    
    /*
     * Update location and switch time counter
     */
    pub fn update(&mut self) {
        self.loc.x += self.x_speed;
        self.loc.y += self.y_speed;
        self.counter += 1;

        if self.counter > self.switch_time {
            self.x_speed *= -1.;
            self.y_speed *= -1.;
            self.counter = 0;
        }
    }

    // Returns the location of the spiky ball
    pub fn get_loc(&self) -> Vec2 {
        self.loc
    }

}

/*
 * A struct that represents a coin
 * Contains the location of the coin and a draw function
 */
pub struct Coin {
    loc: Vec2
}

impl Coin {
    /*
     * Constructor for the Spiky Ball struct
     */    
    pub fn new(location: Vec2) -> Coin {
        Coin {loc: location}
    }
    /*
     * Draws a coin in the correct location
     */
    pub fn draw(&self, tex: &Texture2D) {
        draw_texture_ex(tex, self.loc.x, self.loc.y, WHITE,
            DrawTextureParams {
                source: Some(Rect::new(0., 0., COIN_WIDTH as f32, COIN_HEIGHT as f32)),
                ..Default::default()
            });
    }

    // Returns the location of the coin
    pub fn get_loc(&self) -> Vec2 {
        self.loc
    }   
}