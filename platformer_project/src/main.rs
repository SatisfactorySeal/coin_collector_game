use macroquad::prelude::*;

pub mod player;
pub mod camera;
pub mod level;
pub mod world;
pub mod compass;

const DEFAULT_SCREEN_WIDTH: f32 = 1280.;
const DEFAULT_SCREEN_HEIGHT: f32 = 720.;
const PLAYER_START_X: f32 = 400.;
const PLAYER_START_Y: f32 = 560.;

// Set the default information for the game window with 1280x720 resolution
fn window_conf() -> Conf {
    Conf {
        window_title: "2D Platformer".to_owned(),
        window_width: DEFAULT_SCREEN_WIDTH as i32,
        window_height: DEFAULT_SCREEN_HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Load necessary textures
    let player_texture: Texture2D = load_texture("res/player_walk.png").await.unwrap();
    let wall_texture: Texture2D = load_texture("res/wall_tile.png").await.unwrap();
    let spike_texture: Texture2D = load_texture("res/spike.png").await.unwrap();
    let cannon_texture: Texture2D = load_texture("res/cannon.png").await.unwrap();
    let bullet_texture: Texture2D = load_texture("res/bullet.png").await.unwrap();
    let spiky_texture: Texture2D = load_texture("res/spiky_ball.png").await.unwrap();
    let coin_texture: Texture2D = load_texture("res/coin.png").await.unwrap();
    // let compass_texture: Texture2D = load_texture("res/compass.png").await.unwrap();

    // Set up the player and the level
    let mut player_character = player::Player::new(PLAYER_START_X, PLAYER_START_Y, player_texture);
    let mut main_level: level::Level = level::Level::new(0, wall_texture, spike_texture, cannon_texture, bullet_texture, spiky_texture, coin_texture);
    main_level.generate_level();

    // Create the world that controls player and level interaction logic 
    let mut main_world: world::World = world::World::new(&mut player_character, &mut main_level);

    // Set up camera and attaching it to the player location
    let mut player_loc = main_world.get_player_loc();
    let mut camera = camera::Camera::new(player_loc, vec2(DEFAULT_SCREEN_WIDTH, DEFAULT_SCREEN_HEIGHT));

    // Set up the compass that points the player to their goal
    // let compass = compass::Compass::new(compass_texture);

    // Loop for each frame
    loop {
        clear_background(LIGHTGRAY);

        // Update the world
        main_world.update();
        player_loc = main_world.get_player_loc();
        camera.update(player_loc);
        set_camera(camera.get_camera_ref());
        main_world.draw();

        // Change to default camera for drawing GUI information
        set_default_camera();
        draw_rectangle(15., 12., 200., 70., RED);
        draw_text(&(format!("Score: {}", main_world.get_score())), 20.0, 50.0, 50.0, YELLOW);
        draw_text(&(format!("FPS: {}", get_fps())), 20.0, 70.0, 30.0, WHITE);

        draw_rectangle(screen_width()-215., 12., 200., 70., RED);
        let mut msg: String = String::from("Find coin!");
        if main_world.get_found() {
            msg = String::from("Get to base!");
        }
        draw_text(&msg, screen_width()-210., 50.0, 35.0, YELLOW);
        let coin_loc = main_world.coin_location();
        match coin_loc {
            Some(c) => draw_text(&(format!("{}, {}", c.x, c.y)), screen_width()-210., 70.0, 30.0, WHITE),
            None => ()
        }
        
/*        
        let dir = main_world.coin_distance();

        match dir {
            Some(d) => compass.draw(d),
            _ => ()
        }
*/
        next_frame().await
    }
}