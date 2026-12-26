//! The language of the rules and of the deals. `docs/language.md` describes it.

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};

/// Year, month, day.
pub type Date = (u16, u8, u8);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Number(f64),
    Truth(bool),
    /// A choice, or a free text such as a currency.
    Word(Arc<str>),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Percent,
    Money,
    Years,
    Number,
    YesOrNo,
    Text,
    Choice,
}

/// What a name belongs to: the whole deal, one derivative, or a group of derivatives.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Deal,
    Trade,
    Group,
}

#[derive(Debug, Serialize)]
pub struct Name {
    pub id: String,
    pub label: String,
    pub unit: Unit,
    pub choices: Vec<(String, String)>,
    pub level: Level,
    pub help: String,
    /// The heading above an input.
    pub section: String,
    #[serde(skip)]
    pub default: Option<Expr>,
    pub input: bool,
}

#[derive(Debug, Serialize)]
pub struct Citation {
    /// Such as `CRR 122(2)`.
    pub place: String,
    /// Words of that article. `[…]` marks what is left out.
    pub quote: String,
}

#[derive(Debug, Serialize)]
pub struct Rule {
    pub name: usize,
    pub title: String,
    pub law: Vec<Citation>,
    pub note: String,
    pub from: Option<Date>,
    pub until: Option<Date>,
    /// The condition and the value as they are written.
    pub when_text: String,
    pub value_text: String,
    pub line: usize,
    #[serde(skip)]
    pub when: Option<Expr>,
    #[serde(skip)]
    pub value: Expr,
}

/// A change to a deal that somebody could propose.
#[derive(Debug, Serialize)]
pub struct Move {
    pub title: String,
    pub note: String,
    #[serde(skip)]
    pub when: Option<Expr>,
    #[serde(skip)]
    pub set: Vec<(usize, Expr)>,
}

#[derive(Debug, Serialize)]
pub struct Book {
    pub names: Vec<Name>,
    pub rules: Vec<Rule>,
    pub moves: Vec<Move>,
    #[serde(skip)]
    index: HashMap<String, usize>,
    /// The rules of each name, in the order of the text.
    #[serde(skip)]
    pub rules_of: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Default)]
