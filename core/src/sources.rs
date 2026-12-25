//! Curated RSS sources and the topic taxonomy they map onto.

pub const CATEGORIES: &[(&str, &str)] = &[
    ("top", "Top"),
    ("world", "World"),
    ("tech", "Technology"),
    ("science", "Science"),
    ("business", "Business"),
    ("culture", "Culture"),
];

pub fn category_label(category: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(id, _)| *id == category)
        .map(|(_, label)| *label)
        .unwrap_or("World")
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub name: &'static str,
    pub url: &'static str,
    pub category: &'static str,
}

pub const SOURCES: &[Source] = &[
    Source { name: "BBC News", url: "https://feeds.bbci.co.uk/news/rss.xml", category: "world" },
    Source { name: "BBC Technology", url: "https://feeds.bbci.co.uk/news/technology/rss.xml", category: "tech" },
    Source { name: "The Guardian", url: "https://www.theguardian.com/world/rss", category: "world" },
    Source { name: "The Guardian Culture", url: "https://www.theguardian.com/culture/rss", category: "culture" },
    Source { name: "NPR News", url: "https://feeds.npr.org/1001/rss.xml", category: "world" },
    Source { name: "Al Jazeera", url: "https://www.aljazeera.com/xml/rss/all.xml", category: "world" },
    Source { name: "Ars Technica", url: "https://feeds.arstechnica.com/arstechnica/index", category: "tech" },
    Source { name: "ScienceDaily", url: "https://www.sciencedaily.com/rss/all.xml", category: "science" },
    Source { name: "MarketWatch", url: "https://feeds.content.dowjones.io/public/rss/mw_topstories", category: "business" },
    Source { name: "Hacker News", url: "https://hnrss.org/frontpage", category: "tech" },
];
