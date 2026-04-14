use macroquad::prelude::*;


fn window_conf() -> Conf{
    Conf {
        window_title: "Solar System".to_string(),
        window_width: 1200,
        window_height: 800,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    

    let planet_data = [
        (700.0, 600.0, 0.2, 0.0, 15.0, 100.0, BLUE),
        (260.0, 200.0, 0.0, 0.2, 15.0, 60.0, RED),
        (600.0, 250.0, -0.3, 0.0,  8.0, 25.0, GREEN),
        (400.0, 550.0,  0.2, 0.0, 14.0, 35.0, ORANGE),
        (750.0, 400.0, 0.0,  0.6,  6.0, 20.0, PURPLE),
        (250.0, 400.0, 0.0, -0.3, 20.0, 50.0, PINK),
        (620.0, 550.0, -0.2, 0.3, 11.0, 30.0, SKYBLUE),
        (380.0, 220.0,  0.3,-0.2,  7.0, 20.0, LIME),
        (670.0, 300.0, -0.1, 0.4, 15.0, 40.0, GOLD),
        (330.0, 500.0,  0.2,-0.3,  9.0, 25.0, VIOLET),
        (560.0, 600.0, -0.3, 0.1, 12.0, 35.0, BEIGE),
        (440.0, 180.0,  0.1,-0.2, 16.0, 45.0, MAGENTA),
        (710.0, 450.0, -0.2, 0.3,  8.0, 20.0, DARKGREEN),
        (290.0, 350.0,  0.3,-0.1, 22.0, 55.0, DARKBLUE),
        (640.0, 210.0, -0.2, 0.2, 10.0, 30.0, MAROON),
        (360.0, 590.0,  0.1,-0.3, 13.0, 35.0, YELLOW),
        (580.0, 570.0, -0.1, 0.2,  5.0, 15.0, WHITE),
        (420.0, 230.0,  0.2,-0.1, 17.0, 45.0, LIGHTGRAY),
    ];

    let mut planets: Vec<Planet> = planet_data
        .iter()
        .map(|p| Planet::new(p.0, p.1, p.2, p.3, p.4, p.5, p.6))
        .collect();
    
        let cx = screen_width() / 2.0;
        let cy = screen_height() / 2.0;
        let mut sun = Sun::new(cx, cy, 40.0); 
    
    loop { 
        clear_background(BLACK);

        sun.update();
        sun.draw();

        for planet in &mut planets {
            planet.update(sun.pos_x, sun.pos_y);
            planet.draw();
        }
        next_frame().await
    };
}
struct Planet {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    size: f32,
    weight: f32,
    color: Color
}

impl Planet{
    fn new(pos_x: f32, pos_y: f32, vel_x: f32, vel_y: f32, size: f32, weight: f32, color: Color) -> Planet {
        Planet {
            pos_x: pos_x,
            pos_y: pos_y,
            vel_x: vel_x,
            vel_y: vel_y,
            size: size,
            weight: weight,
            color: color
        }
    }
    fn draw(&self) { 
        draw_circle(self.pos_x, self.pos_y, self.size, self.color)
    }

    fn update(&mut self, sun_x: f32, sun_y: f32) {
        let dx = sun_x - self.pos_x;
        let dy = sun_y - self.pos_y;
        let somename = (dx * dx) + (dy * dy); 
        let distance = somename.sqrt();

        let force = self.weight / (distance * distance);

        let dir_to_sun_x = (dx / distance) * force;
        let dir_to_sun_y = (dy / distance) * force;

        self.vel_x += dir_to_sun_x;
        self.vel_y += dir_to_sun_y;

        self.pos_x += self.vel_x;
        self.pos_y += self.vel_y;
    }
}

struct Sun {
    pos_x: f32,
    pos_y: f32, 
    size: f32
}

impl Sun{
    fn new(pos_x: f32, pos_y: f32, size: f32) -> Sun {
        Sun {
            pos_x: pos_x,
            pos_y: pos_y, 
            size:size
        }
    }
    
    fn draw(&self) {
        draw_circle(self.pos_x, self.pos_y, self.size, YELLOW)
    }
    fn update(&mut self){
        let (mx, my) = mouse_position();
        let dx = mx - self.pos_x;
        let dy = my - self.pos_y;
        let somename = (dx * dx) + (dy * dy);
        let distance_from_center = somename.sqrt();

        if self.size >= distance_from_center && is_mouse_button_down(MouseButton::Left) { 
            self.pos_x = mx;
            self.pos_y = my;
        }
    }
}   