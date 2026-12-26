//! Applies the rules to a deal, and remembers every step.

use crate::language::*;
use anyhow::{Result, bail, ensure};
use serde::Serialize;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

#[derive(Clone, Debug, Serialize)]
pub struct Step {
    pub name: usize,
    pub value: Value,
    /// The value as people read it.
    pub shown: String,
    /// The derivative, the group or the other inputs that this step is about.
    pub of: String,
    /// The rule that gave the value. Inputs have none.
    pub rule: Option<usize>,
    /// The steps that the rule used, in the order of its text.
    pub uses: Vec<usize>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Scope {
    trades: Arc<[usize]>,
    /// Index of the inputs that replace those of the deal.
    inputs: usize,
}

pub struct Run<'a> {
    pub book: &'a Book,
    deal: &'a Deal,
    pub steps: Vec<Step>,
    /// The inputs that any rule looked at, each with its derivative.
    pub read: BTreeSet<(Option<usize>, usize)>,
    known: HashMap<(usize, Scope), usize>,
    open: Vec<(usize, Scope)>,
    replaced: Vec<HashMap<usize, Value>>,
    year: Option<usize>,
}

impl<'a> Run<'a> {
    pub fn new(book: &'a Book, deal: &'a Deal) -> Self {
        Run {
            book,
            deal,
            steps: vec![],
            read: BTreeSet::new(),
            known: HashMap::new(),
            open: vec![],
            replaced: vec![HashMap::new()],
            year: book.find("year"),
        }
    }

    /// The step that has the value of a name for the whole deal.
    pub fn step(&mut self, id: &str) -> Result<usize> {
        let Some(name) = self.book.find(id) else { bail!("nothing is called {id}") };
        self.name(name, &self.whole(0))
    }

    pub fn value(&mut self, id: &str) -> Result<Value> {
        let step = self.step(id)?;
        Ok(self.steps[step].value.clone())
    }

    /// An input as it is written in a deal, and whether the deal has it or the rules assume it.
    pub fn written(&mut self, trade: Option<usize>, name: usize) -> Result<(String, bool)> {
        let trades: Arc<[usize]> = trade.map_or(self.whole(0).trades, |trade| [trade].into());
        let step = self.name(name, &Scope { trades, inputs: 0 })?;
        let given = trade.map_or(&self.deal.values, |trade| &self.deal.trades[trade]).contains_key(&name);
        Ok((written(&self.steps[step].value, self.book.names[name].unit), given))
    }

    pub fn number(&mut self, id: &str) -> Result<f64> {
        match self.value(id)? {
            Value::Number(number) => Ok(number),
            _ => bail!("{id} is not a number"),
        }
    }

    /// Whether a proposed change makes sense for this deal, and the deal after it.
    pub fn moved(&mut self, change: &Move) -> Result<Option<Deal>> {
        let scope = self.whole(0);
        if let Some(when) = &change.when
            && !self.truth(when, &scope, &mut vec![])?
        {
            return Ok(None);
        }
        let mut deal = self.deal.clone();
        for (name, expr) in &change.set {
            deal.values.insert(*name, self.evaluate(expr, &scope, &mut vec![])?);
        }
        Ok(Some(deal))
    }

    fn whole(&self, inputs: usize) -> Scope {
        Scope { trades: (0..self.deal.trades.len()).collect(), inputs }
    }

