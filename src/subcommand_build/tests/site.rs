use super::*;
use dom_query::Document;

const CONFIG: &str = r#"
site_title = "Site & News"
base_url = "https://example.org"
static = { directory = "public", exclude = ["models", "studies"] }
[build]
content_roots = ["src/content", "pages"]
pretty_urls = true
protect_dist = true
shell = "shell.html"
sitemap = true
ignore_files = ["src/content/private"]
[build.posts]
directory = "posts"
author = "Editor"
recent = 1
[build.feed]
enable = true
by_tag = true
[build.tags]
enable = true
url_pattern = "/tags/{tag}/"
[build.markdown]
heading_ids = true
toc_min_headings = 3
reserved_ids = ["main", "toc"]
[build.html]
table_scopes = true
mark_current = true
wrap_long_lines = true
"#;

const SHELL: &str = r#"<!doctype html><html><head><title>{{title}}</title>
{{^is_404}}{{#canonical_url}}<link rel="canonical" href="{{canonical_url}}">{{/canonical_url}}{{/is_404}}</head>
<body><nav><a href="/">Home</a><a href="/posts/">Posts</a></nav>
<main>{{{body}}}</main></body></html>"#;

const POST: &str = "---\ntitle: 'Rust & <Go>'\ndate: '2026-08-09 21:30'\ntags: ['日本語', 'news', '../bad']\ndescription: 'A < B & C'\n---\n## 日本語 & **Go**\n\n## 日本語 & **Go**\n\n## main\n\n### toc\n\n[Other](/other/index.html?a=1#b)\n\n~~~\nhttps://example.org/a/b/long/path?q=x&test=y\n<script>\n~~~\n\n|Name|Value|\n|--|--|\n|n|1|\n";
const HELLO: &str = "src/content/posts/hello.md";
const OTHER: &str = "src/content/posts/other.md";

fn fixture() -> Site {
    let site = Site::new();
    write("vss.toml", CONFIG);
    write("shell.html", SHELL);
    write(
        "layouts/default.html",
        r##"<h1 id="main">{{title}}</h1><p>{{author}}|{{pub_datetime}}|{{page_url}}</p>
{{#is_post}}{{#has_toc}}<ol id="toc">{{#toc}}<li><a href="#{{id}}">{{text}}</a></li>{{/toc}}</ol>{{/has_toc}}{{/is_post}}{{{contents}}}"##,
    );
    write(
        "layouts/index.html",
        "{{#recent_posts}}<b>{{title}}</b>{{/recent_posts}}|{{{partials.news}}}",
    );
    write(
        "layouts/posts/index.html",
        "{{#posts}}<a href=\"{{url}}\">{{title}}</a>{{/posts}}",
    );
    write(
        "layouts/tags/default.html",
        "{{tag_name}}|{{#posts}}<a href=\"{{url}}\">{{title}}</a>{{/posts}}",
    );
    write("pages/index.md", "---\ntitle: Home\n---\n");
    write("pages/posts/index.md", "---\ntitle: Index\n---\n");
    write("pages/404.md", "Missing");
    write("partials/news.md", "**Latest**");
    write(HELLO, POST);
    write(
        "src/content/posts/draft.md",
        "---\ndraft: true\ntitle: SECRET\ntags: [draftonly]\ndate: bad\n---\nSECRET",
    );
    write(
        OTHER,
        "---\ntitle: Older\npub_datetime: '2025-01-02T01:00:00+09:00'\nauthor: Other\n---\nBody",
    );
    write(
        "src/content/posts/intro.md",
        "---\nis_post: false\ntitle: Not a post\n---\nIntro",
    );
    write(
        "src/content/記事 #1.md",
        "---\ntitle: 日本語\n---\n# Article",
    );
    for file in [
        "src/content/private/hidden.md",
        "src/content/.hidden.md",
        "public/models/secret",
        "public/studies/reference",
        "docs/readme.md",
    ] {
        write(file, "SECRET");
    }
    for file in ["models-new/value", "sub/models/other", "robots.txt"] {
        write(&format!("public/{file}"), "ok");
    }
    build().unwrap();
    site
}

fn build() -> Result<()> {
    run_build(Path::new("vss.toml"))
}

#[test]
fn selects_sources_maps_pretty_urls_and_renders_the_shell() {
    let _site = fixture();
    let home = Document::from(read("dist/index.html"));
    assert_eq!(home.select("b").text().as_ref(), "Rust & <Go>");
    assert_eq!(home.select("strong").text().as_ref(), "Latest");
    assert_eq!(
        home.select("nav a[aria-current=page]").text().as_ref(),
        "Home"
    );
    assert_eq!(
        home.select("link").attr("href").as_deref(),
        Some("https://example.org/")
    );
    let posts = read("dist/posts/index.html");
    assert!(posts.contains("href=\"/posts/hello/\""));
    assert!(posts.contains("Older") && !posts.contains("Not a post"));
    assert!(read("dist/posts/other/index.html").contains("Other|2025-01-02T01:00:00+09:00"));
    assert!(!read("dist/404.html").contains("canonical"));
    assert!(
        read("dist/記事 #1/index.html").contains("https://example.org/%E8%A8%98%E4%BA%8B%20%231/")
    );
    let tag = read("dist/tags/日本語/index.html");
    assert!(tag.contains("<title>#日本語</title>"));
    assert!(tag.contains("href=\"/posts/hello/\""));
    for file in ["models-new/value", "sub/models/other", "robots.txt"] {
        assert_eq!(read(&format!("dist/{file}")), "ok");
    }
    assert_eq!(read("dist/.gitignore"), "*\n");
    for path in [
        "docs",
        "models",
        "studies",
        "src",
        "partials",
        "posts/draft",
        "tags/draftonly",
        "feeds/tags/draftonly.xml",
        "other.html",
        ".hidden",
        "private",
    ] {
        assert!(!Path::new("dist").join(path).exists(), "{path}");
    }
    for content in output_tree("dist").values() {
        assert!(!String::from_utf8_lossy(content).contains("SECRET"));
    }
}

#[test]
fn generates_unique_heading_ids_safe_toc_and_wrapping_hints() {
    let _site = fixture();
    let page = read("dist/posts/hello/index.html");
    let doc = Document::from(page.as_str());
    assert!(page.contains("Editor|2026-08-09|/posts/hello/"));
    assert_eq!(doc.select("#toc li").length(), 3);
    for id in ["日本語--go", "日本語--go-1", "main-1"] {
        assert!(page.contains(&format!("href=\"#{id}\"")));
        assert!(page.contains(&format!("id=\"{id}\"")));
    }
    assert!(page.contains("id=\"toc-1\""));
    assert!(page.contains("<th scope=\"col\">Name</th>"));
    assert!(page.contains("href=\"/other/?a=1#b\""));
    assert!(page.contains("<wbr>"));
    assert!(!page.contains("<script>"));
    assert_eq!(
        doc.select("pre code").text().as_ref(),
        "https://example.org/a/b/long/path?q=x&test=y\n<script>\n"
    );
    assert!(doc.select("#toc").text().contains("日本語 & Go"));
    assert!(!read("dist/posts/other/index.html").contains("id=\"toc\""));
}

#[test]
fn base_path_is_shared_by_shell_atom_and_sitemap_without_changing_page_paths() {
    let _site = fixture();
    for base in [
        "https://example.org/my%20blog",
        "https://example.org/my%20blog/",
    ] {
        write("vss.toml", &CONFIG.replace("https://example.org", base));
        build().unwrap();
        let base = base.trim_end_matches('/');
        for (file, url) in [
            ("index.html", "/"),
            ("posts/hello/index.html", "/posts/hello/"),
            ("tags/news/index.html", "/tags/news/"),
            ("記事 #1/index.html", "/%E8%A8%98%E4%BA%8B%20%231/"),
        ] {
            let page = read(&format!("dist/{file}"));
            assert!(
                page.contains(&format!(r#"rel="canonical" href="{base}{url}""#)),
                "{file}"
            );
            assert!(read("dist/sitemap.xml").contains(&format!("<loc>{base}{url}</loc>")));
        }
        assert!(read("dist/posts/hello/index.html").contains("|/posts/hello/"));
        for file in ["feed.xml", "feeds/tags/news.xml"] {
            let feed = read(&format!("dist/{file}"));
            assert!(feed.contains(&format!("<id>{base}/{file}</id>")));
            assert!(feed.contains(&format!("<id>{base}/posts/hello/</id>")));
        }
        assert!(!read("dist/sitemap.xml").contains("404.html"));
        assert!(!read("dist/404.html").contains("canonical"));
    }
}

#[test]
fn canonical_url_remains_available_on_404_pages() {
    let _site = Site::new();
    write("vss.toml", "base_url = 'https://example.org/blog/'");
    write(
        "layouts/default.html",
        "{{page_url}}|{{canonical_url}}|{{#is_404}}missing{{/is_404}}",
    );
    write("404.md", "Not found");
    write("other/404.md", "Article");
    build().unwrap();
    assert_eq!(
        read("dist/404.html"),
        "/404.html|https://example.org/blog/404.html|missing"
    );
    assert_eq!(
        read("dist/other/404.html"),
        "/other/404.html|https://example.org/blog/other/404.html|"
    );
}

#[test]
fn heading_ids_keep_the_default_renderer_and_heading_anchors_take_precedence() {
    let _site = Site::new();
    let body = "# Intro\n\n## Main\n\n- One\n- Two\n    - Nested\n- Three\n\n\n## Next\n";
    write("index.md", body);
    write("layouts/default.html", "{{{contents}}}");
    write("vss.toml", "");
    build().unwrap();
    let original = read("dist/index.html");
    assert!(original.contains("<p>Two</p>"));

    write("vss.toml", "[build.markdown]\nheading_ids = true\n");
    build().unwrap();
    let expected = original
        .replace("<h2>Main", r#"<h2 id="main">Main"#)
        .replace("<h2>Next", r#"<h2 id="next">Next"#);
    assert_eq!(read("dist/index.html"), expected);

    let standard = "[build.markdown]\nheading_anchors = true\n";
    write("vss.toml", standard);
    build().unwrap();
    let anchored = read("dist/index.html");
    assert!(anchored.contains(r#"<h1 id="intro">"#));
    write(
        "vss.toml",
        &format!("{standard}heading_ids = true\ntoc_min_headings = 2\n"),
    );
    build().unwrap();
    assert_eq!(read("dist/index.html"), anchored);
}

#[test]
fn heading_list_and_filtered_toc_share_ids_without_filtering_each_other() {
    let _site = Site::new();
    write(
        "vss.toml",
        "[build.markdown]\nheading_anchors = true\nreserved_ids = ['main', 'main-1', 'toc']\ntoc_min_headings = 2\n",
    );
    write(
        "layouts/default.html",
        concat!(
            "{{#has_headings}}all:{{#headings}}{{level}}={{id}};{{/headings}}{{/has_headings}}",
            "{{#has_toc}}toc:{{#toc}}{{id}};{{/toc}}{{/has_toc}}|{{{contents}}}"
        ),
    );
    write(
        "index.md",
        "# Title\n\n## Main\n\n### Sub\n\n## Main\n\n###### Toc\n",
    );
    write("short.md", "# Title\n\n## Main\n\n### Sub");
    build().unwrap();
    let page = read("dist/index.html");
    assert!(page.starts_with("all:1=title;2=main-2;3=sub;2=main-3;6=toc-1;toc:main-2;main-3;|"));
    for id in ["title", "main-2", "sub", "main-3", "toc-1"] {
        assert_eq!(page.matches(&format!(r#"id="{id}""#)).count(), 1);
    }
    assert!(read("dist/short.html").starts_with("all:1=title;2=main-2;3=sub;|"));
}

#[test]
fn writes_atom_and_sitemap_from_the_public_set() {
    let _site = fixture();
    let xml = read("dist/feed.xml");
    let atom = roxmltree::Document::parse(&xml).unwrap();
    let root = atom.root_element();
    assert!(root.has_tag_name(("http://www.w3.org/2005/Atom", "feed")));
    assert_eq!(
        root.children()
            .filter(|node| node.has_tag_name("entry"))
            .count(),
        2
    );
    assert!(xml.contains("<title>Site &amp; News</title>"));
    assert!(xml.contains("<title>Rust &amp; &lt;Go&gt;</title>"));
    assert!(xml.contains("<summary>A &lt; B &amp; C</summary>"));
    assert!(xml.contains("<updated>2026-08-09T00:00:00Z</updated>"));
    assert!(xml.contains("<updated>2025-01-01T16:00:00Z</updated>"));
    assert!(!xml.contains("../bad"));
    let tag = read("dist/feeds/tags/日本語.xml");
    roxmltree::Document::parse(&tag).unwrap();
    assert_eq!(tag.matches("<entry>").count(), 1);
    assert!(tag.contains("https://example.org/feeds/tags/%E6%97%A5%E6%9C%AC%E8%AA%9E.xml"));
    let xml = read("dist/sitemap.xml");
    let map = roxmltree::Document::parse(&xml).unwrap();
    let urls: Vec<_> = map
        .descendants()
        .filter(|n| n.has_tag_name("loc"))
        .map(|node| node.text().unwrap())
        .collect();
    assert_eq!(urls.len(), 8);
    assert!(urls.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(urls.contains(&"https://example.org/tags/news/"));
    assert!(urls.contains(&"https://example.org/posts/intro/"));
    assert!(!xml.contains("404") && !xml.contains("draft"));
}

#[test]
fn rejects_invalid_sources_and_unsafe_output_before_replacing_dist() {
    let _site = fixture();
    let initial = output_tree("dist");
    for roots in [
        "[]",
        "['missing']",
        "['.']",
        "['../src']",
        "['src/content','src']",
        "['pages','pages']",
        "['layouts']",
        "['partials']",
        "['public']",
        "['dist']",
        "['.git']",
        "['C:/temp']",
    ] {
        write(
            "vss.toml",
            &CONFIG.replace("[\"src/content\", \"pages\"]", roots),
        );
        assert!(build().is_err(), "{roots}");
    }
    for invalid in [
        CONFIG.replace("https://example.org", "mailto:invalid"),
        CONFIG.replace("models", "../models"),
        CONFIG.replace("shell.html", "../template.html"),
        CONFIG.replace("shell.html", "dist/index.html"),
        CONFIG.replace("https://example.org", "https://example.org/blog/?preview"),
        CONFIG.replace("https://example.org", "https://example.org/blog/#part"),
        CONFIG.replace(
            "https://example.org",
            "https://user:password@example.org/blog/",
        ),
    ] {
        write("vss.toml", &invalid);
        assert!(build().is_err());
    }
    write("vss.toml", CONFIG);
    for shell in ["<html></html>", "{{{body}}}{{{body}}}"] {
        write("shell.html", shell);
        assert!(build().is_err());
    }
    write("shell.html", SHELL);
    assert_eq!(output_tree("dist"), initial);
    write("dist/.gitignore", "# unmanaged");
    assert!(build().unwrap_err().to_string().contains("unrecognized"));
    assert_eq!(read("dist/.gitignore"), "# unmanaged");
}

#[test]
fn refuses_collisions_instead_of_overwriting_static_files_or_pages() {
    let _site = fixture();
    let initial = output_tree("dist");
    for path in [
        "src/content/index.md",
        "pages/posts/hello/index.md",
        "pages/tags/news.md",
        "public/posts/hello/index.html",
        "public/feed.xml",
        "public/feeds/tags/news.xml",
        "public/sitemap.xml",
    ] {
        write(path, "duplicate");
        let error = build().unwrap_err();
        assert!(
            format!("{error:#}").contains("collision"),
            "{path}: {error:#}"
        );
        assert_eq!(output_tree("dist"), initial);
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn changing_membership_and_shell_refreshes_every_output_and_recovers_after_errors() {
    let site = fixture();
    let mut builder = site.builder();
    let changed = ChangedFile::Markdown(site.path(HELLO));
    write(HELLO, &POST.replace("2026-08-09 21:30", "2026-02-30"));
    let old = output_tree("dist");
    assert!(builder.rebuild(std::slice::from_ref(&changed)).is_err());
    assert_eq!(old, output_tree("dist"));
    write(HELLO, "---\ndraft: true\n---\nSECRET");
    builder.rebuild(&[changed]).unwrap();
    assert!(!Path::new("dist/posts/hello/index.html").exists());
    assert!(!Path::new("dist/feeds/tags/news.xml").exists());
    assert!(!Path::new("dist/tags/news/index.html").exists());
    assert!(read("dist/index.html").contains("Older"));
    assert!(!read("dist/sitemap.xml").contains("/posts/hello/"));
    assert!(!read("dist/feed.xml").contains("/posts/hello/"));
    matches_full_build("dist");
    write("shell.html", &SHELL.replace("Home", "Changed"));
    builder
        .rebuild(&[ChangedFile::Template(site.path("shell.html"))])
        .unwrap();
    assert!(read("dist/posts/other/index.html").contains("Changed"));
    fs::remove_file(OTHER).unwrap();
    builder
        .rebuild(&[ChangedFile::Deleted(site.path(OTHER))])
        .unwrap();
    let feed = read("dist/feed.xml");
    assert!(feed.contains("1970-01-01T00:00:00Z") && !feed.contains("<entry>"));
    matches_full_build("dist");
}

#[test]
fn previews_keep_original_images_and_links_and_refresh_after_static_changes() {
    let site = fixture();
    write(
        "vss.toml",
        &format!(
            "{CONFIG}\n[build.images]\nenable=true\npreview_width=40\ndisplay_width=20\nlist_width=10\n"
        ),
    );
    image::RgbImage::new(80, 40)
        .save("public/photo.png")
        .unwrap();
    write(
        "pages/gallery.md",
        "![First](/photo.png)\n\n[![Link](/photo.png)](/other/)\n\n- ![Last](/photo.png)",
    );
    build().unwrap();
    let page = read("dist/gallery/index.html");
    let doc = Document::from(page.as_str());
    assert_eq!(doc.select("picture").length(), 3);
    assert_eq!(doc.select("a[href='/photo.png'] picture").length(), 2);
    assert_eq!(doc.select("a[href='/other/'] picture").length(), 1);
    assert_eq!(doc.select("img[loading=lazy]").length(), 2);
    assert_eq!(
        doc.select("img[alt=First]").attr("height").as_deref(),
        Some("10")
    );
    assert_eq!(doc.select("li img").attr("width").as_deref(), Some("10"));
    assert_eq!(image::image_dimensions("dist/photo.png").unwrap(), (80, 40));
    assert_eq!(
        image::image_dimensions("dist/previews/photo.png").unwrap(),
        (40, 20)
    );
    let mut builder = site.builder();
    let changed = ChangedFile::Static(site.path("public/photo.png"));
    for height in [7, 9] {
        image::RgbImage::new(24, height)
            .save("public/photo.png")
            .unwrap();
        builder.rebuild(std::slice::from_ref(&changed)).unwrap();
        assert_eq!(
            image::image_dimensions("dist/previews/photo.png").unwrap(),
            (24, height)
        );
    }
    matches_full_build("dist");
    let before = output_tree("dist");
    for src in [
        "https://example.org/photo.png",
        "//example.org/photo.png",
        "/%2e%2e/photo.png",
        "/models/secret",
        "/.env",
        "/not-found.png",
    ] {
        write("pages/gallery.md", &format!("![Photo]({src})"));
        assert!(build().is_err(), "{src}");
        assert_eq!(output_tree("dist"), before);
    }
    write("pages/gallery.md", "![Photo](/photo.png)");
    write("public/previews/photo.png", "duplicate");
    assert!(build().is_err());
    assert_eq!(output_tree("dist"), before);
}

#[cfg(unix)]
#[test]
fn never_follows_symlinks_to_content_or_static_images() {
    use std::os::unix::fs::symlink;
    let _site = fixture();
    symlink("../docs", "src/outside").unwrap();
    symlink("../../docs/readme.md", "src/content/link.md").unwrap();
    symlink("../docs/readme.md", "public/link.png").unwrap();
    build().unwrap();
    assert!(!Path::new("dist/link/index.html").exists());
    assert!(!Path::new("dist/link.png").exists());
    write("vss.toml", &CONFIG.replace("src/content", "src/outside"));
    assert!(build().is_err());
}
