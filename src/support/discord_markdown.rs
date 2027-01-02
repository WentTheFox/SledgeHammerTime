use std::collections::HashMap;
use std::sync::LazyLock;

use regex::{Captures, Regex};

/// The names Discord's mentions refer to, by ID
#[derive(Default)]
pub struct Mentions {
    pub channels: HashMap<String, String>,
    pub users: HashMap<String, String>,
    pub roles: HashMap<String, String>,
    pub guild_id: Option<String>,
}

struct Link {
    href: String,
    text: String,
}

struct Mention {
    kind: &'static str,
    name: String,
    url: Option<String>,
}

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern is valid")
}

static NAMED_ESCAPED_LINK: LazyLock<Regex> = LazyLock::new(|| regex(r"\[([^\]]*)\]\(<(https?://[^>]+)>\)"));
static ESCAPED_LINK: LazyLock<Regex> = LazyLock::new(|| regex(r"<(https?://[^>]+)>"));
static STANDARD_LINK: LazyLock<Regex> = LazyLock::new(|| regex(r"\[([^\]]+)\]\((https?://[^)]+)\)"));
static MENTION: LazyLock<Regex> = LazyLock::new(|| regex(r"<(@!?|#|@&)(\d+)>"));
static COMMAND_MENTION: LazyLock<Regex> = LazyLock::new(|| regex(r"</([^:]+):(\d+)>"));
static BLOCKQUOTE: LazyLock<Regex> = LazyLock::new(|| regex(r"(?m)(?:^>\s+.+$\n?)+"));
static BLOCKQUOTE_MARKER: LazyLock<Regex> = LazyLock::new(|| regex(r"^>\s+"));
static MUTED: LazyLock<Regex> = LazyLock::new(|| regex(r"(?m)^-#\s+(.+)$"));
static CODE_BLOCK: LazyLock<Regex> = LazyLock::new(|| regex(r"```([\s\S]*?)```"));
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| regex(r"`([^`]+)`"));
static HEADINGS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"(?m)^#{6}\s+(.+)$", "<h6>${1}</h6>"),
        (r"(?m)^#{5}\s+(.+)$", "<h5>${1}</h5>"),
        (r"(?m)^#{4}\s+(.+)$", "<h4>${1}</h4>"),
        (r"(?m)^#{3}\s+(.+)$", "<h3>${1}</h3>"),
        (r"(?m)^#{2}\s+(.+)$", "<h2>${1}</h2>"),
        (r"(?m)^#\s+(.+)$", "<h1>${1}</h1>"),
    ]
    .map(|(pattern, replacement)| (regex(pattern), replacement))
    .into()
});
static LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| regex(r"(?m)^[-*]\s+(.+)$"));
static LIST: LazyLock<Regex> = LazyLock::new(|| regex(r"(?s)(?:<li>.*?</li>\n?)+"));
static EMPHASIS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"(?s)\*{3}(.+?)\*{3}", "<strong><em>${1}</em></strong>"),
        (r"(?s)\*{2}(.+?)\*{2}", "<strong>${1}</strong>"),
        (r"(?s)\*(.+?)\*", "<em>${1}</em>"),
        (r"(?s)__(.+?)__", "<u>${1}</u>"),
        (r"(?s)_(.+?)_", "<em>${1}</em>"),
        (r"(?s)~~(.+?)~~", "<del>${1}</del>"),
    ]
    .map(|(pattern, replacement)| (regex(pattern), replacement))
    .into()
});

/// Where a line break is left alone, because the next line starts a block of its own
const BLOCK_STARTS: [&str; 14] = [
    "<ul",
    "</ul",
    "<li",
    "<h1",
    "<h2",
    "<h3",
    "<h4",
    "<h5",
    "<h6",
    "<blockquote",
    "<pre",
    "</pre",
    "<a",
    "<span",
];

