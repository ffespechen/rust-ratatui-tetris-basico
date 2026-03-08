# Rust Tetris TUI 🎮

Una implementación profesional del clásico juego Tetris para la terminal, construida con **Rust** y la librería **Ratatui**. Este proyecto demuestra el uso de programación de sistemas, manejo de estados, lógica matemática de rotación y diseño de interfaces de usuario en terminal (TUI).

## 🚀 Características

- **Motor de Juego Robusto**: Lógica de colisiones precisa y sistema de "bloqueo" de piezas.
- **Interfaz Moderna**: Renderizado basado en componentes (Widgets) y Layouts dinámicos.
- **Gravedad Progresiva**: Sistema de tiempo mediante `std::time::Instant` para una caída fluida.
- **Panel de Información**: Visualización en tiempo real del puntaje
- **Rotación Matemática**: Implementación de rotaciones de piezas mediante transformaciones de coordenadas relativas.

## 🏗️ Arquitectura del Proyecto

El proyecto está organizado en módulos para garantizar la mantenibilidad y separación de responsabilidades:

- `main.rs`: Inicialización de la terminal (Raw Mode), backend de Crossterm y bucle principal.
- `app.rs`: Controlador de la aplicación, manejo de eventos de teclado y orquestación del renderizado.
- `game.rs`: El "corazón" del juego. Contiene el tablero (grid), la lógica de limpieza de líneas y el estado de la partida.
- `tetromino.rs`: Definición de las 7 piezas clásicas, sus formas, colores y lógica de rotación.

## 🛠️ Tecnologías Utilizadas

- **Rust**: Lenguaje base por su seguridad y alto rendimiento.
- **Ratatui**: Motor de renderizado para interfaces de usuario en la terminal.
- **Crossterm**: Manejo de eventos de bajo nivel y control de la terminal.
- **Rand**: Generación aleatoria de piezas.

## 🎮 Controles

| Tecla       | Acción                  |
| :---------- | :---------------------- |
| `←` / `→`   | Mover pieza a los lados |
| `↓`         | Acelerar caída          |
| `↑`         | Rotar pieza 90°         |
| `Q` / `Esc` | Salir del juego         |

## 📐 Lógica de Implementación

### Sistema de Coordenadas

Las piezas se definen mediante un sistema de coordenadas relativas a un punto de pivote $(0,0)$. La rotación se calcula mediante la transformación:
$$(x, y) \rightarrow (-y, x)$$

### Renderizado de Layouts

Se utiliza un sistema de rejilla doble:

1. **Layout Horizontal**: Divide la pantalla en "Tablero" y "Panel Lateral".
2. **Layout Vertical**: Divide el panel lateral en "Puntaje" y "Siguiente Pieza".
3. **Sub-Layouts**: El tablero y la previsualización se renderizan como cuadrículas de widgets `Block` de ancho 2 para mantener la proporción cuadrada.

---

Desarrollado como proyecto de consolidación de Rust y TUI.
