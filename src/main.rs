use ratatui::{
    backend::{CrosstermBackend},
    style::Color,
    Terminal,
};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use rand::Rng;
use std::{io, time::{Duration, Instant}};

struct MatrixColumn {
    x: u16,
    y: f32,
    speed: f32,
}

impl MatrixColumn {
    fn new(x: u16, height: u16) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            x,
            y: rng.gen_range(-20.0..0.0),
            speed: rng.gen_range(0.1..0.5),
        }
    }

    fn update(&mut self, height: u16) {
        self.y += self.speed;
        if self.y as u16 > height {
            self.y = -5.0;
        }
    }
}

fn main() -> Result<(), io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut columns: Vec<MatrixColumn> = Vec::new();
    let tick_rate = Duration::from_millis(30);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| {
            let size = f.size();

            if columns.is_empty() || columns.len() as u16 != size.width {
                columns = (0..size.width).map(|x| MatrixColumn::new(x, size.height)).collect();
            }

            for col in &columns {
                let head_y = col.y as i32;
                for i in 0..5 {
                    let y = head_y - i;
                    if y >= 0 && y < size.height as i32 {
                        let color = if i == 0 { Color::White } else { Color::Green };
                        let symbol = (rand::thread_rng().gen_range(33..126) as u8 as char).to_string();
                        f.buffer_mut().get_mut(col.x, y as u16).set_symbol(&symbol).set_fg(color);
                    }
                }
            }
        })?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    break;
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            let height = terminal.size()?.height;
            for col in &mut columns {
                col.update(height);
            }
            last_tick = Instant::now();
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}