    fn name(&mut self, name: usize, scope: &Scope) -> Result<usize> {
        let book = self.book;
        let known = &book.names[name];
        let scope = match known.level {
            Level::Deal => self.whole(scope.inputs),
            Level::Group => scope.clone(),
            Level::Trade if scope.trades.len() == 1 => scope.clone(),
            // A group has what all of its derivatives have in common.
            Level::Trade => {
                let mut steps = vec![];
                for &trade in scope.trades.iter() {
                    steps.push(self.name(name, &Scope { trades: [trade].into(), ..scope.clone() })?);
                }
                let Some(&first) = steps.first() else { bail!("{}: the deal has no derivatives", known.id) };
                ensure!(
                    steps.iter().all(|&step| self.steps[step].value == self.steps[first].value),
                    "{} is not the same in the whole group",
                    known.id
                );
                return Ok(first);
            }
        };
        let key = (name, scope);
        if let Some(&step) = self.known.get(&key) {
            return Ok(step);
        }
        ensure!(!self.open.contains(&key) && self.open.len() < 200, "{} depends on itself", known.id);
        self.open.push(key.clone());
        let mut uses = vec![];
        let (value, rule) = if known.input {
            (self.input(name, &key.1, &mut uses)?, None)
        } else {
            let (value, rule) = self.apply(name, &key.1, &mut uses)?;
            (value, Some(rule))
        };
        self.open.pop();
        if let Value::Number(number) = value {
            ensure!(number.is_finite(), "{} can't be calculated from these inputs", known.label);
        }
        self.steps.push(Step {
            name,
            shown: shown(&value, known),
            value,
            of: self.describe(known.level, &key.1),
            rule,
            uses,
        });
        self.known.insert(key, self.steps.len() - 1);
        Ok(self.steps.len() - 1)
    }

    fn input(&mut self, name: usize, scope: &Scope, uses: &mut Vec<usize>) -> Result<Value> {
        if let Some(value) = self.replaced[scope.inputs].get(&name) {
            return Ok(value.clone());
        }
        let known = &self.book.names[name];
        self.read.insert(((known.level == Level::Trade).then(|| scope.trades[0]), name));
        let given = match known.level {
            Level::Trade => self.deal.trades[scope.trades[0]].get(&name),
            _ => self.deal.values.get(&name),
        };
        match (given, &known.default) {
            (Some(value), _) => Ok(value.clone()),
            (None, Some(default)) => self.evaluate(default, scope, uses),
            (None, None) => bail!("{} is missing ({})", known.label, known.id),
        }
    }

    /// The first rule that is in force and whose condition is true.
    fn apply(&mut self, name: usize, scope: &Scope, uses: &mut Vec<usize>) -> Result<(Value, usize)> {
        let book = self.book;
        for &i in &book.rules_of[name] {
            let rule = &book.rules[i];
            if (rule.from.is_some() || rule.until.is_some()) && !self.in_force(rule, scope)? {
                continue;
            }
            uses.clear();
            if let Some(when) = &rule.when
                && !self.truth(when, scope, uses)?
            {
                continue;
            }
            let conditions = std::mem::take(uses);
            let value = self.evaluate(&rule.value, scope, uses)?;
            for step in conditions {
                if !uses.contains(&step) {
                    uses.push(step);
                }
            }
            return Ok((value, i));
        }
        bail!("no rule says what {} is for this deal", book.names[name].label)
    }

    /// A year stands for its middle, so that a floor that ends on 30 December counts in that year.
    fn in_force(&mut self, rule: &Rule, scope: &Scope) -> Result<bool> {
        let Some(year) = self.year else { return Ok(true) };
        let step = self.name(year, scope)?;
        let Value::Number(year) = self.steps[step].value else { bail!("the year is not a number") };
        let day = (year as u16, 6, 30);
        Ok(rule.from.is_none_or(|from| from <= day) && rule.until.is_none_or(|until| day <= until))
    }

    fn describe(&self, level: Level, scope: &Scope) -> String {
        let mut parts = vec![];
        if level != Level::Deal && scope.trades.len() < self.deal.trades.len() {
            let numbers: Vec<_> = scope.trades.iter().map(|trade| (trade + 1).to_string()).collect();
            parts.push(format!("derivative {}", numbers.join(", ")));
        }
        let mut replaced: Vec<_> = self.replaced[scope.inputs].iter().collect();
        replaced.sort_by_key(|(name, _)| **name);
        for (name, value) in replaced {
            let name = &self.book.names[*name];
            parts.push(format!("if {} = {}", name.label.to_lowercase(), shown(value, name)));
        }
        parts.join(", ")
    }