/// Turns the markdown Discord supports into HTML. Everything that is not markdown is escaped, so the result is safe to show.
pub fn convert(source: &str, mentions: &Mentions) -> String {
    let mut links = Vec::new();
    let mut found_mentions = Vec::new();

    let mut text = NAMED_ESCAPED_LINK
        .replace_all(source, |captures: &Captures| {
            stash_link(&mut links, &captures[2], &captures[1])
        })
        .into_owned();
    text = ESCAPED_LINK
        .replace_all(&text, |captures: &Captures| {
            stash_link(&mut links, &captures[1], &captures[1])
        })
        .into_owned();
    text = STANDARD_LINK
        .replace_all(&text, |captures: &Captures| {
            stash_link(&mut links, &captures[2], &captures[1])
        })
        .into_owned();
    text = MENTION
        .replace_all(&text, |captures: &Captures| {
            let mention = mention_of(&captures[1], &captures[2], mentions);
            stash(&mut found_mentions, "MENTION", mention)
        })
        .into_owned();
    text = COMMAND_MENTION
        .replace_all(&text, |captures: &Captures| {
            let mention = Mention {
                kind: "command",
                name: captures[1].to_owned(),
                url: Some(format!("/app#command-{}", &captures[2])),
            };
            stash(&mut found_mentions, "MENTION", mention)
        })
        .into_owned();

    let mut blockquotes = Vec::new();
    text = BLOCKQUOTE
        .replace_all(&text, |captures: &Captures| {
            let quote = captures[0]
                .trim_end()
                .split('\n')
                .filter(|line| !line.is_empty())
                .map(|line| BLOCKQUOTE_MARKER.replace(line, "").into_owned())
                .collect::<Vec<_>>()
                .join("\n");
            stash(&mut blockquotes, "BLOCKQUOTE", quote)
        })
        .into_owned();

    let mut muted = Vec::new();
    text = MUTED
        .replace_all(&text, |captures: &Captures| {
            stash(&mut muted, "MUTED", captures[1].to_owned())
        })
        .into_owned();

    // Only the tags written below are real HTML
    text = escape(&text);

    for (placeholder, quote) in blockquotes {
        text = text.replace(&placeholder, &format!("<blockquote>{}</blockquote>", escape(&quote)));
    }
    for (placeholder, line) in muted {
        text = text.replace(
            &placeholder,
            &format!("<small class=\"muted\">{}</small>", escape(&line)),
        );
    }

    text = CODE_BLOCK
        .replace_all(&text, "<pre><code>${1}</code></pre>")
        .into_owned();
    text = INLINE_CODE.replace_all(&text, "<code>${1}</code>").into_owned();
    for (heading, replacement) in HEADINGS.iter() {
        text = heading.replace_all(&text, *replacement).into_owned();
    }
    text = LIST_ITEM.replace_all(&text, "<li>${1}</li>").into_owned();
    text = LIST.replace_all(&text, "<ul>${0}</ul>").into_owned();
    text = emphasize(&text);

    for (placeholder, link) in links {
        let label = emphasize(&INLINE_CODE.replace_all(&escape(&link.text), "<code>${1}</code>"));
        let html = format!(
            "<a href=\"{}\" rel=\"noopener noreferrer\" target=\"_blank\">{label}</a>",
            escape(&link.href)
        );
        text = text.replace(&placeholder, &html);
    }
    for (placeholder, mention) in found_mentions {
        text = text.replace(&placeholder, &mention_html(&mention));
    }

    break_lines(&text)
}

fn emphasize(text: &str) -> String {
    EMPHASIS.iter().fold(text.to_owned(), |text, (pattern, replacement)| {
        pattern.replace_all(&text, *replacement).into_owned()
    })
}

fn stash<T>(cache: &mut Vec<(String, T)>, kind: &str, value: T) -> String {
    let placeholder = format!("\0{kind}{}\0", cache.len());
    cache.push((placeholder.clone(), value));

    placeholder
}

fn stash_link(cache: &mut Vec<(String, Link)>, href: &str, text: &str) -> String {
    let link = Link {
        href: href.to_owned(),
        text: text.to_owned(),
    };

    stash(cache, "LINK", link)
}

fn mention_of(marker: &str, id: &str, mentions: &Mentions) -> Mention {
    let guild = mentions.guild_id.as_deref();

    match marker {
        "#" => Mention {
            kind: "channel",
            name: mentions
                .channels
                .get(id)
                .cloned()
                .unwrap_or_else(|| format!("Channel #{id}")),
            url: guild.map(|guild| format!("https://discord.com/channels/{guild}/{id}")),
        },
        "@&" => Mention {
            kind: "role",
            name: mentions.roles.get(id).cloned().unwrap_or_else(|| format!("Role #{id}")),
            url: None,
        },
        _ => Mention {
            kind: "user",
            name: mentions.users.get(id).cloned().unwrap_or_else(|| format!("User #{id}")),
            url: guild.map(|_| format!("https://discord.com/users/{id}")),
        },
    }
}

fn mention_html(mention: &Mention) -> String {
    let class = format!("discord-mention discord-mention--{}", mention.kind);
    let prefix = match mention.kind {
        "command" => "/",
        "channel" => "#",
        _ => "@",
    };
    let name = escape(&mention.name);

    match &mention.url {
        Some(url) => format!(
            "<a href=\"{}\" class=\"{class}\" rel=\"noopener noreferrer\" target=\"_blank\">{prefix}{name}</a>",
            escape(url)
        ),
        None => format!("<span class=\"{class}\">{prefix}{name}</span>"),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

fn break_lines(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(position) = rest.find('\n') {
        result.push_str(&rest[..position]);
        rest = &rest[position + 1..];

        let before_block = BLOCK_STARTS.iter().any(|start| rest.starts_with(start));
        if before_block {
            result.push('\n');
        } else {
            result.push_str("<br>");
        }
    }
    result.push_str(rest);

    result
}
