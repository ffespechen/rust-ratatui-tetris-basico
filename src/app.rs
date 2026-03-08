use crate::game::Game;
use crate::game::{BOARD_HEIGHT, BOARD_WIDTH};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::widgets::Paragraph;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::Block,
};
use std::time::{Duration, Instant};

pub struct App {
    pub game: Game,
    pub exit: bool,
    last_tick: Instant,  // Momento de la última caída automática de la pieza
    tick_rate: Duration, // Cuánto tiempo debe pasar entre cada caída automática
}

impl App {
    pub fn new() -> Self {
        App {
            game: Game::new(),
            exit: false,
            last_tick: Instant::now(),
            tick_rate: Duration::from_millis(500), // Velocidad inicial de la caída de las piezas
        }
    }

    pub fn render(&self, f: &mut Frame, game: &Game) {
        // 1. Definimos el área principal
        let size = f.area();

        // 1.1 Creamos la organización principal del tablero

        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(22), // Tablero de juego (10 bloques * 2 caracteres cada uno + bordes)
                Constraint::Min(15),    // Información adicional (puntaje, próxima pieza, etc.)
            ])
            .split(size);

        // 2. Creamos una cuadrícula de 20 filas y 10 columnas para el tablero
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![Constraint::Length(1); BOARD_HEIGHT])
            .split(main_chunks[0]);

        for (y, row_rect) in rows.iter().enumerate() {
            // 3. Dentro de cada fila, creamos 10 columnas
            let cols = Layout::default()
                .direction(Direction::Horizontal)
                .constraints(vec![Constraint::Length(2); BOARD_WIDTH]) // Cada bloque ocupa 2 caracteres de ancho
                .split(*row_rect);

            for (x, col_rect) in cols.iter().enumerate() {
                // 4. Dibujamos cada bloque según el estado del tablero
                if let Some(color) = game.get_cell_color(x, y) {
                    let block =
                        Block::default().style(Style::default().bg(color.to_ratatui_color()));
                    f.render_widget(block, *col_rect);
                } else {
                    // Si no hay bloque, renderizamos un espacio vacío
                    let empty_block = Block::default().style(Style::default().bg(Color::Black));
                    f.render_widget(empty_block, *col_rect);
                }
            }
        }

        // Información
        let info_chhunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Puntaje
                Constraint::Length(10), // Próxima pieza
                Constraint::Min(1),     // Otras informaciones
            ])
            .split(main_chunks[1]);

        let score_text = format!(" Puntaje: {}", game.score);
        let score_widget = Paragraph::new(score_text)
            .block(
                Block::default()
                    .title("Puntaje")
                    .borders(ratatui::widgets::Borders::ALL),
            )
            .style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
                    .bg(Color::Black),
            );

        f.render_widget(score_widget, info_chhunks[0]);
    }

    pub fn handle_events(&mut self) -> std::io::Result<()> {
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.kind == KeyEventKind::Press {
                    match key_event.code {
                        KeyCode::Left => self.game.move_piece(-1, 0),
                        KeyCode::Right => self.game.move_piece(1, 0),
                        KeyCode::Down => self.game.move_piece(0, 1),
                        KeyCode::Up => self.game.rotate_piece(),
                        KeyCode::Char('q') => self.exit = true,
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }

    pub fn on_tick(&mut self) {
        // Aquí podríamos agregar lógica para bajar la pieza automáticamente con el tiempo
        if self.last_tick.elapsed() >= self.tick_rate {
            // La pieza baja automáticamente cada tick_rate milisegundos
            self.game.move_piece(0, 1);
            // Reiniciamos el contador de tiempo para la próxima caída automática
            self.last_tick = Instant::now();
        }
    }
}
