use crate::tetromino::{BlockColor, Tetromino};

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;

pub struct Game {
    // Tablero, matriz de filas y columnas
    pub board: [[Option<BlockColor>; BOARD_WIDTH]; BOARD_HEIGHT],
    // Tetromino actual en juego
    pub current_piece: Tetromino,
    pub score: u32,
    pub is_game_over: bool,
}

impl Game {
    pub fn new() -> Self {
        Game {
            board: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            current_piece: Tetromino::new_random(),
            score: 0,
            is_game_over: false,
        }
    }

    // Intenta mover la pieza actual
    pub fn move_piece(&mut self, dx: i32, dy: i32) {
        if !self.check_collision(dx, dy, &self.current_piece.shape) {
            self.current_piece.position.0 += dx;
            self.current_piece.position.1 += dy;
        } else if dy > 0 {
            self.lock_piece();
        }
    }

    pub fn rotate_piece(&mut self) {
        let rotated_shape = self.current_piece.get_rotated_shape();
        if !self.check_collision(0, 0, &rotated_shape) {
            self.current_piece.shape = rotated_shape;
        }
    }

    // Verifica si la pieza chocaría con los bordes o con otras piezas
    fn check_collision(&self, dx: i32, dy: i32, shape: &[(i32, i32)]) -> bool {
        for &(x, y) in shape {
            let new_x = self.current_piece.position.0 + x + dx;
            let new_y = self.current_piece.position.1 + y + dy;

            if new_x < 0 || new_x >= BOARD_WIDTH as i32 || new_y < 0 || new_y >= BOARD_HEIGHT as i32
            {
                return true; // Choca con los bordes
            }
            if new_y >= 0 && self.board[new_y as usize][new_x as usize].is_some() {
                return true; // Choca con otra pieza
            }
        }
        false
    }

    fn lock_piece(&mut self) {
        // Pasa los bloques de la pieza actual al tablero
        for &(x, y) in &self.current_piece.shape {
            let board_x = self.current_piece.position.0 + x;
            let board_y = self.current_piece.position.1 + y;
            if board_y >= 0
                && board_y < BOARD_HEIGHT as i32
                && board_x >= 0
                && board_x < BOARD_WIDTH as i32
            {
                self.board[board_y as usize][board_x as usize] = Some(self.current_piece.color);
            }
        }

        // Revisar si hay filas completas para limpiar
        self.clear_lines();
        self.score += 10; // Puntuación por colocar una pieza

        // Generar una nueva pieza
        self.current_piece = Tetromino::new_random();

        // Si la nueva pieza colisiona inmediatamente, el juego termina
        if self.check_collision(0, 0, &self.current_piece.shape) {
            self.is_game_over = true;
        }
    }

    pub fn get_cell_color(&self, x: usize, y: usize) -> Option<BlockColor> {
        let board_color = self.board[y][x];

        for &(piece_x, piece_y) in &self.current_piece.shape {
            let world_x = self.current_piece.position.0 + piece_x;
            let world_y = self.current_piece.position.1 + piece_y;

            if world_x == x as i32 && world_y == y as i32 {
                return Some(self.current_piece.color);
            }
        }

        board_color
    }

    pub fn clear_lines(&mut self) {
        let mut lines_cleared = 0;

        // Iteramos de abajo hacia arriba
        for y in (0..BOARD_HEIGHT).rev() {
            // Comprobamos si la fila está llena
            if self.board[y].iter().all(|cell| cell.is_some()) {
                lines_cleared += 1;
            } else if lines_cleared > 0 {
                // Si hemos limpiado líneas abajo, bajamos esta fila
                self.board[y + lines_cleared] = self.board[y];
                self.board[y] = [None; BOARD_WIDTH];
            }
        }

        // Si se limpiaron líneas, vaciamos las superiores que quedaron "duplicadas"
        if lines_cleared > 0 {
            for y in 0..lines_cleared {
                self.board[y] = [None; BOARD_WIDTH];
            }
            self.score += lines_cleared as u32 * 100; // Puntuación básica
        }
    }
}