    fn truth(&mut self, expr: &Expr, scope: &Scope, uses: &mut Vec<usize>) -> Result<bool> {
        match self.evaluate(expr, scope, uses)? {
            Value::Truth(truth) => Ok(truth),
            _ => bail!("{}: expected yes or no", self.here()),
        }
    }

    fn quantity(&mut self, expr: &Expr, scope: &Scope, uses: &mut Vec<usize>) -> Result<f64> {
        match self.evaluate(expr, scope, uses)? {
            Value::Number(number) => Ok(number),
            _ => bail!("{}: expected a number", self.here()),
        }
    }

    fn here(&self) -> &str {
        self.open.last().map_or("the change", |(name, _)| &self.book.names[*name].id)
    }

    fn evaluate(&mut self, expr: &Expr, scope: &Scope, uses: &mut Vec<usize>) -> Result<Value> {
        use Operator::*;
        let value = match expr {
            Expr::Constant(value) => value.clone(),
            Expr::Name(name) => {
                let step = self.name(*name, scope)?;
                if !uses.contains(&step) {
                    uses.push(step);
                }
                self.steps[step].value.clone()
            }
            Expr::Not(inner) => Value::Truth(!self.truth(inner, scope, uses)?),
            Expr::Negative(inner) => Value::Number(-self.quantity(inner, scope, uses)?),
            Expr::Pair(And, left, right) => {
                Value::Truth(self.truth(left, scope, uses)? && self.truth(right, scope, uses)?)
            }
            Expr::Pair(Or, left, right) => {
                Value::Truth(self.truth(left, scope, uses)? || self.truth(right, scope, uses)?)
            }
            Expr::Pair(operator, left, right) => {
                let left = self.quantity(left, scope, uses)?;
                let right = self.quantity(right, scope, uses)?;
                match operator {
                    Add => Value::Number(left + right),
                    Subtract => Value::Number(left - right),
                    Multiply => Value::Number(left * right),
                    Divide => Value::Number(left / right),
                    Power => Value::Number(left.powf(right)),
                    Less => Value::Truth(left < right),
                    LessOrEqual => Value::Truth(left <= right),
                    More => Value::Truth(left > right),
                    MoreOrEqual => Value::Truth(left >= right),
                    Equal => Value::Truth(left == right),
                    And | Or => unreachable!("handled above"),
                }
            }
            Expr::Call(function, arguments) => {
                let mut numbers = vec![];
                for argument in arguments {
                    numbers.push(self.quantity(argument, scope, uses)?);
                }
                let first = numbers[0];
                Value::Number(match function {
                    Function::Min => numbers.into_iter().fold(f64::INFINITY, f64::min),
                    Function::Max => numbers.into_iter().fold(f64::NEG_INFINITY, f64::max),
                    Function::Exp => first.exp(),
                    Function::Ln => first.ln(),
                    Function::Sqrt => first.sqrt(),
                    Function::Abs => first.abs(),
                    Function::Normal => normal(first),
                    Function::InverseNormal => inverse_normal(first),
                })
            }
            Expr::If(condition, yes, no) => {
                let chosen = if self.truth(condition, scope, uses)? { yes } else { no };
                self.evaluate(chosen, scope, uses)?
            }
            Expr::Is(name, words) => match self.evaluate(name, scope, uses)? {
                Value::Word(word) => Value::Truth(words.contains(&word)),
                _ => bail!("{}: only a choice can be compared with is", self.here()),
            },
            Expr::Table { by, rows, other } => {
                let by = self.evaluate(by, scope, uses)?;
                let row = rows.iter().find(|(key, _)| match (key, &by) {
                    // A little above the limit is still the limit: 0.55 can come out as 0.55000001.
                    (Key::UpTo(limit), Value::Number(number)) => *number <= limit + 1e-9,
                    (Key::Exactly(key), by) => key == by,
                    _ => false,
                });
                match (row, other) {
                    (Some((_, value)), _) => self.evaluate(value, scope, uses)?,
                    (None, Some(other)) => self.evaluate(other, scope, uses)?,
                    (None, None) => bail!("{}: the table has no row for {by:?}", self.here()),
                }
            }
            Expr::Sum { of, only, by } => Value::Number(self.sum(of, only.as_deref(), *by, scope, uses)?),
            Expr::With(inner, changes) => {
                let mut replaced = self.replaced[scope.inputs].clone();
                for (name, value) in changes {
                    replaced.insert(*name, self.evaluate(value, scope, uses)?);
                }
                let inputs = self.replaced.iter().position(|known| *known == replaced).unwrap_or_else(|| {
                    self.replaced.push(replaced);
                    self.replaced.len() - 1
                });
                self.evaluate(inner, &Scope { inputs, ..scope.clone() }, uses)?
            }
        };
        Ok(value)
    }

