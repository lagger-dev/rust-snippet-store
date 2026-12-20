use std::collections::HashMap;

fn main() {
    let mut snippets = HashMap::new();
    snippets.insert("rust", "println!(\"Hello\");");
    snippets.insert("loop", "for item in items { }");
    let name = std::env::args().nth(1).unwrap_or_default();
    if let Some(snippet) = snippets.get(name.as_str()) {
        println!("{snippet}");
    }
}
