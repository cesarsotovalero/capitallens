//! The rules are readable, and quote the law word for word.

use capitallens::{answer::price, book, language::Book, law};

fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a rule quotes and its article does not say.
fn wrong_quotes(book: &Book) -> Vec<String> {
    let mut wrong = vec![];
    for rule in &book.rules {
        for law in &rule.law {
            let Some(article) = law::article(&law.place) else {
                wrong.push(format!("line {}: {} is not in the folder law", rule.line, law.place));
                continue;
            };
            assert!(!law.quote.is_empty(), "line {}: {} has no quote", rule.line, law.place);
            let article = plain(article);
            let mut rest = article.as_str();
            for piece in law.quote.split("[…]") {
                match rest.find(piece.trim()) {
                    Some(at) => rest = &rest[at + piece.trim().len()..],
                    None => {
                        wrong.push(format!("line {}: {} does not say {piece:?}", rule.line, law.place));
                        break;
                    }
                }
            }
        }
    }
    wrong
}

#[test]
fn every_quote_is_in_the_law() {
    let wrong = wrong_quotes(&book());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The examples in the documents run.
#[test]
fn documents() {
    let blocks = |text: &'static str, kind: &str| -> Vec<&str> {
        let parts = text.split("```").skip(1).step_by(2);
        parts.filter_map(|part| part.strip_prefix(kind)?.strip_prefix('\n')).collect()
    };
    let (readme, language) = (include_str!("../README.md"), include_str!("../docs/language.md"));
    let rules = blocks(language, "rules");
    assert_eq!(rules.len(), 2);
    for text in rules {
        let wrong = wrong_quotes(&Book::parse(text).unwrap());
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    let book = book();
    assert!(readme.contains(&format!("alt=\"{} rules with their article\"", book.rules.len())));
    // The rule in the readme is one of the rules.
    for text in blocks(readme, "rules") {
        assert!(capitallens::RULES.contains(text), "{text}");
    }
    for text in blocks(language, "deal").iter().chain(&blocks(readme, "deal")) {
        price(&book, &book.deal(text).unwrap()).unwrap();
    }
}

/// The numbers in a text, such as 20, 0.05 and 1.5 in "20 % of 0,05 or 1.5".
fn numbers(text: &str) -> Vec<String> {
    let text = text.replace(',', ".").replace('_', "");
    let numbers = text.split(|c: char| !c.is_ascii_digit() && c != '.');
    numbers.map(|n| n.trim_matches('.').to_string()).filter(|n| !n.is_empty()).collect()
}

/// A number in a rule comes from the articles that the rule cites, or its note explains it.
#[test]
fn every_number_is_in_the_law() {
    let mut wrong = vec![];
    for rule in &book().rules {
        let mut source = numbers(&rule.note);
        for law in &rule.law {
            source.extend(numbers(law::article(&law.place).unwrap()));
        }
        for number in numbers(&format!("{} {}", rule.when_text, rule.value_text)) {
            // 0% and 100%, and the numbers in names such as step3.
            if !["0", "1", "100"].contains(&number.as_str()) && !source.contains(&number) {
                wrong.push(format!("line {}: {} has {number}: {}", rule.line, rule.title, rule.value_text));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