    fn sum(
        &mut self,
        of: &Expr,
        only: Option<&Expr>,
        by: Option<usize>,
        scope: &Scope,
        uses: &mut Vec<usize>,
    ) -> Result<f64> {
        let mut groups: Vec<(Option<Value>, Vec<usize>)> = vec![];
        for &trade in scope.trades.iter() {
            let one = Scope { trades: [trade].into(), ..scope.clone() };
            if let Some(only) = only
                && !self.truth(only, &one, &mut vec![])?
            {
                continue;
            }
            let shared = match by {
                Some(by) => {
                    let step = self.name(by, &one)?;
                    Some(self.steps[step].value.clone())
                }
                None => None,
            };
            match groups.iter_mut().find(|group| by.is_some() && group.0 == shared) {
                Some(group) => group.1.push(trade),
                None => groups.push((shared, vec![trade])),
            }
        }
        let mut sum = 0.0;
        for (_, trades) in groups {
            sum += self.quantity(of, &Scope { trades: trades.into(), ..scope.clone() }, uses)?;
        }
        Ok(sum)
    }
}

/// A value as people read it, such as 24.58%, 1.5 bn or AAA to AA−.
pub fn shown(value: &Value, name: &Name) -> String {
    match (value, name.unit) {
        (Value::Truth(true), _) => "yes".into(),
        (Value::Truth(false), _) => "no".into(),
        (Value::Word(word), _) => {
            name.choices.iter().find(|(key, _)| **key == **word).map_or(word.to_string(), |c| c.1.clone())
        }
        (Value::Number(number), Unit::Percent) => format!("{}%", decimals(number * 100.0, 2)),
        (Value::Number(number), Unit::Money) if number.abs() >= 1e9 => {
            format!("{} bn", decimals(number / 1e9, 2))
        }
        (Value::Number(number), Unit::Money) if number.abs() >= 1e6 => {
            format!("{} m", decimals(number / 1e6, 2))
        }
        (Value::Number(number), Unit::Money) => decimals(*number, 0),
        (Value::Number(number), Unit::Years) => {
            let years = decimals(*number, 2);
            if years == "1" { "1 year".into() } else { format!("{years} years") }
        }
        (Value::Number(number), _) if number.fract() == 0.0 && (1900.0..2200.0).contains(number) => {
            number.to_string() // a year
        }
        (Value::Number(number), _) => decimals(*number, 4),
    }
}

/// Rounded, with commas between thousands and without zeros at the end.
fn decimals(number: f64, places: usize) -> String {
    let text = format!("{:.places$}", number.abs());
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let groups: Vec<_> =
        whole.as_bytes().rchunks(3).rev().map(|group| String::from_utf8_lossy(group)).collect();
    let mut text = groups.join(",");
    let part = part.trim_end_matches('0');
    if !part.is_empty() {
        text = format!("{text}.{part}");
    }
    if number < 0.0 && text != "0" { format!("−{text}") } else { text }
}

