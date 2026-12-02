use fixed_decimal::Decimal;
use icu_locale::Locale;
use icu_plurals::{PluralCategory, PluralOperands, PluralRules};

pub type Args<'a> = &'a [(&'a str, &'a str)];

enum Node {
    Text(String),
    Argument(String),
    Pound,
    Plural {
        name: String,
        branches: Vec<(String, Vec<Node>)>,
    },
}

/// Formats an ICU MessageFormat string, supporting `{name}`, `{count, plural, ...}` and `#`.
/// A message this formatter cannot parse is returned as written.
pub fn format(locale: &str, message: &str, args: Args) -> String {
    if !message.contains(['{', '\'']) {
        return message.to_owned();
    }

    let Some(nodes) = Parser { rest: message }.nodes(false, false) else {
        tracing::warn!(message, "unsupported ICU message syntax");
        return message.to_owned();
    };

    let mut output = String::new();
    render(&nodes, &Context { locale, args }, None, &mut output);
    output
}

struct Context<'a> {
    locale: &'a str,
    args: Args<'a>,
}

fn render(nodes: &[Node], context: &Context, pound: Option<&str>, output: &mut String) {
    for node in nodes {
        match node {
            Node::Text(text) => output.push_str(text),
            Node::Pound => output.push_str(pound.unwrap_or("#")),
            Node::Argument(name) => match argument(context, name) {
                Some(value) => output.push_str(value),
                None => output.push_str(&format!("{{{name}}}")),
            },
            Node::Plural { name, branches } => {
                let Some(value) = argument(context, name) else {
                    output.push_str(&format!("{{{name}}}"));
                    continue;
                };

                render(
                    select_branch(branches, value, context.locale),
                    context,
                    Some(value),
                    output,
                );
            }
        }
    }
}

fn argument<'a>(context: &Context<'a>, name: &str) -> Option<&'a str> {
    context
        .args
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| *value)
}

fn select_branch<'a>(branches: &'a [(String, Vec<Node>)], value: &str, locale: &str) -> &'a [Node] {
    let find = |selector: &str| {
        branches
            .iter()
            .find(|(candidate, _)| candidate == selector)
            .map(|(_, nodes)| nodes.as_slice())
    };

    let exact = value.parse::<f64>().ok().and_then(|number| {
        branches.iter().find_map(|(selector, nodes)| {
            let expected = selector.strip_prefix('=')?.parse::<f64>().ok()?;
            (expected == number).then_some(nodes.as_slice())
        })
    });

    exact
        .or_else(|| find(category(value, locale)))
        .or_else(|| find("other"))
        .unwrap_or_default()
}

fn category(value: &str, locale: &str) -> &'static str {
    let locale = Locale::try_from_str(&locale.replace('_', "-")).unwrap_or(Locale::UNKNOWN);
    let (Ok(rules), Ok(number)) = (
        PluralRules::try_new_cardinal(locale.into()),
        Decimal::try_from_str(value),
    ) else {
        return "other";
    };

    match rules.category_for(PluralOperands::from(&number)) {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

struct Parser<'a> {
    rest: &'a str,
}

impl<'a> Parser<'a> {
    fn nodes(&mut self, in_plural: bool, nested: bool) -> Option<Vec<Node>> {
        let mut nodes = Vec::new();
        let mut text = String::new();

        loop {
            let Some(next) = self.peek() else {
                if nested {
                    return None;
                }
                break;
            };

            match next {
                '}' if nested => {
                    self.bump();
                    break;
                }
                '{' => {
                    self.bump();
                    flush(&mut text, &mut nodes);
                    nodes.push(self.argument()?);
                }
                '#' if in_plural => {
                    self.bump();
                    flush(&mut text, &mut nodes);
                    nodes.push(Node::Pound);
                }
                '\'' => self.apostrophe(in_plural, &mut text),
                _ => {
                    self.bump();
                    text.push(next);
                }
            }
        }

        flush(&mut text, &mut nodes);
        Some(nodes)
    }

    fn apostrophe(&mut self, in_plural: bool, text: &mut String) {
        self.bump();

        match self.peek() {
            Some('\'') => {
                self.bump();
                text.push('\'');
            }
            Some('{' | '}') => self.quoted(text),
            Some('#') if in_plural => self.quoted(text),
            _ => text.push('\''),
        }
    }

    fn quoted(&mut self, text: &mut String) {
        while let Some(next) = self.peek() {
            self.bump();

            if next != '\'' {
                text.push(next);
            } else if self.peek() == Some('\'') {
                self.bump();
                text.push('\'');
            } else {
                return;
            }
        }
    }

    fn argument(&mut self) -> Option<Node> {
        let name = self.take_until(&[',', '}'])?.trim().to_owned();

        if self.bump()? == '}' {
            return Some(Node::Argument(name));
        }

        if self.take_until(&[','])?.trim() != "plural" {
            return None;
        }
        self.bump();

        let mut branches = Vec::new();

        loop {
            self.rest = self.rest.trim_start();

            if self.peek()? == '}' {
                self.bump();
                return Some(Node::Plural { name, branches });
            }

            let selector = self.take_until(&['{'])?.trim().to_owned();
            self.bump();
            branches.push((selector, self.nodes(true, true)?));
        }
    }

    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let next = self.peek()?;
        self.rest = &self.rest[next.len_utf8()..];
        Some(next)
    }

    fn take_until(&mut self, delimiters: &[char]) -> Option<&'a str> {
        let end = self.rest.find(delimiters)?;
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        Some(taken)
    }
}

fn flush(text: &mut String, nodes: &mut Vec<Node>) {
    if !text.is_empty() {
        nodes.push(Node::Text(std::mem::take(text)));
    }
}
