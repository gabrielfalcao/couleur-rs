#![allow(unused)]
use clap::Parser;
use couleur_rs::{
    AnsiRenderable,
    Error,
    Exit,
    RenderableColor,
    RenderingOptions,
    Reset,
    Result,
    render_with_prefix,
    dispatch::ParserDispatcher,
};
// use winnow::{Parser as _};
use winnow::error::ContextError;
#[derive(Parser, Debug, Clone)]
#[command(
    author = "Gabriel Falcão <gabrielteratos@gmail.com",
    version,
    long_about = "renders colored text in the background or foreground, and optionally apply a contrast algorithm",
    about = "render colored text"
)]
pub struct Cli {
    #[arg(required = true)]
    text: Vec<String>,

    #[arg(short, long, help = "escape the ANSI sequences")]
    escape: bool,

    #[clap(flatten)]
    opts: RenderingOptions,
}
impl Cli {
    pub fn text(&self) -> String {
        self.text.join(" ")
    }
    pub fn rendered(&self) -> Result<String> {
        let result = render_with_prefix(&self.text(), Some(self.opts.prefix))?;

        Ok(result)
    }
}

impl ParserDispatcher<Error> for Cli {
    fn dispatch(&mut self) -> Result<()> {
        self.opts.init();
        let result = self.rendered()?;

        if self.escape {
            let escaped = format!("{result:#?}\x1b[0m").replace(r"\u{1b}", r"\x1b");
            println!("{}", escaped);
        } else {
            println!("{result}\x1b[0m");
        }

        Ok(())
    }
}

fn main() -> Exit {
    Cli::main()
}
