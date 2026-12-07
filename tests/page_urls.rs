use std::{fs, path::Path, process::Command};

const LAYOUT: &str = r#"<head>{{#canonical_url}}<link rel="canonical" href="{{canonical_url}}">{{/canonical_url}}</head>
<main data-page="{{page_url}}">{{#posts}}<a href="{{url}}">{{title}}</a>{{/posts}}</main>"#;

fn write(site: &Path, path: &str, contents: &str) {
    let path = site.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn build(site: &Path) {
    let output = Command::new(env!("CARGO_BIN_EXE_vss"))
        .arg("build")
        .current_dir(site)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_page(site: &Path, file: &str, page_url: &str, base: &str, post_url: &str) {
    let html = fs::read_to_string(site.join(file)).unwrap();
    let canonical = if base.is_empty() {
        String::new()
    } else {
        format!(r#"<link rel="canonical" href="{base}{page_url}">"#)
    };
    assert_eq!(
        html,
        format!(
            "<head>{canonical}</head>\n<main data-page=\"{page_url}\"><a href=\"{post_url}\">Post</a></main>"
        ),
        "{file}"
    );
}

#[test]
fn renders_page_urls_with_an_opt_in_canonical_link_and_keeps_listing_links() {
    let site = tempfile::tempdir().unwrap();
    let site = site.path();
    let base = "https://example.com/my%20site";
    write(
        site,
        "vss.toml",
        &format!("base_url = '{base}'\ndist = 'public'"),
    );
    write(site, "layouts/default.html", LAYOUT);
    write(site, "layouts/tags/default.html", LAYOUT);
    write(site, "layouts/404.html", "{{base_url}}: {{title}}");
    write(site, "index.md", "# Home");
    write(site, "about.md", "# About");
    write(site, "404.md", "---\ntitle: Not found\n---\n# Not found");
    write(
        site,
        "posts/日本語 a#%/index.md",
        "---\ntitle: Post\nis_post: true\npost_slug: ignored\ntags: ['日本語 #%']\n---\n# Post",
    );

    build(site);

    let post_url = "/posts/%E6%97%A5%E6%9C%AC%E8%AA%9E%20a%23%25/index.html";
    for (file, page_url) in [
        ("public/index.html", "/index.html"),
        ("public/about.html", "/about.html"),
        ("public/posts/日本語 a#%/index.html", post_url),
        (
            "public/tags/日本語 #%/index.html",
            "/tags/%E6%97%A5%E6%9C%AC%E8%AA%9E%20%23%25/",
        ),
    ] {
        assert_page(site, file, page_url, base, post_url);
    }
    assert_eq!(
        fs::read_to_string(site.join("public/404.html")).unwrap(),
        format!("{base}: Not found")
    );
}

#[test]
fn handles_base_url_variants_and_keeps_the_configured_tag_url_pattern() {
    let site = tempfile::tempdir().unwrap();
    let site = site.path();
    write(site, "layouts/default.html", LAYOUT);
    write(site, "layouts/tags/default.html", LAYOUT);
    write(
        site,
        "example.md",
        "---\ntitle: Post\nis_post: true\ntags: ['C++']\n---\n# Post",
    );

    for (base_setting, canonical_base) in [
        ("base_url = 'http://example.com'", "http://example.com"),
        ("base_url = 'http://example.com/'", "http://example.com"),
        (
            "base_url = 'https://example.com/blog/'",
            "https://example.com/blog",
        ),
        ("", ""),
        ("base_url = ''", ""),
        ("base_url = '/preview'", ""),
        ("base_url = 'ftp://example.com'", ""),
        ("base_url = 'https://example.com/?preview=1'", ""),
        ("base_url = 'https://example.com/#preview'", ""),
        ("base_url = 'https://user:password@example.com/'", ""),
    ] {
        write(
            site,
            "vss.toml",
            &format!("{base_setting}\n[build.tags]\nurl_pattern = '/topics/{{tag}}.html'"),
        );
        build(site);
        let post_url = "/example.html";
        assert_page(
            site,
            "dist/example.html",
            post_url,
            canonical_base,
            post_url,
        );
        assert_page(
            site,
            "dist/topics/C++.html",
            "/topics/C%2B%2B.html",
            canonical_base,
            post_url,
        );
    }
}
