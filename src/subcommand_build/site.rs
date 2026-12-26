use super::*;

#[derive(Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub(super) enum StaticSource {
    Directory(String),
    Filtered {
        directory: String,
        exclude: Vec<String>,
    },
}

impl Default for StaticSource {
    fn default() -> Self {
        Self::Directory("static".into())
    }
}

impl StaticSource {
    pub(super) fn excluded(&self, relative: &Path) -> bool {
        let Self::Filtered { exclude, .. } = self else {
            return false;
        };
        exclude.iter().any(|item| {
            let path = Path::new(item);
            relative.components().count() >= path.components().count()
                && relative
                    .iter()
                    .zip(path)
                    .all(|(a, b)| a.eq_ignore_ascii_case(b))
        })
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub(super) struct PostsConfig {
    pub directory: Option<String>,
    pub author: String,
    pub recent: usize,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub(super) struct FeedConfig {
    pub enable: bool,
    pub title: String,
    pub by_tag: bool,
}

impl Config {
    pub(crate) fn pretty_urls(&self) -> bool {
        self.build.pretty_urls
    }

    pub(crate) fn static_dir(&self) -> &str {
        match &self.r#static {
            StaticSource::Directory(dir) | StaticSource::Filtered { directory: dir, .. } => dir,
        }
    }

    pub(super) fn validate_sources(&self, root: &Path) -> Result<()> {
        let dist = absolute_path(root, Path::new(&self.dist));
        let mut inputs = vec![
            root.join(self.static_dir()),
            root.join(&self.layouts),
            root.join(PARTIALS_DIR),
        ];
        if let StaticSource::Filtered { exclude, .. } = &self.r#static {
            for path in exclude {
                validate_relative(path, "static.exclude")?;
            }
        }
        if let Some(roots) = &self.build.content_roots {
            anyhow::ensure!(!roots.is_empty(), "build.content_roots must not be empty");
            for name in roots {
                validate_relative(name, "build.content_roots")?;
                let dir = site_directory(root, name, "build.content_roots")?;
                ensure_no_symlink_ancestors(&dir, "build.content_roots")?;
                anyhow::ensure!(
                    dir.is_dir()
                        && !has_private_source_component(root, &dir)?
                        && !name.split('/').any(|part| part.starts_with('.')),
                    "Invalid content root: {name}"
                );
                for other in inputs.iter().chain([&dist]) {
                    anyhow::ensure!(
                        !paths_overlap(&dir, other)?,
                        "Content root {name} overlaps {}",
                        other.display()
                    );
                }
                inputs.push(dir);
            }
        }
        if let Some(shell) = &self.build.shell {
            validate_relative(shell, "build.shell")?;
            let path = site_directory(root, shell, "build.shell")?;
            anyhow::ensure!(
                path.extension().is_some_and(|e| e == "html")
                    && !has_private_source_component(root, &path)?
                    && !paths_overlap(&dist, &path)?
                    && !paths_overlap(&inputs[0], &path)?,
                "build.shell must point to an HTML file outside dist and static"
            );
            ensure_source_path(&path)?;
        }
        if let Some(directory) = &self.build.posts.directory {
            validate_relative(directory, "build.posts.directory")?;
        }
        if self.build.feed.enable || self.build.sitemap {
            anyhow::ensure!(
                !self.canonical("/").is_empty(),
                "Atom and sitemap require an absolute HTTP(S) base_url without credentials, query or fragment"
            );
        }
        if self.build.feed.enable {
            anyhow::ensure!(
                !self.build.posts.author.trim().is_empty(),
                "Atom requires build.posts.author"
            );
            anyhow::ensure!(
                !self.build.feed.by_tag || self.build.tags.enable,
                "Tag feeds require build.tags.enable"
            );
        }
        self.build.images.validate()?;
        Ok(())
    }

    // サイト全体にまたがる出力は、公開対象を確定してからまとめて置き換える。
    pub(super) fn staged(&self) -> bool {
        self.build.content_roots.is_some()
            || self.build.pretty_urls
            || self.build.sitemap
            || self.build.feed.enable
            || self.build.images.enable
            || self.build.protect_dist
    }

    pub(super) fn content_path<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        match &self.build.content_roots {
            Some(roots) => roots.iter().find_map(|root| path.strip_prefix(root).ok()),
            None => Some(path),
        }
    }

