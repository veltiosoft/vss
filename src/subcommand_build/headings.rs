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

    fn reserve_ids(&mut self, ids: &[String]) {
        self.last_suffix
            .extend(ids.iter().cloned().map(|id| (id, 0)));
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

/// レイアウト用の目次は全見出しとは独立に絞り込む。本文と同じ ID を参照する。
pub(super) fn table_of_contents(entries: &[Heading], minimum: usize) -> Vec<&Heading> {
    if minimum == 0 {
        return Vec::new();
    }
    let mut toc: Vec<_> = entries.iter().filter(|entry| entry.level == 2).collect();
    if toc.len() < minimum {
        toc.clear();
    }
    toc
}

/// heading_anchors は v2026.12.0 と同じ Markdown 構文木を使う。
/// 既存ブログの heading_ids ではリストや脚注の出力を変えずに ID を補う。
pub(super) fn render(
    markdown: &str,
    config: &super::MarkdownConfig,
) -> anyhow::Result<(String, Vec<Heading>)> {
    if config.heading_anchors {
        return Ok(render_anchors(
            markdown,
            config.allow_dangerous_html,
            &config.reserved_ids,
        )?);
    }

    let source = super::markdown_to_html(markdown, config.allow_dangerous_html)?;
    if !config.heading_ids && config.toc_min_headings == 0 {
        return Ok((source, Vec::new()));
    }

    let document = dom_query::Document::fragment(source);
    let mut headings = Headings::default();
    headings.reserve_ids(&config.reserved_ids);
    for node in document.select("[id]").nodes() {
        if let Some(id) = node.attr("id") {
            headings.last_suffix.insert(id.to_string(), 0);
        }
    }
    for node in document.select("h2,h3,h4,h5,h6").nodes() {
        let level = match node.node_name().as_deref() {
            Some("h2") => 2,
            Some("h3") => 3,
            Some("h4") => 4,
            Some("h5") => 5,
            Some("h6") => 6,
            _ => continue,
        };
        let text = node.text().to_string();
        let id = if let Some(id) = node.attr("id").filter(|id| !id.is_empty()) {
            id.to_string()
        } else {
            let id = headings.id_for(&text);
            node.set_attr("id", &id);
            id
        };
        headings.entries.push(Heading { level, text, id });
    }
    Ok((
        document.html_root().inner_html().to_string(),
        headings.entries,
    ))
}

fn render_anchors(
    markdown: &str,
    allow_dangerous_html: bool,
    reserved_ids: &[String],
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
    let mut reserved = Headings::with_footnote_ids(ast, &options)?;
    reserved.reserve_ids(reserved_ids);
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
