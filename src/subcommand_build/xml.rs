use super::*;
use std::{collections::BTreeSet, fmt::Write};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn write_xml(config: &Config, path: &Path, xml: &str) -> Result<()> {
    anyhow::ensure!(xml.chars().all(|c| matches!(c, '\n' | '\r' | '\t' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)),
        "Invalid XML character in {}", path.display());
    output::write(config, &Path::new(&config.dist).join(path), xml.as_bytes())
}

fn sitemap(config: &Config, pages: &[PostMetadata]) -> Result<()> {
    let mut urls = BTreeSet::new();
    for page in pages {
        if page.url != "/404.html" {
            urls.insert(config.canonical(&page.url));
        }
        if config.build.tags.enable {
            for tag in page
                .tags
                .iter()
                .flatten()
                .filter(|tag| is_safe_tag_name(tag))
            {
                urls.insert(config.canonical(&tag_url(config, tag)));
            }
        }
    }
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for url in urls {
        writeln!(xml, "  <url><loc>{}</loc></url>", escape(&url))?;
    }
    xml.push_str("</urlset>\n");
    write_xml(config, Path::new("sitemap.xml"), &xml)
}

struct Entry<'a> {
    post: &'a PostMetadata,
    instant: i128,
    updated: String,
}

fn entry<'a>(post: &'a PostMetadata) -> Result<Entry<'a>> {
    let instant = publication_datetime(&post.pub_datetime)
        .with_context(|| format!("Atom requires a valid publication date for {}", post.url))?;
    let updated = OffsetDateTime::from_unix_timestamp_nanos(instant)?.format(&Rfc3339)?;
    Ok(Entry {
        post,
        instant,
        updated,
    })
}

fn atom(config: &Config, entries: &[Entry<'_>], tag: Option<&str>) -> Result<()> {
    let feed = &config.build.feed;
    let (filename, title) = match tag {
        Some(name) => (
            format!("feeds/tags/{name}.xml"),
            format!("{name} | {}", config.site_title),
        ),
        None => (
            "feed.xml".into(),
            if feed.title.is_empty() {
                config.site_title.clone()
            } else {
                feed.title.clone()
            },
        ),
    };
    let mut selected = entries
        .iter()
        .filter(|entry| {
            tag.is_none_or(|tag| entry.post.tags.iter().flatten().any(|name| name == tag))
        })
        .peekable();
    let updated = selected
        .peek()
        .map_or("1970-01-01T00:00:00Z", |entry| entry.updated.as_str());
    let id = escape(&config.canonical(&encoded_site_path(&filename)));
    let home = escape(&config.canonical("/"));
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\"><id>{id}</id><title>{}</title><link href=\"{id}\" rel=\"self\"/><link href=\"{home}\"/><updated>{updated}</updated><author><name>{}</name></author>",
        escape(&title),
        escape(&config.build.posts.author)
    );
    for entry in selected {
        let post = entry.post;
        let id = escape(&config.canonical(&post.url));
        write!(
            xml,
            "<entry><id>{id}</id><title>{}</title><link href=\"{id}\"/><updated>{}</updated><author><name>{}</name></author><summary>{}</summary>",
            escape(&post.title),
            entry.updated,
            escape(&post.author),
            escape(&post.description)
        )?;
        for tag in post
            .tags
            .iter()
            .flatten()
            .filter(|name| is_safe_tag_name(name))
        {
            write!(xml, "<category term=\"{}\"/>", escape(tag))?;
        }
        xml.push_str("</entry>");
    }
    xml.push_str("</feed>\n");
    write_xml(config, Path::new(&filename), &xml)
}

pub(super) fn generate(
    config: &Config,
    pages: &[PostMetadata],
    index: &PostIndex<'_>,
) -> Result<()> {
    if config.build.sitemap {
        sitemap(config, pages)?;
    }
    if config.build.feed.enable {
        let mut entries = index
            .posts
            .iter()
            .map(|post| entry(post))
            .collect::<Result<Vec<_>>>()?;
        // タイムゾーンなしの時刻は同日内の並び順にのみ使う。
        entries.sort_by_key(|item| std::cmp::Reverse((item.instant, item.post.local_time)));
        atom(config, &entries, None)?;
        if config.build.feed.by_tag {
            for tag in &index.all_tags {
                atom(config, &entries, Some(&tag.name))?;
            }
        }
    }
    Ok(())
}
