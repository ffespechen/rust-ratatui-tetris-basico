use crate::game::BOARD_WIDTH;
use rand::prelude::IndexedRandom;
use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockColor {
    Cyan,   // Pieza I
    Yellow, // Pieza O
    Purple, // Pieza T
    Green,  // Pieza S
    Red,    // Pieza Z
    Blue,   // Pieza J
    Orange, // Pieza L
}

impl BlockColor {
    pub fn to_ratatui_color(self) -> Color {
        match self {
            BlockColor::Cyan => Color::Cyan,
            BlockColor::Yellow => Color::Yellow,
            BlockColor::Purple => Color::Magenta,
            BlockColor::Green => Color::Green,
            BlockColor::Red => Color::Red,
            BlockColor::Blue => Color::Blue,
            BlockColor::Orange => Color::Rgb(255, 165, 0),
        }
    }
}

// Pieza en el tablero, con su posición y forma
pub struct Tetromino {
    pub shape: Vec<(i32, i32)>, // Coordenadas relativas de los bloques
    pub color: BlockColor,
    pub position: (i32, i32), // Posición en el tablero (x, y)
}

impl Tetromino {
    pub fn new_random() -> Self {
        let shapes = vec![
            (vec![(0, 0), (1, 0), (2, 0), (3, 0)], BlockColor::Cyan), // I
            (vec![(0, 0), (1, 0), (0, 1), (1, 1)], BlockColor::Yellow), // O
            (vec![(0, 0), (-1, 1), (0, 1), (1, 1)], BlockColor::Purple), // T
            (vec![(0, 0), (1, 0), (-1, 1), (0, 1)], BlockColor::Green), // S
            (vec![(0, 0), (-1, 0), (0, 1), (1, 1)], BlockColor::Red), // Z
            (vec![(0, 0), (-1, 0), (-1, 1), (-1, 2)], BlockColor::Blue), // J
            (vec![(0, 0), (1, 0), (1, 1), (1, 2)], BlockColor::Orange), // L
        ];

        let mut rng = rand::rng();
        let (shape, color) = shapes
            .choose(&mut rng)
            .expect("shapes no puede estar vacío")
            .clone();

        Tetromino {
            shape,
            color,
            position: (BOARD_WIDTH as i32 / 2, 0), // Comienza en la parte superior central del tablero
        }
    }

    pub fn get_rotated_shape(&self) -> Vec<(i32, i32)> {
        self.shape
            .iter()
            .map(|&(x, y)| (-y, x)) // Rotación 90 grados en sentido horario
            .collect()
    }

    // pub fn rotate(&mut self) {
    //     self.shape = self.get_rotated_shape();
    // }
}
