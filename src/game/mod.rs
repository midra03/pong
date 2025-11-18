mod math;

use sdl2::video::Window;
use sdl2::render::Canvas;
use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{Duration, SystemTime};
use math::Vec2;

const PAD_WIDTH: u32 = 15;
const PAD_HEIGHT: u32 = 100;
const BALL_SIZE: u32 = 15;

pub struct Game {
    cvs: Canvas<Window>,
    ep: EventPump,
    pad_pos: Vec2,
    ball_pos: Vec2,
    t: SystemTime,
    is_run: bool,
}

impl Game {
    pub fn new() -> Self {
        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();

        let window = video_subsystem.window("rust-sdl2 demo", 800, 600)
        .position_centered()
        .build()
        .unwrap();

        let cvs = window.into_canvas().build().unwrap();
        let ep = sdl_context.event_pump().unwrap();

        Game {
            cvs: cvs,
            ep: ep,
            t: SystemTime::now(),
            pad_pos: Vec2 {x: 15.0, y: 250.0},
            ball_pos: Vec2 {x: 400.0 - BALL_SIZE as f32 / 2.0, y: 300.0 - BALL_SIZE as f32 / 2.0},
            is_run: true
        }
    }

    pub fn run(&mut self) {
        while self.is_run {
            self.input();
            self.update();
            self.output();
            ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
        }
    }

    pub fn quit(&self) {
    }

    fn input(&mut self) {
        for event in self.ep.poll_iter() {
            match event {
                Event::Quit {..} |
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    self.is_run = false;
                },
                _ => {}
            }
        }
    }

    fn update(&mut self) {
        while self.t.elapsed().unwrap() < Duration::new(0, 1_000_000_000u32 / 60) {}
        let mut dt = self.t.elapsed().unwrap();
        if dt > Duration::new(0, 1_000_000_000u32 / 20) {
            dt = Duration::new(0, 1_000_000_000u32 / 20);
        }
        self.t = SystemTime::now();
    }

    fn output(&mut self) {
        self.cvs.set_draw_color(Color::RGB(0, 0, 255));
        self.cvs.clear();

        // Draw pad
        self.cvs.set_draw_color(Color::RGB(255, 255, 255));
        self.cvs.fill_rect(Rect::new(self.pad_pos.x as i32, self.pad_pos.y as i32, PAD_WIDTH, PAD_HEIGHT)).unwrap();

        // Draw ball
        self.cvs.set_draw_color(Color::RGB(255, 255, 255));
        self.cvs.fill_rect(Rect::new(self.ball_pos.x as i32, self.ball_pos.y as i32, BALL_SIZE, BALL_SIZE)).unwrap();

        self.cvs.present();
    }

}
