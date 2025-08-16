use rand::Rng;
use std::{collections::HashMap};

struct UrlDataBase {
    urls: HashMap<String, String>,
}

fn shorten_url(url: &str) -> String {
    let initial_front: String = url.chars().take(10).collect();
    let mut rng = rand::rng();
    let random_suffix = rng.random_range(1..999);

    let shortened_url = format!("{}-{}", initial_front, random_suffix);

    println!("Shortened URL: {}", &shortened_url);
    shortened_url
}


impl UrlDataBase {
    fn new() -> Self {
        UrlDataBase {
            urls: HashMap::new(),
        }
    }

    fn add_url(&mut self, url: String) {
        let shortened = shorten_url(&url);
        self.urls.insert(url, shortened);
    }

    fn get_url(&self, key: &str) -> Option<&String> {
        self.urls.get(key)
    }

    fn remove_url(&mut self, key: &str) -> Option<String> {
        self.urls.remove(key)
    }
}

fn main() {
    let mut db = UrlDataBase::new();
    db.add_url("https://example.com/some/very/long/url".to_string());
    if let Some(shortened) = db.get_url("https://example.com/some/very/long/url") {
        println!("Retrieved shortened URL: {}", shortened);
    } else {
        println!("URL not found in database.");
    }
    db.remove_url("https://example.com/some/very/long/url");
}