pub struct Deal {
    pub title: String,
    pub values: HashMap<usize, Value>,
    pub trades: Vec<HashMap<usize, Value>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Less,
    LessOrEqual,
    More,
    MoreOrEqual,
    Equal,
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Function {
    Min,
    Max,
    Exp,
    Ln,
    Sqrt,
    Abs,
    /// The normal distribution, `N`, and its inverse, `G`.
    Normal,
    InverseNormal,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Constant(Value),
    Name(usize),
    Not(Box<Expr>),
    Negative(Box<Expr>),
    Pair(Operator, Box<Expr>, Box<Expr>),
    Call(Function, Vec<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Is(Box<Expr>, Vec<Arc<str>>),
    Table {
        by: Box<Expr>,
        rows: Vec<(Key, Expr)>,
        other: Option<Box<Expr>>,
    },
    /// The sum of an expression over derivatives, or over groups that share a value.
    Sum {
        of: Box<Expr>,
        only: Option<Box<Expr>>,
        by: Option<usize>,
    },
    /// The same rules, with other inputs.
    With(Box<Expr>, Vec<(usize, Expr)>),
}

#[derive(Clone, Debug)]
pub enum Key {
    UpTo(f64),
    Exactly(Value),
}

impl Book {
    pub fn find(&self, id: &str) -> Option<usize> {
        self.index.get(id).copied()
    }

    pub fn parse(text: &str) -> Result<Book> {
        let tokens = tokens(text)?;
        let mut book =
            Book { names: vec![], rules: vec![], moves: vec![], index: HashMap::new(), rules_of: vec![] };
        // Names first, because a rule can use a name that comes later.
        let mut reader = Reader { text, tokens: &tokens, at: 0, book: &book };
        let mut declared = Vec::new();
        let mut section = String::new();
        while !reader.ended() {
            let line = reader.line();
            let word = reader.word()?;
            match word.as_str() {
                "section" => section = reader.quoted()?,
                "input" | "result" => {
                    let name = reader
                        .declaration(word == "input", &section)
                        .with_context(|| format!("line {line}"))?;
                    declared.push((line, name));
                }
                "rule" | "move" => {}
                other => bail!("line {line}: expected section, input, result, rule or move, not {other}"),
            }
            reader.skip_statement();
        }
        for (line, name) in declared {
            ensure!(
                book.index.insert(name.id.clone(), book.names.len()).is_none(),
                "line {line}: {} is declared twice",
                name.id
            );
            book.names.push(name);
        }

        let mut reader = Reader { text, tokens: &tokens, at: 0, book: &book };
        let (mut rules, mut moves, mut defaults) = (vec![], vec![], vec![]);
        while !reader.ended() {
            let line = reader.line();
            match reader.word()?.as_str() {
                "rule" => rules.push(reader.rule(line).with_context(|| format!("line {line}"))?),
                "move" => moves.push(reader.movement().with_context(|| format!("line {line}"))?),
                "input" => defaults.push(reader.default().with_context(|| format!("line {line}"))?),
                _ => {}
            }
            reader.skip_statement();
        }
        for (name, default) in defaults {
            book.names[name].default = default;
        }
        book.rules_of = vec![vec![]; book.names.len()];
        for (i, rule) in rules.iter().enumerate() {
            book.rules_of[rule.name].push(i);
        }
        if let Some(i) = (0..book.names.len()).find(|&i| !book.names[i].input && book.rules_of[i].is_empty())
        {
            bail!("the result {} has no rule", book.names[i].id);
        }
        book.rules = rules;
        book.moves = moves;
        Ok(book)
    }

    /// Lines such as `years = 5`. Each line `trade` starts a derivative.
    pub fn deal(&self, text: &str) -> Result<Deal> {
        let mut deal = Deal::default();
        for (number, line) in text.lines().enumerate() {
            let mut read = || -> Result<()> {
                let tokens = tokens(line)?;
                let mut reader = Reader { text: line, tokens: &tokens, at: 0, book: self };
                if reader.ended() {
                    return Ok(());
                }
                match reader.peek() {
                    Token::Word(word) if word == "deal" => {
                        reader.at += 1;
                        deal.title = reader.quoted()?;
                    }
                    Token::Word(word) if word == "trade" => {
                        reader.at += 1;
                        deal.trades.push(HashMap::new());
                    }
                    _ => {
                        let name = reader.name()?;
                        let known = &self.names[name];
                        ensure!(known.input, "{} is a result of the rules, not an input", known.id);
                        reader.sign("=")?;
                        let value = reader.constant(name)?;
                        let to = if known.level == Level::Trade {
                            deal.trades.last_mut().with_context(|| {
                                format!("{} belongs to a derivative, below a line trade", known.id)
                            })?
                        } else {
                            &mut deal.values
                        };
                        to.insert(name, value);
                    }
                }
                ensure!(reader.ended(), "unexpected {}", reader.peek());
                Ok(())
            };
            read().with_context(|| format!("line {}", number + 1))?;
        }
        Ok(deal)
    }

    pub fn write(&self, deal: &Deal) -> String {
        let mut lines = vec![];
        if !deal.title.is_empty() {
            lines.push(format!("deal \"{}\"", deal.title));
        }
        let mut values = |values: &HashMap<usize, Value>| {
            for (i, name) in self.names.iter().enumerate() {
                if let Some(value) = values.get(&i) {
                    lines.push(format!("{} = {}", name.id, written(value, name.unit)));
                }
            }
        };
        values(&deal.values);
        let trades: Vec<_> = deal
            .trades
            .iter()
            .map(|trade| {
                let trade = Deal { values: trade.clone(), ..Deal::default() };
                format!("\ntrade\n{}", self.write(&trade))
            })
            .collect();
        let mut text = lines.join("\n") + "\n";
        text.extend(trades);
        text
    }
}

/// A value in the notation of a deal.
pub fn written(value: &Value, unit: Unit) -> String {
    match value {
        Value::Truth(true) => "yes".into(),
        Value::Truth(false) => "no".into(),
        Value::Word(word) if unit == Unit::Text => format!("\"{word}\""),
        Value::Word(word) => word.to_string(),
        // Ten decimals hide what binary fractions add, such as 28.999999999999996%.
        Value::Number(number) if unit == Unit::Percent => {
            format!("{}%", (number * 1e12).round() / 1e10)
        }
        Value::Number(number) => {
            for (size, suffix) in [(1e9, "bn"), (1e6, "m")] {
                let short = number / size;
                if short.abs() >= 1.0 && (short * 1000.0).fract() == 0.0 {
                    return format!("{short}{suffix}");
                }
            }
            number.to_string()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Quoted(String),
    Number(f64),
    Date(Date),
    Sign(&'static str),
    End,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Token::Word(word) => write!(f, "{word}"),
            Token::Quoted(text) => write!(f, "\"{text}\""),
            Token::Number(number) => write!(f, "{number}"),
            Token::Date((y, m, d)) => write!(f, "{y}-{m:02}-{d:02}"),
            Token::Sign(sign) => write!(f, "{sign}"),
            Token::End => write!(f, "the end"),
        }
    }
}

struct Placed {
    token: Token,
    line: usize,
    start: usize,
    end: usize,
}

const SIGNS: [&str; 18] =
    ["<=", ">=", "+", "-", "*", "/", "^", "(", ")", ",", ":", "|", "<", ">", "=", "[", "]", "."];

fn tokens(text: &str) -> Result<Vec<Placed>> {
    let mut found = Vec::new();
    let (mut at, mut line) = (0, 1);
    while let Some(first) = text[at..].chars().next() {
        let rest = &text[at..];
        let start = at;
        let first_line = line;
        let token = if first.is_whitespace() {
            line += usize::from(first == '\n');
            at += first.len_utf8();
            continue;
        } else if first == '#' {
            at += rest.find('\n').unwrap_or(rest.len());
            continue;
        } else if first == '"' {
            let end = rest[1..].find('"').with_context(|| format!("line {line}: a \" is never closed"))?;
            let quoted = &rest[1..end + 1];
            line += quoted.matches('\n').count();
            at += end + 2;
            Token::Quoted(quoted.split_whitespace().collect::<Vec<_>>().join(" "))
        } else if first.is_ascii_digit() {
            let length = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_')))
                .unwrap_or(rest.len());
            match date(rest) {
                Some(date) => {
                    at += 10;
                    Token::Date(date)
                }
                None => {
                    let written = rest[..length].replace('_', "");
                    let digits = written.trim_end_matches(|c: char| c.is_ascii_alphabetic());
                    let (mut size, percent) = match &written[digits.len()..] {
                        "" => (1.0, rest[length..].starts_with('%')),
                        "k" => (1e3, false),
                        "m" => (1e6, false),
                        "bn" => (1e9, false),
                        other => bail!("line {line}: {other} after a number can only be k, m, bn or %"),
                    };
                    if percent {
                        size = 0.01;
                    }
                    at += length + usize::from(percent);
                    let number: f64 =
                        digits.parse().map_err(|_| anyhow!("line {line}: {written} is not a number"))?;
                    // Division keeps 14% equal to 0.14.
                    Token::Number(if percent { number / 100.0 } else { number * size })
                }
            }
        } else if first.is_alphabetic() || first == '_' {
            let length = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
            at += length;
            Token::Word(rest[..length].into())
        } else {
            let sign = SIGNS
                .into_iter()
                .find(|sign| rest.starts_with(sign))
                .with_context(|| format!("line {line}: unexpected {first}"))?;
            at += sign.len();
            Token::Sign(sign)
        };
        found.push(Placed { token, line: first_line, start, end: at });
    }
    Ok(found)
}

fn date(text: &str) -> Option<Date> {
    let text = text.get(..10)?;
    let mut parts = text.split('-');
    let date = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    (parts.next().is_none() && text.as_bytes()[4] == b'-' && text.as_bytes()[7] == b'-').then_some(date)
}

struct Reader<'a> {
    text: &'a str,
    tokens: &'a [Placed],
    at: usize,
    book: &'a Book,
}

const STATEMENTS: [&str; 5] = ["section", "input", "result", "rule", "move"];
const PROPERTIES: [&str; 9] = ["law", "quote", "note", "from", "until", "when", "value", "set", "help"];

type Choices<'a> = Option<&'a [(String, String)]>;

impl<'a> Reader<'a> {
    fn ended(&self) -> bool {
        self.at >= self.tokens.len()
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.at).map_or(&Token::End, |placed| &placed.token)
    }

    fn line(&self) -> usize {
        self.tokens.get(self.at).or(self.tokens.last()).map_or(1, |placed| placed.line)
    }

    fn next(&mut self) -> Token {
        let token = self.peek().clone();
        self.at += 1;
        token
    }

    fn is_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Word(found) if found == word)
    }

    fn take_word(&mut self, word: &str) -> bool {
        let found = self.is_word(word);
        self.at += usize::from(found);
        found
    }

    fn take(&mut self, sign: &str) -> bool {
        let found = matches!(self.peek(), Token::Sign(found) if *found == sign);
        self.at += usize::from(found);
        found
    }

    fn sign(&mut self, sign: &str) -> Result<()> {
        ensure!(self.take(sign), "expected {sign} before {}", self.peek());
        Ok(())
    }

    fn word(&mut self) -> Result<String> {
        match self.next() {
            Token::Word(word) => Ok(word),
            other => bail!("expected a word, not {other}"),
        }
    }

    fn quoted(&mut self) -> Result<String> {
        match self.next() {
            Token::Quoted(text) => Ok(text),
            other => bail!("expected a text between \", not {other}"),
        }
    }

    fn name(&mut self) -> Result<usize> {
        let word = self.word()?;
        self.book.find(&word).with_context(|| format!("nothing is called {word}"))
    }

    fn skip_statement(&mut self) {
        while !self.ended()
            && !matches!(self.peek(), Token::Word(word) if STATEMENTS.contains(&word.as_str()))
        {
            self.at += 1;
        }
    }

    /// A property starts a line inside a statement.
    fn property(&mut self) -> Option<String> {
        match self.peek() {
            Token::Word(word) if PROPERTIES.contains(&word.as_str()) => {
                let word = word.clone();
                self.at += 1;
                Some(word)
            }
            _ => None,
        }
    }

    fn declaration(&mut self, input: bool, section: &str) -> Result<Name> {
        let id = self.word()?;
        let label = self.quoted()?;
        let mut choices = vec![];
        let unit = match self.word()?.as_str() {
            "percent" => Unit::Percent,
            "money" => Unit::Money,
            "years" => Unit::Years,
            "number" => Unit::Number,
            "yes_or_no" => Unit::YesOrNo,
            "text" => Unit::Text,
            "one" => {
                ensure!(self.word()? == "of", "expected one of");
                loop {
                    choices.push((self.word()?, self.quoted()?));
                    if !self.take(",") {
                        break;
                    }
                }
                Unit::Choice
            }
            other => bail!("{other} is not percent, money, years, number, yes_or_no, text or one of"),
        };
        let level = match self.take_word("each") {
            false => Level::Deal,
            true => match self.word()?.as_str() {
                "trade" => Level::Trade,
                "group" => Level::Group,
                other => bail!("expected each trade or each group, not each {other}"),
            },
        };
        // The default is read later, when all names are known.
        while !self.ended() && !self.is_word("help") && !self.at_statement() {
            self.at += 1;
        }
        let help = if self.take_word("help") { self.quoted()? } else { String::new() };
        Ok(Name { id, label, unit, choices, level, help, section: section.into(), default: None, input })
    }

    fn at_statement(&self) -> bool {
        matches!(self.peek(), Token::Word(word) if STATEMENTS.contains(&word.as_str()))
    }

    fn default(&mut self) -> Result<(usize, Option<Expr>)> {
        let name = self.name()?;
        while !self.ended() && !self.is_word("default") && !self.at_statement() {
            self.at += 1;
        }
        let default = match self.take_word("default") {
            true => Some(self.typed(name)?),
            false => None,
        };
        Ok((name, default))
    }

    fn rule(&mut self, line: usize) -> Result<Rule> {
        let name = self.name()?;
        ensure!(!self.book.names[name].input, "{} is an input", self.book.names[name].id);
        let title = self.quoted()?;
        let mut law: Vec<Citation> = vec![];
        let (mut note, mut from, mut until) = (String::new(), None, None);
        let (mut when, mut when_text, mut value, mut value_text) = (None, String::new(), None, String::new());
        while let Some(property) = self.property() {
            let start = self.tokens.get(self.at).map_or(0, |placed| placed.start);
            match property.as_str() {
                "law" => law.push(Citation { place: self.quoted()?, quote: String::new() }),
                "quote" => law.last_mut().context("a quote comes after its law")?.quote = self.quoted()?,
                "note" => note = self.quoted()?,
                "from" => from = Some(self.date()?),
                "until" => until = Some(self.date()?),
                "when" => {
                    when = Some(self.expression(None)?);
                    when_text = self.written_since(start);
                }
                "value" => {
                    value = Some(self.typed(name)?);
                    value_text = self.written_since(start);
                }
                other => bail!("a rule has no {other}"),
            }
        }
        ensure!(self.ended() || self.at_statement(), "unexpected {}", self.peek());
        ensure!(!law.is_empty() || !note.is_empty(), "a rule needs a law, or a note that explains it");
        let value = value.context("a rule needs a value")?;
        Ok(Rule { name, title, law, note, from, until, when_text, value_text, line, when, value })
    }

    fn movement(&mut self) -> Result<Move> {
        let title = self.quoted()?;
        let (mut note, mut when, mut set) = (String::new(), None, vec![]);
        while let Some(property) = self.property() {
            match property.as_str() {
                "note" => note = self.quoted()?,
                "when" => when = Some(self.expression(None)?),
                "set" => set = self.changes()?,
                other => bail!("a move has no {other}"),
            }
        }
        ensure!(self.ended() || self.at_statement(), "unexpected {}", self.peek());
        ensure!(!set.is_empty(), "a move needs set");
        Ok(Move { title, note, when, set })
    }

    /// Such as `years = 3, rating = step3`.
    fn changes(&mut self) -> Result<Vec<(usize, Expr)>> {
        let mut set = vec![];
        loop {
            let name = self.name()?;
            ensure!(self.book.names[name].input, "{} is not an input", self.book.names[name].id);
            self.sign("=")?;
            set.push((name, self.typed(name)?));
            if !self.take(",") {
                return Ok(set);
            }
        }
    }

    fn written_since(&self, start: usize) -> String {
        let end = self.tokens[self.at - 1].end;
        self.text[start..end].split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn date(&mut self) -> Result<Date> {
        match self.next() {
            Token::Date(date) => Ok(date),
            other => bail!("expected a date such as 2027-12-30, not {other}"),
        }
    }

    /// An expression whose value belongs to a name, so that its choices can be written as words.
    fn typed(&mut self, name: usize) -> Result<Expr> {
        let book = self.book;
        let name = &book.names[name];
        match name.unit {
            Unit::Text => match self.next() {
                Token::Word(text) | Token::Quoted(text) => Ok(Expr::Constant(Value::Word(text.into()))),
                other => bail!("expected a text, not {other}"),
            },
            Unit::Choice => self.expression(Some(&name.choices)),
            _ => self.expression(None),
        }
    }

    fn constant(&mut self, name: usize) -> Result<Value> {
        fn fold(expr: Expr) -> Option<Value> {
            match expr {
                Expr::Constant(value) => Some(value),
                Expr::Negative(inner) => match fold(*inner)? {
                    Value::Number(number) => Some(Value::Number(-number)),
                    _ => None,
                },
                _ => None,
            }
        }
        let known = &self.book.names[name];
        let value = fold(self.typed(name)?).with_context(|| format!("{} needs a plain value", known.id))?;
        let fits = match known.unit {
            Unit::YesOrNo => matches!(value, Value::Truth(_)),
            Unit::Text | Unit::Choice => matches!(value, Value::Word(_)),
            _ => matches!(value, Value::Number(_)),
        };
        ensure!(fits, "{} is a different kind of value", known.id);
        Ok(value)
    }

    fn expression(&mut self, choices: Choices<'a>) -> Result<Expr> {
        let mut expr = self.binary(0, choices)?;
        while self.take_word("with") {
            self.sign("(")?;
            expr = Expr::With(Box::new(expr), self.changes()?);
            self.sign(")")?;
        }
        Ok(expr)
    }

    fn operator(&self, level: usize) -> Option<Operator> {
        use Operator::*;
        let found = match self.peek() {
            Token::Word(word) if word == "or" => (0, Or),
            Token::Word(word) if word == "and" => (1, And),
            Token::Sign("<") => (2, Less),
            Token::Sign("<=") => (2, LessOrEqual),
            Token::Sign(">") => (2, More),
            Token::Sign(">=") => (2, MoreOrEqual),
            Token::Sign("=") => (2, Equal),
            Token::Sign("+") => (3, Add),
            Token::Sign("-") => (3, Subtract),
            Token::Sign("*") => (4, Multiply),
            Token::Sign("/") => (4, Divide),
            Token::Sign("^") => (5, Power),
            _ => return None,
        };
        (found.0 == level).then_some(found.1)
    }

    fn binary(&mut self, level: usize, choices: Choices<'a>) -> Result<Expr> {
        if level > 5 {
            return self.unary(choices);
        }
        let mut left = self.binary(level + 1, choices)?;
        if level == 2 && self.take_word("is") {
            let not = self.take_word("not");
            let mut words: Vec<Arc<str>> = vec![self.word()?.into()];
            while self.take("|") {
                words.push(self.word()?.into());
            }
            let Expr::Name(name) = left else { bail!("only a name can be compared with is") };
            let name = &self.book.names[name];
            if let Some(word) = words.iter().find(|w| !name.choices.iter().any(|(key, _)| **key == ***w)) {
                bail!("{} is never {word}", name.id);
            }
            let is = Expr::Is(Box::new(left), words);
            return Ok(if not { Expr::Not(Box::new(is)) } else { is });
        }
        while let Some(operator) = self.operator(level) {
            self.at += 1;
            let right = self.binary(level + 1, choices)?;
            left = Expr::Pair(operator, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self, choices: Choices<'a>) -> Result<Expr> {
        if self.take("-") {
            return Ok(Expr::Negative(Box::new(self.binary(5, choices)?)));
        }
        if self.take("(") {
            let expr = self.expression(choices)?;
            self.sign(")")?;
            return Ok(expr);
        }
        let word = match self.next() {
            Token::Number(number) => return Ok(Expr::Constant(Value::Number(number))),
            Token::Word(word) => word,
            other => bail!("expected a value, not {other}"),
        };
        let function = match word.as_str() {
            "yes" => return Ok(Expr::Constant(Value::Truth(true))),
            "no" => return Ok(Expr::Constant(Value::Truth(false))),
            "not" => return Ok(Expr::Not(Box::new(self.binary(2, None)?))),
            "if" => {
                let condition = self.binary(0, None)?;
                ensure!(self.take_word("then"), "expected then before {}", self.peek());
                let yes = self.binary(0, choices)?;
                ensure!(self.take_word("else"), "expected else before {}", self.peek());
                return Ok(Expr::If(Box::new(condition), Box::new(yes), Box::new(self.binary(0, choices)?)));
            }
            "by" => return self.table(choices),
            "sum" => return self.sum(),
            "min" => Function::Min,
            "max" => Function::Max,
            "exp" => Function::Exp,
            "ln" => Function::Ln,
            "sqrt" => Function::Sqrt,
            "abs" => Function::Abs,
            "N" => Function::Normal,
            "G" => Function::InverseNormal,
            _ => {
                if choices.is_some_and(|choices| choices.iter().any(|(key, _)| *key == word)) {
                    return Ok(Expr::Constant(Value::Word(word.into())));
                }
                return self
                    .book
                    .find(&word)
                    .map(Expr::Name)
                    .with_context(|| format!("nothing is called {word}"));
            }
        };
        self.sign("(")?;
        let mut arguments = vec![self.expression(None)?];
        while self.take(",") {
            arguments.push(self.expression(None)?);
        }
        self.sign(")")?;
        let many = matches!(function, Function::Min | Function::Max);
        ensure!(many || arguments.len() == 1, "{word} takes one value");
        Ok(Expr::Call(function, arguments))
    }

    /// Such as `by rating (step1: 20%, step2: 50%, else 100%)` or `by share (to 50%: 30%, else 105%)`.
    fn table(&mut self, choices: Choices<'a>) -> Result<Expr> {
        let by = self.binary(3, None)?;
        let keys = match by {
            Expr::Name(name) => &self.book.names[name].choices[..],
            _ => &[],
        };
        self.sign("(")?;
        let (mut rows, mut other) = (vec![], None);
        loop {
            if self.take_word("else") {
                other = Some(Box::new(self.expression(choices)?));
                break;
            }
            let key = match (self.take_word("to"), self.next()) {
                (true, Token::Number(number)) => Key::UpTo(number),
                (false, Token::Number(number)) => Key::Exactly(Value::Number(number)),
                (false, Token::Word(word)) => {
                    ensure!(keys.iter().any(|(key, _)| *key == word), "{word} is not one of the choices");
                    Key::Exactly(Value::Word(word.into()))
                }
                (_, other) => bail!("expected a value of the table, not {other}"),
            };
            self.sign(":")?;
            rows.push((key, self.expression(choices)?));
            if !self.take(",") {
                break;
            }
        }
        self.sign(")")?;
        Ok(Expr::Table { by: Box::new(by), rows, other })
    }

    /// Such as `sum(position where ends <= 1)` or `sum(set_add_on by currency)`.
    fn sum(&mut self) -> Result<Expr> {
        self.sign("(")?;
        let of = Box::new(self.expression(None)?);
        let only = match self.take_word("where") {
            true => Some(Box::new(self.expression(None)?)),
            false => None,
        };
        let by = match self.take_word("by") {
            true => Some(self.name()?),
            false => None,
        };
        self.sign(")")?;
        Ok(Expr::Sum { of, only, by })
    }
}
