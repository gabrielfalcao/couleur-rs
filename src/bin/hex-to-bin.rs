#![allow(unused)]
use clap::Parser;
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
                let result = format!(
                    "{fg_contrast}{fg}{color}\x1b[0m{bg_contrast}{bg}{color}{reset}\x1b[0m{fg}     {r: >3}, {g: >3}, {b: >3}{reset}    {fg}\\x1b[1;38;2;{r:x};{g:x};{b:x}\x1b[0m{reset}{bg}    \\x1b[1;48;2;{r:x};{g:x};{b:x}\x1b[0m"
                );
                println!("{result}");
            }
        }

        Ok(())
    }
}

fn main() -> Exit {
    Cli::main()
}
