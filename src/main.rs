mod chengine;

use chengine::ui::*;
use chengine::ui::console::*;

fn main() -> std::io::Result<()> {
    let mut display = WindowBoardDisplay::new();
    loop {
        let mut driver = BoardDriver::new(&mut display);
        driver.play();
    }
}