/// The probability that a standard normal variable is at most `x`: G. West, "Better
/// approximations to cumulative normal functions", 2005. Right to 14 digits between −7 and 7.
pub fn normal(x: f64) -> f64 {
    let z = x.abs();
    if z > 37.0 {
        return if x > 0.0 { 1.0 } else { 0.0 };
    }
    let density = (-z * z / 2.0).exp();
    let tail = if z < 7.071_067_811_865_47 {
        let top = [
            3.526_249_659_989_11e-2,
            0.700_383_064_443_688,
            6.373_962_203_531_65,
            33.912_866_078_383,
            112.079_291_497_871,
            221.213_596_169_931,
            220.206_867_912_376,
        ];
        let bottom = [
            8.838_834_764_831_84e-2,
            1.755_667_163_182_64,
            16.064_177_579_207,
            86.780_732_202_946_1,
            296.564_248_779_674,
            637.333_633_378_831,
            793.826_512_519_948,
            440.413_735_824_752,
        ];
        let polynomial = |terms: &[f64]| terms.iter().fold(0.0, |sum, term| sum * z + term);
        density * polynomial(&top) / polynomial(&bottom)
    } else {
        let fraction = z + 1.0 / (z + 2.0 / (z + 3.0 / (z + 4.0 / (z + 0.65))));
        density / fraction / 2.506_628_274_631
    };
    if x > 0.0 { 1.0 - tail } else { tail }
}

/// P. Acklam's approximation, then two steps of Newton's method.
pub fn inverse_normal(p: f64) -> f64 {
    if !(p > 0.0 && p < 1.0) {
        return f64::NAN;
    }
    if p > 0.5 {
        return -inverse_normal(1.0 - p);
    }
    let mut x = if p < 0.02425 {
        let q = (-2.0 * p.ln()).sqrt();
        (((((-7.784_894_002_430_293e-3 * q - 0.322_396_458_041_136_5) * q - 2.400_758_277_161_838) * q
            - 2.549_732_539_343_734)
            * q
            + 4.374_664_141_464_968)
            * q
            + 2.938_163_982_698_783)
            / ((((7.784_695_709_041_462e-3 * q + 0.322_467_129_070_039_8) * q + 2.445_134_137_142_996) * q
                + 3.754_408_661_907_416)
                * q
                + 1.0)
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((-39.696_830_286_653_76 * r + 220.946_098_424_520_5) * r - 275.928_510_446_968_7) * r
            + 138.357_751_867_269)
            * r
            - 30.664_798_066_147_16)
            * r
            + 2.506_628_277_459_239)
            * q
            / (((((-54.476_098_798_224_06 * r + 161.585_836_858_040_9) * r - 155.698_979_859_886_6) * r
                + 66.801_311_887_719_72)
                * r
                - 13.280_681_552_885_72)
                * r
                + 1.0)
    };
    for _ in 0..2 {
        let density = (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
        x -= (normal(x) - p) / density;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_distribution() {
        // From tables with 15 digits.
        for (x, p) in
            [(0.0, 0.5), (1.0, 0.841344746068543), (-3.0, 0.00134989803163009), (-8.0, 6.22096057427178e-16)]
        {
            let exact = if x < -7.0 { 1e-7 } else { 1e-12 };
            assert!((normal(x) / p - 1.0).abs() < exact, "{x}: {}", normal(x));
        }
        assert!((inverse_normal(0.999) - 3.090_232_306_167_81).abs() < 1e-9);
        for p in [1e-9, 0.0003, 0.02, 0.3, 0.5, 0.9, 0.999_9] {
            assert!((normal(inverse_normal(p)) / p - 1.0).abs() < 1e-9, "{p}");
        }
    }

    #[test]
    fn values_read_well() {
        assert_eq!(decimals(1_234_567.0, 0), "1,234,567");
        assert_eq!(decimals(-24.580, 2), "−24.58");
        assert_eq!(decimals(-0.001, 2), "0");
    }
}