    pub(super) fn page_path(&self, source: &Path) -> Result<PathBuf> {
        let path = self
            .content_path(source)
            .context("Page outside configured content roots")?;
        let html = path.with_extension("html");
        if self.build.pretty_urls && !html.ends_with("index.html") && html != Path::new("404.html")
        {
            let dir = path.with_extension("");
            validate_relative(&template_path_key(&dir), "pretty URL")?;
            return Ok(dir.join("index.html"));
        }
        Ok(html)
    }

    pub(super) fn page_url(&self, html: &Path) -> String {
        if self.build.pretty_urls && html.ends_with("index.html") {
            let path = template_path_key(html);
            return encoded_site_path(path.strip_suffix("index.html").unwrap());
        }
        markdown_page_url(html)
    }

    pub(super) fn canonical(&self, url: &str) -> String {
        resolve_canonical_url(&self.base_url, url)
    }

    pub(crate) fn is_shell(&self, relative: &Path) -> bool {
        self.build
            .shell
            .as_deref()
            .is_some_and(|s| relative == Path::new(s))
    }

    pub(crate) fn watches(&self, root: &Path, path: &Path) -> bool {
        let Ok(relative) = path.strip_prefix(root) else {
            return false;
        };
        if relative
            .iter()
            .any(|part| part.to_string_lossy().starts_with(".vss-build-"))
        {
            return false;
        }
        if self.is_shell(relative) || relative.starts_with(&self.layouts) {
            return true;
        }
        if let Ok(part) = relative.strip_prefix(self.static_dir()) {
            return !self.r#static.excluded(part) && is_public_static_path(part);
        }
        let Some(roots) = &self.build.content_roots else {
            return true;
        };
        if relative
            .iter()
            .any(|part| part.to_string_lossy().starts_with('.'))
        {
            return false;
        }
        relative.starts_with(PARTIALS_DIR)
            || roots
                .iter()
                .any(|dir| relative.starts_with(dir) || Path::new(dir).starts_with(relative))
    }
}

fn validate_relative(value: &str, key: &str) -> Result<()> {
    anyhow::ensure!(
        !value.contains([':', '\\'])
            && !value.chars().any(char::is_control)
            && value
                .split('/')
                .all(|part| !matches!(part, "" | "." | "..") && !part.ends_with(['.', ' '])),
        "{key} must be a relative path with normal components: {value}"
    );
    Ok(())
}

pub(super) fn read_page(path: &Path, config: &Config) -> Result<(FrontMatter, String)> {
    let content = read_source_file(path)
        .with_context(|| format!("Failed to read markdown file: {}", path.display()))?;
    let (mut page, body) = parse_frontmatter(&content)
        .with_context(|| format!("Failed to parse markdown file: {}", path.display()))?;
    if !page.draft {
        let defaults = &config.build.posts;
        let relative = config.content_path(path).context("Invalid content path")?;
        let in_posts = defaults.directory.as_ref().is_some_and(|dir| {
            relative.starts_with(dir) && relative != Path::new(dir).join("index.md")
        });
        if *page.is_post.get_or_insert(in_posts) {
            if page.author.is_empty() {
                page.author.clone_from(&defaults.author);
            }
            if page.pub_datetime.is_empty()
                && defaults.directory.is_some()
                && let TextField::Text(date) = &page.date
            {
                // タイムゾーンのない時刻にはオフセットを推測せず、原稿の日付だけを使う。
                page.pub_datetime = if let Ok(local) = time::PrimitiveDateTime::parse(
                    date,
                    format_description!("[year]-[month]-[day] [hour]:[minute]"),
                ) {
                    page.local_time = Some(local.time());
                    local.date().to_string()
                } else {
                    date.clone()
                };
            }
        }
    }
    Ok((page, body))
}

// これまで無視していた任意の YAML 値を文字列として強制しない。
#[derive(Debug, Default, Deserialize)]
#[serde(untagged)]
pub(super) enum TextField {
    Text(String),
    Other(serde::de::IgnoredAny),
    #[default]
    Missing,
}
