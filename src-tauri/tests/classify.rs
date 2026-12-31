use copyloot_lib::classify::classify;
use copyloot_lib::store::Kind;

#[test]
fn web_addresses_are_links() {
    for link in ["https://docs.rs/tauri", "http://localhost:4178/?a=b", " https://a.b/c\n"] {
        assert_eq!(classify(link), Kind::Link, "{link}");
    }
    for text in ["https:// is a prefix", "see https://a.b now", "https://"] {
        assert_eq!(classify(text), Kind::Text, "{text}");
    }
}

#[test]
fn css_colors_are_colors() {
    for color in ["#FF8577", "#fff", "#FF8577CC", "rgb(255, 133, 119)", "hsl(7 100% 73% / 50%)"] {
        assert_eq!(classify(color), Kind::Color, "{color}");
    }
    for text in ["#hashtag", "#12345", "rgb()", "rgb(red)"] {
        assert_eq!(classify(text), Kind::Text, "{text}");
    }
}

#[test]
fn commands_and_source_are_code() {
    for code in [
        "npm run build && npm test",
        "git rebase --onto main feature",
        "SELECT id, name\nFROM clips;",
        "fn main() {\n    println!(\"hi\");\n}",
        "const total = items.length;",
        "<a href=\"/\">Home</a>",
    ] {
        assert_eq!(classify(code), Kind::Code, "{code}");
    }
    for text in [
        "Ship the invoice draft before Friday.",
        "Thanks (really); see you",
        "12 High Street\nSpringfield",
        "Select one from the list",
        "Git is a tool",
    ] {
        assert_eq!(classify(text), Kind::Text, "{text}");
    }
}
