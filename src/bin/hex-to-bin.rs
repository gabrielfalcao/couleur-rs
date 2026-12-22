#![allow(unused)]
use clap::Parser;
use cli_table::{Cell, Style, Table, format::Justify, print_stdout};
use couleur_rs::{
    AnsiRenderable,
    BLACK,
    Color,
    Error,
    Exit,
    Layer,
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
    #[arg()]
    palette_filenames: Vec<Path>,
}

impl Cli {}

impl ParserDispatcher<Error> for Cli {
    fn dispatch(&mut self) -> Result<()> {
        let mut result = Vec::<Vec<String>>::new();

        for path in self.palette_filenames.iter() {
            let lines = path.read_lines()?;
            for line in lines {
                let color = line.parse::<Color>()?;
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
                let hex_rgb_fg_contrasted = format!("{fg_contrast}{fg}{color}{reset}",);
                let hex_rgb_bg_contrasted = format!("{bg_contrast}{bg}{color}{reset}",);
                let rgb_values_decimal = format!("{bg_contrast}{bg}{r},{g},{b}{reset}",);
                let ansi_fg_contrasted =
                    format!("{fg_contrast}{fg}\\x1b[1;38;2;{r:x};{g:x};{b:x}{reset}",);
                let ansi_bg_contrasted = format!("{bg}\\x1b[1;48;2;{r:x};{g:x};{b:x}{reset}");

                result.push(vec![
                    hex_rgb_fg_contrasted,
                    hex_rgb_bg_contrasted,
                    rgb_values_decimal,
                    ansi_fg_contrasted,
                    ansi_bg_contrasted,
                ]);
            }
        }
        print_stdout(
            result
                .table()
                .title(vec![
                    "HEX FG".cell().bold(true),
                    "HEX BG".cell().bold(true),
                    "RGB Values".cell().bold(true),
                    "ANSI FG".cell().bold(true),
                    "ANSI BG".cell().bold(true),
                ])
                .bold(true),
        );

        Ok(())
    }
}

fn main() -> Exit {
    Cli::main()
}
