mod math;

use sdl2::video::Window;
use sdl2::render::Canvas;
use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;

pub struct Game {
    cvs: Canvas<Window>,
    ep: EventPump,
    i: u8,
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
            i: 0,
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
        self.i = (self.i + 1) % 255;
    }

    fn output(&mut self) {
        self.cvs.set_draw_color(Color::RGB(self.i, 64, 255 - self.i));
        self.cvs.clear();
        self.cvs.present();
    }

}
