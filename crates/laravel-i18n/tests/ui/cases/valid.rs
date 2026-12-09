use laravel_i18n::{Translation, t};

pub fn render(name: &str, count: usize) -> Vec<Translation> {
    let key = String::from("shop.welcome");
    vec![
        t!("shop.welcome"),
        t!("shop.greeting", name = name),
        t!("shop.items", count = count),
        t!("shop.header.title", store = "Acme", owner = name),
        t!(key),
        t!("vendor::group.key"),
    ]
}

fn main() {}
