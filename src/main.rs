mod app;
mod game;
mod tetromino;
use std::io;
use ratatui::{backend::CrosstermBackend, Terminal};
use crossterm::{
    execute,
    terminal::{
        disable_raw_mode,
        enable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen
    }
};
use app::App;

fn main() -> Result<(), io::Error> {
    // 1. Preparar la terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // 2. Crear la aplicación
    let mut app = App::new();

    // 3. Bucle principal
    let res = run_app(&mut terminal, &mut app);

    // 4. Restaurar la terminal al salir
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| app.render(f, &app.game))?;

        // 2. Manejar eventos (Teclado)
        app.handle_events()?;

        // 3. Actualiza la lógica
        app.on_tick();

        // 4. Verifica si debemos salir
        if app.exit || app.game.is_game_over {
            return Ok(());
        }
    }
}