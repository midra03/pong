mod game;

pub fn main() {
    let mut g = game::Game::new();
    g.run();
    g.quit();
}
