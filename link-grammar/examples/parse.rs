//! Prints the best linkage of each line on stdin as a diagram.
//!
//! ```sh
//! echo "The lander touched down on Mars." | cargo run --example parse
//! ```

use std::io::{self, BufRead};

use link_grammar::english::English;
use link_grammar::{Dictionary, ParseOptions, Sentence, Verbosity};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    link_grammar::set_verbosity(Verbosity::Silent);
    let dictionary = Dictionary::new(English)?;
    let options = ParseOptions::default();
    for line in io::stdin().lock().lines().take(1) {
        let mut sentence = Sentence::new(&dictionary, &line?)?;
        let found = sentence.parse(&options)?;
        println!("Found {found} linkages");
        if let Some(linkage) = sentence.linkage(0) {
            println!("{}", linkage.diagram(80));
        }
    }
    Ok(())
}
