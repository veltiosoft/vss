use comrak::{
    Arena, Node, Options,
    html::{self, ChildRendering, Context},
    nodes::NodeValue,
    options::Plugins,
};
use ramhorns::Content;
use regex::Regex;
use std::{
    collections::HashMap,
    fmt::{self, Write},
    sync::{Arc, LazyLock},
};

// https://github.github.com/gfm/#disallowed-raw-html-extension-
static GFM_TAGFILTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<((?i-u:/?(?:title|textarea|style|xmp|iframe|noembed|noframes|script|plaintext))(?:[\t\n\x0c\r />]|$))").unwrap()
});

#[derive(Content)]
pub(super) struct Heading {
    level: u8,
    text: String,
    id: String,
}

#[derive(Default)]
struct Headings {
    entries: Vec<Heading>,
    // 使用済み ID ごとに最後の連番を記録し、重複のたびに 1 から探し直さない。
    last_suffix: HashMap<String, usize>,
}

impl Headings {
    fn with_footnote_ids(ast: Node<'_>, options: &Options<'_>) -> Result<Self, fmt::Error> {
        let mut headings = Self::default();
        // 脚注と戻りリンクが参照する ID を先に確保し、見出し側に連番を付ける。
        for node in ast.descendants() {
            let id = match &node.data().value {
                NodeValue::FootnoteDefinition(note) => format!("fn-{}", note.name),
                NodeValue::FootnoteReference(reference) if reference.ref_num > 1 => {
                    format!("fnref-{}-{}", reference.name, reference.ref_num)
                }
                NodeValue::FootnoteReference(reference) => format!("fnref-{}", reference.name),
                _ => continue,
            };
            // comrak の脚注レンダラーは id 属性にも URL エスケープを使う。
            let mut escaped = String::new();
            html::escape_href(&mut escaped, &id, options.parse.relaxed_autolinks)?;
            headings.last_suffix.insert(escaped, 0);
        }
        Ok(headings)
    }

    fn id_for(&mut self, text: &str) -> String {
        let mut base = github_slugger::slug(text);
        if base.is_empty() {
            base = "section".to_owned();
        }
        let mut id = base.clone();
        let mut suffix = self.last_suffix.get(&base).copied().unwrap_or(0);
        while self.last_suffix.contains_key(&id) {
            suffix += 1;
            id = format!("{base}-{suffix}");
        }
        if suffix != 0 {
            self.last_suffix.insert(base, suffix);
        }
        self.last_suffix.insert(id.clone(), 0);
        id
    }
}

pub(super) fn render(
    markdown: &str,
    allow_dangerous_html: bool,
) -> Result<(String, Vec<Heading>), fmt::Error> {
    let mut options = Options::default();
    options.extension.autolink = true;
    options.extension.footnotes = true;
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.tasklist = true;
    options.render.escape = !allow_dangerous_html;
    options.render.r#unsafe = allow_dangerous_html;
    // comrak の unsafe は URL 制限も解除するため、Markdown のリンクと画像には
    // 生 HTML の設定にかかわらず従来と同じプロトコルの許可リストを適用する。
    options.extension.link_url_rewriter = Some(Arc::new(|url: &str| {
        allowed_url(url, &["http", "https", "irc", "ircs", "mailto", "xmpp"])
    }));
    options.extension.image_url_rewriter =
        Some(Arc::new(|url: &str| allowed_url(url, &["http", "https"])));

    let arena = Arena::new();
    let ast = comrak::parse_document(&arena, markdown, &options);
    if allow_dangerous_html {
        // 既存の GFM レンダラーと同様に、生 HTML の特定タグは有効化時も無効化する。
        for node in ast.descendants() {
            let mut data = node.data_mut();
            let literal = match &mut data.value {
                NodeValue::HtmlBlock(block) => &mut block.literal,
                NodeValue::HtmlInline(literal) => literal,
                _ => continue,
            };
            if let std::borrow::Cow::Owned(filtered) = GFM_TAGFILTER.replace_all(literal, "&lt;$1")
            {
                *literal = filtered;
            }
        }
    }
    let reserved = Headings::with_footnote_ids(ast, &options)?;
    let mut html = String::new();
    let headings = html::format_document_with_formatter(
        ast,
        &options,
        &mut html,
        &Plugins::default(),
        format_node,
        reserved,
    )?;
    Ok((html, headings.entries))
}

fn format_node(
    context: &mut Context<'_, '_, Headings>,
    node: Node<'_>,
    entering: bool,
) -> Result<ChildRendering, fmt::Error> {
    let level = match &node.data().value {
        NodeValue::Heading(heading) => heading.level,
        _ => return html::format_node_default(context, node, entering),
    };
    if entering {
        let text = node.collect_text().trim().to_owned();
        let id = context.user.id_for(&text);
        let text = if text.is_empty() { id.clone() } else { text };
        context.cr()?;
        write!(context, "<h{level} id=\"")?;
        context.escape(&id)?;
        context.write_str("\">")?;
        context.user.entries.push(Heading { level, text, id });
    } else {
        write!(context, "</h{level}>")?;
        context.lf()?;
    }
    Ok(ChildRendering::HTML)
}

fn allowed_url(url: &str, protocols: &[&str]) -> String {
    // `/`、`?`、`#` より前のコロンだけをスキームの区切りとみなす。
    if let Some((scheme, _)) = url
        .split(['/', '?', '#'])
        .next()
        .and_then(|s| s.split_once(':'))
        && !protocols.iter().any(|p| scheme.eq_ignore_ascii_case(p))
    {
        String::new()
    } else {
        url.to_owned()
    }
}
