use super::*;

const TOC_TEMPLATE: &str = r##"{{#has_headings}}<nav aria-label="目次"><ol>
{{#headings}}<li data-level="{{level}}"><a href="#{{id}}">{{text}}</a></li>
{{/headings}}</ol></nav>{{/has_headings}}<main>{{{contents}}}</main>{{{partials.news}}}"##;
const ENABLED: &str = "[build.markdown]\nheading_anchors = true\n";

#[test]
fn heading_anchors_use_the_same_ids_in_the_body_and_template() {
    let _site = Site::new();
    write("vss.toml", ENABLED);
    write("layouts/default.html", TOC_TEMPLATE);
    write(
        "index.md",
        concat!(
            "---\ntitle: Not a heading\n---\n",
            "## 生活\n\n",
            "### 生活-1\n\n",
            "## **生活**\n\n",
            "API &amp; [Guide](/docs) `V2`\n================\n\n",
            "> #### **Nested**\n\n",
            "###### !!!\n\n",
            "##\n\n",
            "[Direct link](#生活)\n\n",
            "```md\n## Not a heading\n```\n",
        ),
    );
    write("other.md", "## 生活");
    write("partials/news.md", "## Partial");
    run_build(Path::new("vss.toml")).unwrap();
    let page = read("dist/index.html");
    let expected_headings = [
        (2, "生活", "生活", "生活"),
        (3, "生活-1", "生活-1", "生活-1"),
        (2, "生活-2", "生活", "<strong>生活</strong>"),
        (
            1,
            "api--guide-v2",
            "API &amp; Guide V2",
            "API &amp; <a href=\"/docs\">Guide</a> <code>V2</code>",
        ),
        (4, "nested", "Nested", "<strong>Nested</strong>"),
        (6, "section", "!!!", "!!!"),
        (2, "section-1", "section-1", ""),
    ];
    let mut last_position = 0;
    for (level, id, label, html) in expected_headings {
        let entry = format!(r##"<li data-level="{level}"><a href="#{id}">{label}</a></li>"##);
        let position = page
            .find(&entry)
            .unwrap_or_else(|| panic!("missing {entry}:\n{page}"));
        assert!(position > last_position, "out of order: {entry}");
        assert!(
            page.contains(&format!("<h{level} id=\"{id}\">{html}</h{level}>")),
            "{page}"
        );
        last_position = position;
    }
    assert_eq!(
        page.matches("<li data-level=").count(),
        expected_headings.len()
    );
    assert!(page.contains("<a href=\"#%E7%94%9F%E6%B4%BB\">Direct link</a>"));
    assert!(page.contains("<pre><code class=\"language-md\">## Not a heading\n</code></pre>"));
    assert!(page.contains("<h2>Partial</h2>"));
    assert!(read("dist/other.html").contains("<h2 id=\"生活\">生活</h2>"));

    // A template can ignore the TOC data without opting out of IDs.
    write("layouts/other.html", "{{{contents}}}");
    run_build(Path::new("vss.toml")).unwrap();
    assert_eq!(page, read("dist/index.html"));
    let other = read("dist/other.html");
    assert!(other.contains("<h2 id=\"生活\">生活</h2>"));
    assert!(!other.contains("<nav"));
}

#[test]
fn heading_anchors_are_opt_in_and_do_not_enable_raw_html() {
    let _site = Site::new();
    write("layouts/default.html", TOC_TEMPLATE);
    write(
        "index.md",
        "<h2>Raw heading</h2>\n\n## ATX <b>inline</b> `x < y`\n",
    );
    let config = Path::new("vss.toml");
    run_build(config).unwrap();
    let old_html = read("dist/index.html");
    assert_eq!(
        old_html,
        "<main>&lt;h2&gt;Raw heading&lt;/h2&gt;\n<h2>ATX &lt;b&gt;inline&lt;/b&gt; <code>x &lt; y</code></h2></main>"
    );
    write("vss.toml", "[build.markdown]\nheading_anchors = false\n");
    run_build(config).unwrap();
    assert_eq!(old_html, read("dist/index.html"));

    for allow_html in [false, true] {
        write(
            "vss.toml",
            &format!("{ENABLED}allow_dangerous_html = {allow_html}\n"),
        );
        run_build(config).unwrap();
        let page = read("dist/index.html");
        assert_eq!(page.matches("<li data-level=").count(), 1, "{page}");
        assert!(page.contains("ATX inline x &lt; y</a>"), "{page}");
        assert!(page.contains("<h2 id=\"atx-inline-x--y\">"), "{page}");
        assert_eq!(page.contains("<h2>Raw heading</h2>"), allow_html, "{page}");
        assert_eq!(page.contains("<b>inline</b>"), allow_html, "{page}");
    }
}

#[test]
fn heading_anchors_do_not_conflict_with_footnote_targets() {
    let _site = Site::new();
    write("vss.toml", ENABLED);
    write("layouts/default.html", TOC_TEMPLATE);
    write(
        "index.md",
        concat!(
            "## fn-note\n\n",
            "## fnref-note\n\n",
            "## fnref-note-2\n\n",
            "First reference.[^note]\n\nSecond reference.[^note]\n\n",
            "[^note]: Note text.\n",
        ),
    );
    write("other.md", "## fn-note\n\n[^note]: Unused note.");
    run_build(Path::new("vss.toml")).unwrap();
    let page = read("dist/index.html");
    for id in ["fn-note", "fnref-note", "fnref-note-2"] {
        assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1, "{page}");
        assert!(
            page.contains(&format!("<h2 id=\"{id}-1\">{id}</h2>")),
            "{page}"
        );
        assert!(
            page.contains(&format!("<a href=\"#{id}-1\">{id}</a>")),
            "{page}"
        );
    }
    assert!(page.contains("<li id=\"fn-note\">"), "{page}");
    for id in ["fnref-note", "fnref-note-2"] {
        assert!(
            page.contains(&format!("<a href=\"#fn-note\" id=\"{id}\"")),
            "{page}"
        );
        assert!(
            page.contains(&format!("<a href=\"#{id}\" class=\"footnote-backref\"")),
            "{page}"
        );
    }
    assert!(read("dist/other.html").contains("<h2 id=\"fn-note\">fn-note</h2>"));
}

#[test]
fn heading_anchors_preserve_gfm_html_and_url_restrictions() {
    let _site = Site::new();
    write(
        "index.md",
        concat!(
            "## ~~Decorated~~\n\n",
            "<iFrAmE>Raw embed</iFrAmE>\n\n",
            "Inline <textarea>text</textarea> and <script-note>note</script-note>.\n\n",
            "[disallowed link](custom:destination) [email](mailto:example@example.com)\n\n",
            "![disallowed image](mailto:image@example.com) ![relative](/a:b.png)\n",
        ),
    );
    for allow_html in [false, true] {
        write(
            "vss.toml",
            &format!("{ENABLED}allow_dangerous_html = {allow_html}\n"),
        );
        run_build(Path::new("vss.toml")).unwrap();
        let page = read("dist/index.html");
        assert!(
            page.contains("<h2 id=\"decorated\"><del>Decorated</del></h2>"),
            "{page}"
        );
        assert!(
            page.contains("&lt;iFrAmE") && !page.contains("<iFrAmE"),
            "{page}"
        );
        assert!(
            page.contains("&lt;textarea") && !page.contains("<textarea"),
            "{page}"
        );
        assert_eq!(
            page.contains("<script-note>note</script-note>"),
            allow_html,
            "{page}"
        );
        assert!(page.contains("<a href=\"\">disallowed link</a>"), "{page}");
        assert!(
            page.contains("href=\"mailto:example@example.com\""),
            "{page}"
        );
        assert!(page.contains("src=\"\" alt=\"disallowed image\""), "{page}");
        assert!(page.contains("src=\"/a:b.png\" alt=\"relative\""), "{page}");
    }
}

#[test]
fn incremental_heading_anchors_and_toc_match_full_builds() {
    let site = Site::new();
    write("vss.toml", ENABLED);
    write("layouts/default.html", TOC_TEMPLATE);
    let config = Path::new("vss.toml");
    run_build(config).unwrap();
    let mut builder = site.builder();
    write(
        "index.md",
        "---\ntitle: Home\ntags: [news]\n---\n## 新しい節\n\n## 新しい節",
    );
    builder
        .rebuild(&[ChangedFile::Markdown(site.path("index.md"))])
        .unwrap();
    let page = read("dist/index.html");
    assert!(page.contains("href=\"#新しい節-1\""));
    assert!(page.contains("id=\"新しい節-1\""));
    assert!(!page.contains("id=\"home\""));
    matches_full_build("dist");

    write("vss.toml", "");
    builder.rebuild(&[ChangedFile::Config]).unwrap();
    assert!(!read("dist/index.html").contains("<nav"));
    matches_full_build("dist");
}
