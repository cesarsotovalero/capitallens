//! The words of the law that the rules cite.

use anyhow::{Context, Result};

macro_rules! articles {
    ($($place:literal $file:literal),* $(,)?) => {
        &[$(($place, include_str!(concat!("../law/", $file, ".txt")))),*]
    };
}

/// The articles by their short name. `[…]` marks paragraphs that are left out.
pub const ARTICLES: &[(&str, &str)] = articles![
    "CRR 5" "crr-5",
    "CRR 92" "crr-92",
    "CRR 111" "crr-111",
    "CRR 113" "crr-113",
    "CRR 114" "crr-114",
    "CRR 115" "crr-115",
    "CRR 120" "crr-120",
    "CRR 121" "crr-121",
    "CRR 122" "crr-122",
    "CRR 122a" "crr-122a",
    "CRR 123" "crr-123",
    "CRR 123a" "crr-123a",
    "CRR 124" "crr-124",
    "CRR 125" "crr-125",
    "CRR 126" "crr-126",
    "CRR 126a" "crr-126a",
    "CRR 128" "crr-128",
    "CRR 142" "crr-142",
    "CRR 147" "crr-147",
    "CRR 151" "crr-151",
    "CRR 153" "crr-153",
    "CRR 154" "crr-154",
    "CRR 158" "crr-158",
    "CRR 160" "crr-160",
    "CRR 161" "crr-161",
    "CRR 162" "crr-162",
    "CRR 163" "crr-163",
    "CRR 164" "crr-164",
    "CRR 166" "crr-166",
    "CRR 193" "crr-193",
    "CRR 201" "crr-201",
    "CRR 223" "crr-223",
    "CRR 224" "crr-224",
    "CRR 228" "crr-228",
    "CRR 230" "crr-230",
    "CRR 233" "crr-233",
    "CRR 235" "crr-235",
    "CRR 235a" "crr-235a",
    "CRR 237" "crr-237",
    "CRR 238" "crr-238",
    "CRR 239" "crr-239",
    "CRR 274" "crr-274",
    "CRR 275" "crr-275",
    "CRR 277" "crr-277",
    "CRR 277a" "crr-277a",
    "CRR 278" "crr-278",
    "CRR 279" "crr-279",
    "CRR 279a" "crr-279a",
    "CRR 279b" "crr-279b",
    "CRR 279c" "crr-279c",
    "CRR 280" "crr-280",
    "CRR 280a" "crr-280a",
    "CRR 280b" "crr-280b",
    "CRR 280c" "crr-280c",
    "CRR 280d" "crr-280d",
    "CRR 280e" "crr-280e",
    "CRR 285" "crr-285",
    "CRR 465" "crr-465",
    "CRR 495d" "crr-495d",
    "CRR 501" "crr-501",
    "CRR Annex I" "crr-annex-1",
    "FI 2025" "fi-2025",
];

/// The article of a place such as `CRR 122(2)`.
pub fn article(place: &str) -> Option<&'static str> {
    let short = place.split('(').next().unwrap_or(place);
    ARTICLES.iter().find(|article| article.0 == short).map(|article| article.1)
}

/// The same, or a message with the articles that there are.
pub fn text(place: &str) -> Result<&'static str> {
    article(place.trim()).with_context(|| {
        let places: Vec<_> = ARTICLES.iter().map(|article| article.0).collect();
        format!("{place} is not here. The articles are {}", places.join(", "))
    })
}
