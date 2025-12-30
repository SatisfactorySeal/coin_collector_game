This project is a 2D platformer game where the player moves through the world and attempts to find coins to bring them back to the main base (which is represented by the starting room). This is a reupload from a game created in late 2023.

Demonstration: https://www.youtube.com/watch?v=8qLSz0IG8RI

# How to Play
Find the coin while avoiding spikes, spiky balls, and bullets from cannons.
Return to the starting room once you do this to increment the score.

#### Controls
Left - move left
Right - move right
Space - jump
R - reset game

#### Other features
Clinging to a wall will reduce the max falling speed significantly. In addition, players can perform a wall jump off of any wall.

### main.rs

Window parameters are set for the game.
Textures for all of the necessary objects are loaded into the game.
The player character and the level are generated here and added to a world object.
A camera object is set up to follow the player.

An infinite loop contains all the updating logic for the game and draws necessary data each frame.
Drawn on the screen are all important features of the game world, and then the GUI is drawn over the top.
The GUI will give the location of the coin in x, y coordinates. Original plan was to use a compass object for this, but the rotation in radians in macroquad is unusual to work out.

### world.rs

The World struct contains a reference to the player and the level and contains important logic for the game state. It holds the score and whether or not a coin exists on the level, and checks for button presses and moves the player accordingly. 
All collisions are handled by the world.rs file in different functions. In retrospect, I would probably choose to just use the collision in macroquad-platformer, but it was an interesting exercise to try to figure out how effective collision detection is done.

### player.rs

The Player struct contains important information about the player. It consists of a state machine with the following states:
IDLE - player is not moving
WALK - player is walking on the ground
MIDAIR - player is midair
WALLSLIDE - player is sliding down a wall
WALLJUMP - player is jumping off a wall, movement back towards the wall is locked for a short time
DYING - plays the dying animation
DEAD - player is dead and the World will reset the game momentarily

It also handles Animation using macroquad's experimental Animation features

### level.rs

This file contains all of the other objects that exist within the game world. They are all in one place to be more easily managed by the World struct.

The level consists of a few different structs that have different purposes.

Rooms are objects that contain lists of walls and spikes. Originally, rooms were created so that only a few rooms would be loaded at any one time to save on resources. The framerate never dipped below 60 fps on my computer, so I'm not sure whether or not this was necessary.

Walls are the main obstacle in the game. They make up the floor and walls and cannot be collided with or moved. They are loaded into the room through txt files.

Spikes are small objects that are placed in the world that cause death when the player touches them. They have no other functionality.

Cannons are objects that do not hurt the player, but they do spawn bullets when the player is within 2000 pixels. These bullets are given a lifetime based on the cannon they are fired of and cleared up when they are behind a wall. This makes it so no collision testing needs to be done between bullets and walls.

Bullets are objects that move in a straight line, killing the player on collision and getting destroyed when an internal counter reaches 0.

SpikyBalls are objects that kill the player on collision and move back and forth with a given speed and starting location.

Coins are the main goal of the game. When a coin is collected and brought back, the player gets a point.

Coins are spawned through a function in the Level struct, spawn_coin(), if the Level struct's current_coin is None and the player is in the starting room.

### camera.rs

The Camera struct sets up a simple macroquad Camera2D object that follows the player around. It is important to use this camera for drawing each frame, but the default camera is used to draw GUI information instead of the Camera struct.