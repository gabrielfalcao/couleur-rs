#![allow(unused)]
use std::collections::HashMap;

use clap::Parser;
use couleur_rs::{
    AnsiRenderable,
    BLACK,
    Color,
    Error,
    Exit,
    Layer,
    PALETTES,
    Reset,
    Result,
    TERMINAL,
    WHITE,
    dispatch::ParserDispatcher,
    render,
};
use iocore::Path;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = "couleur-rs command-line")]
pub struct Cli {
    #[arg(short, long, help = "lists available palettes")]
    list: bool,

    #[arg(short, long, help = "prints the given palette name")]
    name: Option<String>,
}

impl Cli {
    pub fn list_color_palettes(&self) -> HashMap<String, Vec<Color>> {
        let mut palettes = HashMap::<String, Vec<Color>>::new();
        for (name, text) in PALETTES.into_iter() {
            let lines = text.split('\n');
            let colors = lines
                .map(|line| line.parse::<Color>())
                .filter(|p| p.is_ok())
                .map(|p| p.unwrap())
                .collect::<Vec<Color>>();
            palettes.insert(name.to_string(), colors);
        }
        palettes
    }
}

impl ParserDispatcher<Error> for Cli {
    fn dispatch(&mut self) -> Result<()> {
        let named_palettes = self.list_color_palettes();
        for (name, colors) in named_palettes.into_iter() {
            println!("{name}");
            for color in colors.clone().into_iter() {
                let fg = color.to_ansi(Layer::FG);
                let fg_contrast = if color.is_dark() && TERMINAL.is_dark { WHITE } else { BLACK }
                    .to_ansi(Layer::BG);

                let bg = color.to_ansi(Layer::BG);
                let bg_contrast = if color.is_dark() && TERMINAL.is_dark {
                    TERMINAL.foreground
                } else {
                    TERMINAL.background
                }
                .to_ansi(Layer::FG);

                let reset = Reset::default().render();
                let [r, g, b] = color.to_triple();
                let result = format!(
                    "{fg_contrast}{fg}{color}\x1b[0m{bg_contrast}{bg}{color}{reset}\x1b[0m{fg}     {r: >3}, {g: >3}, {b: >3}{reset}    {fg}\\x1b[1;38;2;{r:x};{g:x};{b:x}\x1b[0m{reset}{bg}    \\x1b[1;48;2;{r:x};{g:x};{b:x}\x1b[0m"
                );
            }
        }

        Ok(())
    }
}

fn main() -> Exit {
    Cli::main()
}
