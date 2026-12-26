use super::*;
use dom_query::{Document, NodeRef};
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct HtmlConfig {
    mark_current: bool,
    wrap_long_lines: bool,
    table_scopes: bool,
}

/// 空白を挿入せず、URL やコードを区切り文字の後で折り返せるようにする。
fn allow_breaks(node: &NodeRef<'_>, heading: bool) {
    static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[!-~]{17,}").unwrap());
    let value = node.text();
    let mut start = 0;
    let width = if heading { 11 } else { 20 };
    for token in TOKEN.find_iter(&value) {
        if !heading && token.len() <= width {
            continue;
        }
        let bytes = token.as_str().as_bytes();
        let mut part = 0;
        for pos in 1..bytes.len() {
            if pos - part == width
                || (b"/\\?&=_-".contains(&bytes[pos - 1])
                    && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_'))
            {
                let end = token.start() + pos;
                node.insert_before(&node.tree.new_text(&value[start..end]));
                node.insert_before(&node.tree.new_element("wbr"));
                start = end;
                part = pos;
            }
        }
    }
    if start > 0 {
        node.set_text(&value[start..]);
    }
}

pub(super) fn enhance(
    source: String,
    page_url: &str,
    config: &Config,
    previews: &mut images::PreviewCache,
) -> Result<String> {
    let options = &config.build.html;
    if !((config.build.pretty_urls && source.contains("/index.html"))
        || options.mark_current
        || options.wrap_long_lines
        || options.table_scopes
        || config.build.images.enable)
    {
        return Ok(source);
    }
    let full_document = source.trim_start().get(..5).is_some_and(|start| {
        start.eq_ignore_ascii_case("<!doc") || start.eq_ignore_ascii_case("<html")
    });
    let document = if full_document {
        Document::from(source)
    } else {
        Document::fragment(source)
    };
    if config.build.pretty_urls {
        for node in document.select("a[href]").nodes() {
            let href = node.attr("href").unwrap();
            let end = href.find(['?', '#']).unwrap_or(href.len());
            if href.starts_with('/')
                && !href.starts_with("//")
                && href[..end].ends_with("/index.html")
            {
                node.set_attr(
                    "href",
                    &format!("{}{}", &href[..end - "index.html".len()], &href[end..]),
                );
            }
        }
    }
    if options.mark_current {
        for link in document.select("nav a[href]").nodes() {
            if link.attr("href").as_deref() == Some(page_url) && link.attr("aria-current").is_none()
            {
                link.set_attr("aria-current", "page");
            }
        }
    }
    if options.table_scopes {
        document
            .select("thead th:not([scope])")
            .set_attr("scope", "col");
        document.select("th:not([scope])").set_attr("scope", "row");
    }
    if options.wrap_long_lines {
        document.select("pre").set_attr("wrap", "");
        for element in document.select("h1,code,a:not([href^='#'])").nodes() {
            let heading = element.node_name().as_deref() == Some("h1");
            for child in element
                .children()
                .into_iter()
                .filter(|child| child.is_text())
            {
                allow_breaks(&child, heading);
            }
        }
    }
    if config.build.images.enable {
        for (i, node) in document.select("img").nodes().iter().enumerate() {
            if i > 0 && node.attr("loading").is_none() {
                node.set_attr("loading", "lazy");
            }
            previews.add_picture(config, node)?;
        }
    }
    Ok(if full_document {
        document.html()
    } else {
        document.html_root().inner_html()
    }
    .to_string())
}
