use std::collections::HashMap;

use app::support::discord_markdown::{Mentions, convert};

fn plain(source: &str) -> String {
    convert(source, &Mentions::default())
}

fn named(entries: &[(&str, &str)]) -> HashMap<String, String> {
    entries
        .iter()
        .map(|(id, name)| ((*id).to_owned(), (*name).to_owned()))
        .collect()
}

#[test]
fn links_open_in_a_new_tab() {
    let link =
        |text: &str, href: &str| format!("<a href=\"{href}\" rel=\"noopener noreferrer\" target=\"_blank\">{text}</a>");

    assert_eq!(
        plain("<https://example.com>"),
        link("https://example.com", "https://example.com")
    );
    assert_eq!(
        plain("[Click here](<https://example.com>)"),
        link("Click here", "https://example.com")
    );
    assert_eq!(
        plain("[Example](https://example.com)"),
        link("Example", "https://example.com")
    );
    assert_eq!(
        plain("<https://example.com/search?q=test&page=1>"),
        link(
            "https://example.com/search?q=test&amp;page=1",
            "https://example.com/search?q=test&amp;page=1"
        )
    );
    assert_eq!(plain("[](<https://example.com>)"), link("", "https://example.com"));
    assert_eq!(
        plain("[**Important**](<https://example.com>)"),
        link("<strong>Important</strong>", "https://example.com")
    );
}

#[test]
fn only_web_links_are_links() {
    assert_eq!(
        plain("<javascript:alert(\"xss\")>"),
        "&lt;javascript:alert(&quot;xss&quot;)&gt;"
    );
    assert_eq!(
        plain("[Click](<javascript:alert(\"xss\")>)"),
        "[Click](&lt;javascript:alert(&quot;xss&quot;)&gt;)"
    );
    assert_eq!(plain("<example.com>"), "&lt;example.com&gt;");
    assert_eq!(
        plain("This is <https://example.com without closing"),
        "This is &lt;https://example.com without closing"
    );
}

#[test]
fn raw_html_is_escaped() {
    assert_eq!(
        plain("<script>alert('x')</script>"),
        "&lt;script&gt;alert(&#039;x&#039;)&lt;/script&gt;"
    );
}

#[test]
fn text_formatting() {
    assert_eq!(
        plain("**bold** *it* __under__ _it_ ~~gone~~ `code`"),
        "<strong>bold</strong> <em>it</em> <u>under</u> <em>it</em> <del>gone</del> <code>code</code>"
    );
    assert_eq!(plain("***both***"), "<strong><em>both</em></strong>");
    assert_eq!(plain("# One\n## Two\nafter"), "<h1>One</h1>\n<h2>Two</h2><br>after");
}

#[test]
fn lists_group_their_items() {
    assert_eq!(plain("- a\n- b\nafter"), "<ul><li>a</li>\n<li>b</li>\n</ul>after");
}

#[test]
fn lines_break_where_no_block_follows() {
    assert_eq!(plain("one\ntwo"), "one<br>two");
}

#[test]
fn quotes_and_muted_lines() {
    assert_eq!(plain("> quoted\n> more"), "<blockquote>quoted<br>more</blockquote>");
    assert_eq!(
        plain("normal\n-# muted"),
        "normal<br><small class=\"muted\">muted</small>"
    );
    assert_eq!(plain("a -# b"), "a -# b");
}

#[test]
fn mentions_use_the_names_they_were_given() {
    let mentions = Mentions {
        users: named(&[("123", "Fox")]),
        channels: named(&[("456", "general")]),
        roles: named(&[("789", "Mods")]),
        guild_id: Some("555".to_owned()),
    };

    assert_eq!(
        convert("<@123> <@!123> <#456> <@&789>", &mentions),
        "<a href=\"https://discord.com/users/123\" class=\"discord-mention discord-mention--user\" rel=\"noopener noreferrer\" target=\"_blank\">@Fox</a> \
         <a href=\"https://discord.com/users/123\" class=\"discord-mention discord-mention--user\" rel=\"noopener noreferrer\" target=\"_blank\">@Fox</a> \
         <a href=\"https://discord.com/channels/555/456\" class=\"discord-mention discord-mention--channel\" rel=\"noopener noreferrer\" target=\"_blank\">#general</a> \
         <span class=\"discord-mention discord-mention--role\">@Mods</span>"
    );
}

#[test]
fn unknown_mentions_say_so() {
    assert_eq!(
        plain("<@999>"),
        "<span class=\"discord-mention discord-mention--user\">@User #999</span>"
    );
}

#[test]
fn commands_link_to_the_bot_page() {
    assert_eq!(
        plain("Use </ping:123>"),
        "Use <a href=\"/app#command-123\" class=\"discord-mention discord-mention--command\" rel=\"noopener noreferrer\" target=\"_blank\">/ping</a>"
    );
}
