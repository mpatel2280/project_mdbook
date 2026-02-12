use mdbook::book::{Book, BookItem};
use mdbook::errors::Error;
use mdbook::preprocess::{CmdPreprocessor, Preprocessor, PreprocessorContext};
use std::env;

struct HeaderFooter;

impl Preprocessor for HeaderFooter {
    fn name(&self) -> &str {
        "header-footer"
    }

    fn run(&self, ctx: &PreprocessorContext, mut book: Book) -> Result<Book, Error> {
        let title = ctx
            .config
            .get("book")
            .and_then(|b| b.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("Documentation");

        for item in &mut book.sections {
            if let BookItem::Chapter(chapter) = item {
                let header = format!(
                    r#"<div class="custom-header">
<h2>🚀 {}</h2>
</div>"#,
                    title
                );

                let footer = r#"<div class="custom-footer">
<hr/>
<p>© 2026 My Company | Internal Docs</p>
</div>"#;

                chapter.content =
                    format!("{}\n{}\n{}", header, chapter.content, footer);
            }
        }

        Ok(book)
    }

    fn supports_renderer(&self, renderer: &str) -> bool {
        renderer == "html"
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let preprocessor = HeaderFooter;

    // Handle `supports` command
    if args.len() > 1 && args[1] == "supports" {
        if args.len() > 2 && preprocessor.supports_renderer(&args[2]) {
            std::process::exit(0);
        } else {
            std::process::exit(1);
        }
    }

    // Normal execution
    let (ctx, book) =
        CmdPreprocessor::parse_input(std::io::stdin())
            .expect("Failed to parse input");

    let processed_book = preprocessor
        .run(&ctx, book)
        .expect("Preprocessor failed");

    serde_json::to_writer(std::io::stdout(), &processed_book)
        .expect("Failed to write output");
}
