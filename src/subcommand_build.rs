use anyhow::{Context, Result};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use ramhorns::Content;
use serde::{
    Deserialize, Deserializer,
    de::{self, SeqAccess, Visitor},
};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Component, Path, PathBuf},
    time::Instant,
};
use time::{
    Date, OffsetDateTime, format_description::well_known::Rfc3339, macros::format_description,
};
use walkdir::WalkDir;

/// 変更されたファイルの種別
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ChangedFile {
    /// Markdown ファイルの変更
    Markdown(PathBuf),
    /// 静的ファイルの変更
    Static(PathBuf),
    /// テンプレートファイルの変更
    Template(PathBuf),
    /// 設定ファイルの変更
    Config,
    /// ファイル削除
    Deleted(PathBuf),
}

const PARTIALS_DIR: &str = "partials";
const MAX_FRONTMATTER_BYTES: usize = 65_536;
const MAX_TAGS: usize = 128;
const MAX_TAG_BYTES: usize = 256;
const URL_SEGMENT_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

mod headings;
mod html;
mod images;
mod output;
mod site;
mod xml;

use site::{FeedConfig, PostsConfig, StaticSource, TextField, read_page};

#[cfg(test)]
mod tests;

/// vss.toml の設定構造
#[derive(Debug, Deserialize)]
pub(crate) struct Config {
    #[serde(default = "default_site_title")]
    site_title: String,
    #[serde(default)]
    site_description: String,
    #[serde(default)]
    base_url: String,
    #[serde(default = "default_dist")]
    pub(crate) dist: String,
    #[serde(default)]
    r#static: StaticSource,
    #[serde(default = "default_layouts")]
    pub(crate) layouts: String,
    #[serde(default)]
    build: BuildConfig,
}

#[derive(Debug, Deserialize, Default)]
struct BuildConfig {
    #[serde(default)]
    ignore_files: Vec<String>,
    #[serde(default)]
    content_roots: Option<Vec<String>>,
    #[serde(default)]
    pretty_urls: bool,
    #[serde(default)]
    protect_dist: bool,
    #[serde(default)]
    shell: Option<String>,
    #[serde(default)]
    posts: PostsConfig,
    #[serde(default)]
    sitemap: bool,
    #[serde(default)]
    feed: FeedConfig,
    #[serde(default)]
    html: html::HtmlConfig,
    #[serde(default)]
    images: images::ImageConfig,
    #[serde(default)]
    markdown: MarkdownConfig,
    #[serde(default)]
    tags: TagsConfig,
}

#[derive(Debug, Deserialize, Default)]
struct MarkdownConfig {
    #[serde(default)]
    allow_dangerous_html: bool,
    #[serde(default)]
    heading_anchors: bool,
    #[serde(default)]
    heading_ids: bool,
    #[serde(default)]
    reserved_ids: Vec<String>,
    #[serde(default)]
    toc_min_headings: usize,
}

#[derive(Debug, Deserialize)]
struct TagsConfig {
    #[serde(default = "default_tags_enable")]
    enable: bool,
    #[serde(default = "default_tags_template")]
    template: String,
    #[serde(default = "default_tags_url_pattern")]
    url_pattern: String,
}

impl Default for TagsConfig {
    fn default() -> Self {
        Self {
            enable: default_tags_enable(),
            template: default_tags_template(),
            url_pattern: default_tags_url_pattern(),
        }
    }
}

fn default_tags_enable() -> bool {
    true
}

fn default_tags_template() -> String {
    "tags/default.html".to_string()
}

fn default_tags_url_pattern() -> String {
    "/tags/{tag}/".to_string()
}

fn default_site_title() -> String {
    "vss site".to_string()
}

fn default_dist() -> String {
    "dist".to_string()
}

fn default_layouts() -> String {
    "layouts".to_string()
}

/// タグ名が安全かどうかを検証する
/// パストラバーサル攻撃を防ぐため、危険な文字列を含むタグ名を拒否する
fn is_safe_tag_name(tag: &str) -> bool {
    // 空のタグ名は不正
    if tag.is_empty() || tag == "." {
        return false;
    }

    // パストラバーサルシーケンスを含む場合は不正
    if tag.contains("..") || tag.contains('/') || tag.contains('\\') {
        return false;
    }

    // URL スキーム、Windows のドライブ接頭辞、制御文字を受け付けない。
    if tag.contains([':', '?', '*', '<', '>', '|', '"'])
        || tag.chars().any(char::is_control)
        || tag.ends_with(['.', ' '])
    {
        return false;
    }

    // Windows は拡張子付き・大小文字違いのデバイス名も予約している。
    let stem = tag
        .split('.')
        .next()
        .unwrap()
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    if let Some(number) = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        && matches!(
            number,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        )
    {
        return false;
    }
    true
}

/// YAML frontmatter の構造
#[derive(Debug, Deserialize, Default)]
struct FrontMatter {
    #[serde(default, deserialize_with = "deserialize_boolean")]
    draft: bool,
    #[serde(default, deserialize_with = "deserialize_post_flag")]
    is_post: Option<bool>,
    #[serde(default)]
    date: TextField,
    #[serde(skip)]
    local_time: Option<time::Time>,
    #[serde(default)]
    subtitle: TextField,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    pub_datetime: String,
    #[serde(default)]
    post_slug: String,
    #[serde(default)]
    og_image: String,
    #[serde(default, deserialize_with = "deserialize_tags")]
    tags: Option<Vec<String>>,
}

fn deserialize_post_flag<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<bool>, D::Error> {
    deserialize_boolean(deserializer).map(Some)
}

// YAML の文字列から bool への暗黙変換を避け、誤記を公開扱いにしない。
fn deserialize_boolean<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    struct BooleanVisitor;

    impl Visitor<'_> for BooleanVisitor {
        type Value = bool;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a boolean (true or false)")
        }

        fn visit_bool<E: de::Error>(self, value: bool) -> Result<bool, E> {
            Ok(value)
        }
    }

    deserializer.deserialize_any(BooleanVisitor)
}

fn deserialize_tags<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<String>>, D::Error> {
    struct TagsVisitor;

    impl<'de> Visitor<'de> for TagsVisitor {
        type Value = Option<Vec<String>>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(
                formatter,
                "at most {MAX_TAGS} tags of at most {MAX_TAG_BYTES} bytes each"
            )
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_some<D: Deserializer<'de>>(
            self,
            deserializer: D,
        ) -> Result<Self::Value, D::Error> {
            deserializer.deserialize_seq(self)
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Self::Value, A::Error> {
            let mut tags = Vec::new();
            while let Some(tag) = sequence.next_element::<String>()? {
                if tags.len() == MAX_TAGS {
                    return Err(de::Error::custom(format!(
                        "Too many tags (maximum {MAX_TAGS})"
                    )));
                }
                if tag.len() > MAX_TAG_BYTES {
                    return Err(de::Error::custom(format!(
                        "Tag exceeds {MAX_TAG_BYTES} bytes"
                    )));
                }
                tags.push(tag);
            }
            Ok(Some(tags))
        }
    }

    deserializer.deserialize_option(TagsVisitor)
}

/// テンプレートレンダリング用のコンテキスト
#[derive(Content)]
struct RenderContext<'a> {
    site_title: String,
    site_description: String,
    base_url: String,
    page_url: String,
    canonical_url: String,
    contents: String,
    title: String,
    subtitle: &'a str,
    is_404: bool,
    is_post: bool,
    has_toc: bool,
    toc: Vec<&'a headings::Heading>,
    description: String,
    author: String,
    pub_datetime: String,
    post_slug: String,
    og_image: String,
    og_image_url: String,
    has_tags: bool,
    tags: Vec<Tag>,
    has_headings: bool,
    headings: &'a [headings::Heading],
    #[ramhorns(flatten)]
    index: &'a PostIndex<'a>,
    // ramhorns はドットを含む名前をそのまま参照するため、partials.* を展開する。
    #[ramhorns(flatten)]
    partials: &'a HashMap<String, String>,
}

/// タグ表示用の構造体
#[derive(Content)]
struct Tag {
    name: String,
    url: String,
}

/// 公開ページのメタデータ。記事一覧は is_post で明示的に選別する。
#[derive(Content, Debug, PartialEq, Eq)]
struct PostMetadata {
    #[ramhorns(skip)]
    local_time: Option<time::Time>,
    is_post: bool,
    title: String,
    description: String,
    author: String,
    pub_datetime: String,
    url: String,
    tags: Option<Vec<String>>,
}

/// 通常ページに提供する記事一覧と、その記事だけから集計したタグ一覧。
#[derive(Content)]
struct PostIndex<'a> {
    posts: Vec<&'a PostMetadata>,
    recent_posts: Vec<&'a PostMetadata>,
    all_tags: Vec<TagSummary>,
}

#[derive(Content)]
struct TagSummary {
    name: String,
    url: String,
    count: usize,
}

impl<'a> PostIndex<'a> {
    fn new(posts: &'a [PostMetadata], config: &Config) -> Self {
        let posts: Vec<_> = posts.iter().filter(|post| post.is_post).collect();
        let mut counts = HashMap::new();
        for post in &posts {
            // 同じ記事で重複したタグは 1 件として数える。
            let tags: HashSet<_> = post
                .tags
                .iter()
                .flatten()
                .filter(|tag| is_safe_tag_name(tag))
                .collect();
            for tag in tags {
                *counts.entry(tag).or_insert(0) += 1;
            }
        }
        let mut all_tags: Vec<_> = counts
            .into_iter()
            .map(|(name, count)| TagSummary {
                name: name.clone(),
                url: tag_url(config, name),
                count,
            })
            .collect();
        all_tags.sort_by(|a, b| a.name.cmp(&b.name));
        let recent_posts = posts
            .iter()
            .copied()
            .take(config.build.posts.recent)
            .collect();
        Self {
            posts,
            all_tags,
            recent_posts,
        }
    }
}

/// タグページのレンダリングコンテキスト
#[derive(Content)]
struct TagPageContext<'a> {
    site_title: String,
    site_description: String,
    base_url: String,
    title: String,
    page_url: String,
    canonical_url: String,
    tag_name: String,
    posts: Vec<&'a PostMetadata>,
    #[ramhorns(flatten)]
    partials: &'a HashMap<String, String>,
}

/// 設定ファイルを読み込む
pub(crate) fn load_config(path: &Path) -> Result<Config> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    let config: Config = toml::from_str(&content)
        .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
    let pattern = &config.build.tags.url_pattern;
    let relative = pattern.trim_start_matches('/');
    anyhow::ensure!(
        !relative.is_empty()
            && !pattern.starts_with("//")
            && !pattern.contains([':', '\\'])
            && !pattern.chars().any(char::is_control)
            && !relative.split('/').any(|part| matches!(part, "." | "..")),
        "Tag URL pattern must be a path inside the site"
    );
    let root = std::env::current_dir().context("Failed to get current directory")?;
    for (setting, value) in [
        ("static", config.static_dir()),
        ("layouts", &config.layouts),
    ] {
        let directory = site_directory(&root, value, setting)?;
        anyhow::ensure!(
            !has_private_source_component(&root, &directory)?,
            "{setting} must not refer to private directories"
        );
    }
    validate_dist(&config, path)?;
    config.validate_sources(&root)?;
    Ok(config)
}

/// 設定パスは OS にかかわらずサイト内の相対パスだけを受け付ける。
fn site_directory(root: &Path, value: &str, setting: &str) -> Result<PathBuf> {
    anyhow::ensure!(
        !value.is_empty()
            && !Path::new(value).is_absolute()
            && !value.contains([':', '\\'])
            && !value.chars().any(char::is_control)
            && !value.split('/').any(|part| part == ".."),
        "{setting} must be a relative directory inside the site"
    );
    let directory = absolute_path(root, Path::new(value));
    anyhow::ensure!(
        directory != root && directory.starts_with(root),
        "{setting} must not be the site root or outside the site"
    );
    Ok(directory)
}

fn has_private_source_component(root: &Path, directory: &Path) -> Result<bool> {
    for ancestor in directory.ancestors().take_while(|path| *path != root) {
        let name = ancestor
            .file_name()
            .context("Invalid source directory")?
            .to_string_lossy();
        // Win32 は末尾のドット・空白を取り除いて解決する。
        let name = name.trim_end_matches(['.', ' ']);
        for private in [".git", ".ssh", ".env"] {
            if name.eq_ignore_ascii_case(private) {
                return Ok(true);
            }
            // Windows の短縮名など、文字列だけでは判別できない別名も拒否する。
            let protected = ancestor
                .parent()
                .context("Invalid source parent")?
                .join(private);
            match same_file::is_same_file(ancestor, protected) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).context("Failed to inspect private source aliases");
                }
            }
        }
    }
    Ok(false)
}

fn ensure_no_symlink_ancestors(path: &Path, setting: &str) -> Result<()> {
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) => anyhow::ensure!(
                !metadata.file_type().is_symlink(),
                "{setting} must not contain symbolic links: {}",
                ancestor.display()
            ),
            // 未作成の出力でも、既存の祖先はすべて検査する。
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("Failed to inspect {setting}: {}", ancestor.display())
                });
            }
        }
    }
    Ok(())
}

// 未作成のパスは字句比較し、既存のパスは Unicode の別名や短縮名も実体で照合する。
fn paths_overlap(left: &Path, right: &Path) -> Result<bool> {
    if left.components().zip(right.components()).all(|(a, b)| {
        a.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&b.as_os_str().to_string_lossy())
    }) {
        return Ok(true);
    }
    for (path, target) in [(left, right), (right, left)] {
        for ancestor in path.ancestors() {
            match same_file::is_same_file(ancestor, target) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).context("Failed to compare input and output paths");
                }
            }
        }
    }
    Ok(false)
}

fn validate_dist(config: &Config, config_path: &Path) -> Result<()> {
    let root = std::env::current_dir().context("Failed to get current directory")?;
    let dist = site_directory(&root, &config.dist, "dist")?;
    for input in [config.static_dir(), &config.layouts, PARTIALS_DIR, ".git"] {
        let input = absolute_path(&root, Path::new(input));
        anyhow::ensure!(
            !paths_overlap(&dist, &input)?,
            "dist must not overlap input or Git directories: {}",
            input.display()
        );
    }
    anyhow::ensure!(
        !paths_overlap(&dist, &absolute_path(&root, config_path))?,
        "dist must not contain the configuration file"
    );
    // Git のメタデータは入れ子でも削除しない。Windows の大小文字も考慮する。
    anyhow::ensure!(
        !dist
            .strip_prefix(&root)?
            .iter()
            .any(|part| part.to_string_lossy().eq_ignore_ascii_case(".git")),
        "dist must not contain Git directories"
    );
    ensure_no_symlink_ancestors(&dist, "dist")
}

/// Frontmatter とコンテンツを解析する
fn parse_frontmatter(content: &str) -> Result<(FrontMatter, String)> {
    // 区切りの抽出では YAML ツリーを作らず、型に直接デシリアライズする。
    struct RawFrontMatter;
    impl gray_matter::engine::Engine for RawFrontMatter {
        fn parse(_: &str) -> gray_matter::Pod {
            gray_matter::Pod::Null
        }
    }

    if let Some((first_line, rest)) = content.split_once('\n')
        && first_line.trim_end() == "---"
    {
        let mut bytes = 0;
        for line in rest.split_inclusive('\n') {
            if line.trim_end() == "---" {
                break;
            }
            bytes += line.len();
            anyhow::ensure!(
                bytes <= MAX_FRONTMATTER_BYTES,
                "Front matter exceeds {MAX_FRONTMATTER_BYTES} bytes"
            );
        }
    }
    let matter = gray_matter::Matter::<RawFrontMatter>::new();
    let parsed = matter.parse(content);

    let frontmatter = if parsed.matter.is_empty() {
        FrontMatter::default()
    } else {
        serde_saphyr::from_str(&parsed.matter).context("Invalid YAML front matter")?
    };

    Ok((frontmatter, parsed.content))
}

fn resolve_canonical_url(base_url: &str, page_url: &str) -> String {
    // 既存のビルドを壊さず、公開 URL として使えない base_url では canonical を提供しない。
    let Some(mut base) = url::Url::parse(base_url).ok().filter(|base| {
        matches!(base.scheme(), "http" | "https")
            && base.host_str().is_some()
            && base.username().is_empty()
            && base.password().is_none()
            && base.query().is_none()
            && base.fragment().is_none()
    }) else {
        return String::new();
    };
    // 先頭に / を持つエンコード済みパスを、base_url の公開先パスに連結する。
    base.set_path(&format!("{}{page_url}", base.path().trim_end_matches('/')));
    base.into()
}

/// OGP 画像の URL を解決する。未指定時は空文字、base_url 未指定時はルート相対にする。
fn resolve_og_image_url(image: &str, base_url: &str) -> Result<String> {
    anyhow::ensure!(
        !image.chars().any(char::is_control),
        "og_image must not contain control characters"
    );
    let image = image.trim();
    if image.is_empty() {
        return Ok(String::new());
    }
    anyhow::ensure!(
        !image.starts_with("//") && !image.contains('\\'),
        "og_image must be an HTTP(S) URL or a site image path"
    );
    match url::Url::parse(image) {
        Ok(url) => {
            anyhow::ensure!(
                matches!(url.scheme(), "http" | "https") && url.host_str().is_some(),
                "og_image must use HTTP or HTTPS"
            );
            return Ok(url.to_string());
        }
        Err(url::ParseError::RelativeUrlWithoutBase) => {}
        Err(error) => return Err(error).context("Invalid og_image URL"),
    }

    // base_url をディレクトリとして扱い、画像パスを標準の URL 規則で解決する。
    // 未指定時だけ仮のオリジンを使い、返す値からは取り除く。
    let base = if base_url.is_empty() {
        "https://vss.invalid/".to_string()
    } else {
        format!("{}/", base_url.trim_end_matches('/'))
    };
    let base = url::Url::parse(&base).context("Invalid base_url for og_image")?;
    anyhow::ensure!(
        matches!(base.scheme(), "http" | "https")
            && base.host_str().is_some()
            && base.query().is_none()
            && base.fragment().is_none(),
        "base_url for og_image must be an HTTP(S) URL without a query or fragment"
    );
    let resolved = base.join(image).context("Failed to resolve og_image URL")?;
    if base_url.is_empty() {
        Ok(resolved[url::Position::BeforePath..].to_string())
    } else {
        Ok(resolved.to_string())
    }
}

/// Markdown を HTML に変換する
fn markdown_to_html(markdown: &str, allow_dangerous_html: bool) -> Result<String> {
    let mut options = markdown::Options::gfm();
    if allow_dangerous_html {
        options.compile.allow_dangerous_html = true;
    }

    markdown::to_html_with_options(markdown, &options)
        .map_err(|e| anyhow::anyhow!("Failed to convert markdown to HTML: {}", e))
}

/// ページとして公開しない Markdown 部品を読み込む。
fn load_markdown_partials(paths: &[PathBuf], config: &Config) -> Result<HashMap<String, String>> {
    let mut partials = HashMap::new();
    for path in paths {
        let content = read_source_file(path)
            .with_context(|| format!("Failed to read markdown partial: {}", path.display()))?;
        let (frontmatter, markdown_content) = parse_frontmatter(&content)
            .with_context(|| format!("Failed to parse markdown partial: {}", path.display()))?;
        if frontmatter.draft {
            continue;
        }
        let html = markdown_to_html(
            &markdown_content,
            config.build.markdown.allow_dangerous_html,
        )
        .with_context(|| format!("Failed to convert markdown partial: {}", path.display()))?;
        let relative_path = path.strip_prefix(PARTIALS_DIR)?.with_extension("");
        // テンプレート内では OS によらず / を区切り文字にする。
        let name = relative_path
            .iter()
            .map(|component| component.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        partials.insert(format!("partials.{name}"), html);
    }
    Ok(partials)
}

/// テンプレートを読み込んでキャッシュする
fn load_templates(
    layouts_dir: &str,
    shell: Option<&str>,
) -> Result<HashMap<String, ramhorns::Template<'static>>> {
    let mut templates = HashMap::new();
    let shell = shell
        .map(|path| read_source_file(Path::new(path)))
        .transpose()?;
    if let Some(shell) = &shell {
        anyhow::ensure!(
            shell.matches("{{{body}}}").count() == 1,
            "build.shell requires exactly one {{{{{{body}}}}}} placeholder"
        );
    }
    let root = std::env::current_dir().context("Failed to get current directory")?;
    let layouts_path = absolute_path(&root, Path::new(layouts_dir));
    for path in source_files(&layouts_path, Some("html"), &[], false)? {
        let template_content = read_source_file(&path)
            .with_context(|| format!("Failed to read template: {}", path.display()))?;
        let template_content = match &shell {
            Some(shell) => shell.replace("{{{body}}}", template_content.trim_end()),
            None => template_content,
        };
        let template = ramhorns::Template::new(template_content)
            .with_context(|| format!("Failed to parse template: {}", path.display()))?;

        // layouts/ からの相対パスをキーとする
        if let Ok(rel_path) = path.strip_prefix(&layouts_path) {
            let key = template_path_key(rel_path);
            templates.insert(key, template);
        }
    }

    Ok(templates)
}

// 設定・キャッシュ・増分更新で、OS によらず / 区切りのキーを使う。
fn template_path_key(path: &Path) -> String {
    path.iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Markdown が使用するテンプレートのキーを優先順位に従って検索する。
fn determine_template_key<'a>(
    templates: &'a HashMap<String, ramhorns::Template<'static>>,
    html_path: &str,
) -> Option<&'a str> {
    if let Some((key, _)) = templates.get_key_value(&template_path_key(Path::new(html_path))) {
        return Some(key);
    }
    if let Some(dir) = Path::new(html_path).parent() {
        let key = format!("{}/default.html", template_path_key(dir));
        if let Some((key, _)) = templates.get_key_value(&key) {
            return Some(key);
        }
    }
    templates
        .get_key_value("default.html")
        .map(|(key, _)| key.as_str())
}

fn lookup_template<'a>(
    templates: &'a HashMap<String, ramhorns::Template<'static>>,
    html_path: &str,
) -> Option<&'a ramhorns::Template<'static>> {
    determine_template_key(templates, html_path).and_then(|key| templates.get(key))
}

/// dist ディレクトリを作成する（既存の場合は削除して再作成）
fn create_dist_dir(dist_path: &str) -> Result<()> {
    let path = Path::new(dist_path);
    if path.exists() {
        fs::remove_dir_all(path)
            .with_context(|| format!("Failed to remove existing dist directory: {}", dist_path))?;
    }
    fs::create_dir_all(path)
        .with_context(|| format!("Failed to create dist directory: {}", dist_path))?;
    // サイトルートの .gitignore は変更せず、出力先自身で生成物を除外する。
    fs::write(path.join(".gitignore"), "*\n")
        .with_context(|| format!("Failed to write dist .gitignore: {}", dist_path))?;
    Ok(())
}

/// 静的ファイルを再帰的にコピーする
fn copy_static_files(config: &Config) -> Result<()> {
    let source = Path::new(config.static_dir());
    for path in static_source_files(source, config)? {
        let target = Path::new(&config.dist).join(path.strip_prefix(source)?);
        copy_static_file(&path, &target)?;
    }
    Ok(())
}

/// ビルドコマンドのエントリポイント。
pub fn run(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let config_path: PathBuf = crate::cli::CONFIG_OPTION
        .take(&mut args)
        .then(|a| a.value().parse())?;
    if crate::cli::finish(args, "build")? {
        return Ok(());
    }

    // 処理時間を計測する
    let start = Instant::now();

    // ビルド実行
    if let Err(e) = run_build(&config_path) {
        eprintln!("Build failed: {:#}", e);
        std::process::exit(1);
    }

    let duration = start.elapsed();
    println!("build finished in {} ms", duration.as_millis());
    Ok(())
}

/// 実際のビルド処理
pub fn run_build(config_path: &Path) -> Result<()> {
    let mut config = load_config(config_path)?;
    let (partials, paths) = find_markdown_sources(&config)?;
    let publication = Publication::read(&paths, &config)?;
    output::build(
        &mut config,
        &mut images::PreviewCache::default(),
        &partials,
        &publication,
    )
}

fn render_site(
    config: &Config,
    previews: &mut images::PreviewCache,
    partial_files: &[PathBuf],
    publication: &Publication,
) -> Result<()> {
    create_dist_dir(&config.dist)?;
    copy_static_files(config)?;
    let partials = load_markdown_partials(partial_files, config)?;
    let templates = load_templates(&config.layouts, config.build.shell.as_deref())?;

    let index = PostIndex::new(&publication.posts, config);
    previews.start_build();
    for page in &publication.pages {
        render_page(page, config, &templates, &partials, &index, previews)?;
    }
    generate_tag_pages(&publication.posts, config, &templates, &partials, previews)?;
    xml::generate(config, &publication.posts, &index)?;
    previews.finish_build();

    Ok(())
}

/// 個別の Markdown ファイルを処理する
fn render_page(
    page: &Page,
    config: &Config,
    templates: &HashMap<String, ramhorns::Template<'static>>,
    partials: &HashMap<String, String>,
    index: &PostIndex<'_>,
    previews: &mut images::PreviewCache,
) -> Result<()> {
    let frontmatter = &page.frontmatter;
    let markdown = &config.build.markdown;
    let (html_content, headings) = headings::render(&page.body, markdown)
        .with_context(|| format!("Failed to render Markdown in {}", page.source.display()))?;
    let toc = headings::table_of_contents(&headings, markdown.toc_min_headings);
    let page_url = config.page_url(&page.html_path);
    let html_path_str = page.html_path.to_string_lossy();

    // テンプレートを検索
    let template = lookup_template(templates, &html_path_str)
        .context("No template found (default.html is required)")?;

    // タグ構造体を作成（url_pattern を使用）
    let tags: Vec<Tag> = frontmatter
        .tags
        .as_ref()
        .map(|tags_vec| {
            tags_vec
                .iter()
                .filter(|tag_name| is_safe_tag_name(tag_name))
                .map(|tag_name| Tag {
                    name: tag_name.clone(),
                    url: tag_url(config, tag_name),
                })
                .collect()
        })
        .unwrap_or_default();

    // レンダリングコンテキストを構築
    let has_tags = !tags.is_empty();
    let context = RenderContext {
        site_title: config.site_title.clone(),
        site_description: config.site_description.clone(),
        base_url: config.base_url.clone(),
        contents: html_content,
        subtitle: match &frontmatter.subtitle {
            TextField::Text(s) => s,
            _ => "",
        },
        is_404: page_url == "/404.html",
        canonical_url: config.canonical(&page_url),
        page_url,
        is_post: frontmatter.is_post.unwrap_or(false),
        has_toc: !toc.is_empty(),
        toc,
        title: frontmatter.title.clone(),
        description: frontmatter.description.clone(),
        author: frontmatter.author.clone(),
        pub_datetime: frontmatter.pub_datetime.clone(),
        post_slug: frontmatter.post_slug.clone(),
        og_image: frontmatter.og_image.clone(),
        og_image_url: resolve_og_image_url(&frontmatter.og_image, &config.base_url)
            .with_context(|| format!("Invalid og_image in {}", page.source.display()))?,
        has_tags,
        tags,
        has_headings: !headings.is_empty(),
        headings: &headings,
        index,
        partials,
    };

    // テンプレートをレンダリング
    let rendered = template.render(&context);

    let output_path = Path::new(&config.dist).join(&page.html_path);
    let rendered = html::enhance(rendered, &context.page_url, config, previews)
        .with_context(|| format!("Failed to render {}", page.source.display()))?;
    output::write(config, &output_path, rendered.as_bytes())?;
    println!("Generated: {}", output_path.display());

    Ok(())
}

fn post_metadata(frontmatter: &FrontMatter, url: String) -> PostMetadata {
    PostMetadata {
        local_time: frontmatter.local_time,
        is_post: frontmatter.is_post.unwrap_or(false),
        title: frontmatter.title.clone(),
        description: frontmatter.description.clone(),
        author: frontmatter.author.clone(),
        pub_datetime: frontmatter.pub_datetime.clone(),
        url,
        tags: frontmatter.tags.clone(),
    }
}

/// タグページを生成する（設定を考慮）
fn generate_tag_pages(
    all_posts: &[PostMetadata],
    config: &Config,
    templates: &HashMap<String, ramhorns::Template<'static>>,
    partials: &HashMap<String, String>,
    previews: &mut images::PreviewCache,
) -> Result<()> {
    // タグページ生成が無効な場合は何もしない
    if !config.build.tags.enable {
        println!("Tag page generation is disabled in config");
        return Ok(());
    }

    // タグごとに投稿をグループ化
    let mut tag_to_posts: HashMap<&str, Vec<&PostMetadata>> = HashMap::new();

    for post in all_posts {
        if let Some(tags_vec) = &post.tags {
            for tag_name in tags_vec.iter().collect::<HashSet<_>>() {
                if !is_safe_tag_name(tag_name) {
                    continue;
                }
                tag_to_posts
                    .entry(tag_name.as_str())
                    .or_default()
                    .push(post);
            }
        }
    }

    // 各タグのページを生成
    for (tag_name, posts) in tag_to_posts {
        let page_url = tag_url(config, tag_name);
        let context = TagPageContext {
            title: format!("#{tag_name}"),
            canonical_url: config.canonical(&page_url),
            page_url,
            site_title: config.site_title.clone(),
            site_description: config.site_description.clone(),
            base_url: config.base_url.clone(),
            tag_name: tag_name.to_string(),
            posts,
            partials,
        };

        // テンプレート検索（設定から取得）
        let template = templates
            .get(&config.build.tags.template)
            .with_context(|| {
                format!(
                    "Tag template not found: layouts/{}",
                    config.build.tags.template
                )
            })?;

        // レンダリング
        let rendered = template.render(&context);

        let output_path = tag_output_path(config, tag_name);
        // Git の除外ルールをタグページで上書きしたり、その配下を作成したりしない。
        anyhow::ensure!(
            !paths_overlap(&output_path, &Path::new(&config.dist).join(".gitignore"))
                .context("Failed to check tag output against the generated .gitignore")?,
            "Tag output must not overlap the generated .gitignore: {}",
            output_path.display()
        );

        let rendered = html::enhance(rendered, &context.page_url, config, previews)?;
        output::write(config, &output_path, rendered.as_bytes())?;
        println!("Generated tag page: {}", output_path.display());
    }

    Ok(())
}

fn has_symlink_component(path: &Path) -> Result<bool> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        if fs::symlink_metadata(ancestor)
            .with_context(|| format!("Failed to inspect source path: {}", ancestor.display()))?
            .file_type()
            .is_symlink()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn ensure_source_path(path: &Path) -> Result<()> {
    let root = std::env::current_dir().context("Failed to get current directory")?;
    anyhow::ensure!(
        !has_symlink_component(&absolute_path(&root, path))?,
        "Symbolic links are not supported in source paths: {}",
        path.display()
    );
    Ok(())
}

fn read_source_file(path: &Path) -> Result<String> {
    ensure_source_path(path)?;
    Ok(fs::read_to_string(path)?)
}

/// リンク先のディレクトリへ降りず、通常ファイルだけを列挙する。
fn source_files(
    directory: &Path,
    extension: Option<&str>,
    excluded: &[PathBuf],
    skip_dot_directories: bool,
) -> Result<Vec<PathBuf>> {
    if !directory.try_exists()? || has_symlink_component(directory)? {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in WalkDir::new(directory)
        .follow_links(false)
        .follow_root_links(false)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            // 探索ルートの名前にかかわらず、配下のドットディレクトリだけを除外する。
            let excluded_dot_directory = skip_dot_directories
                && entry.depth() > 0
                && entry.file_type().is_dir()
                && entry.file_name().to_string_lossy().starts_with('.');
            !excluded_dot_directory && !excluded.iter().any(|path| entry.path().starts_with(path))
        })
    {
        let entry = entry.context("Failed to enumerate source files")?;
        if entry.file_type().is_file()
            && extension
                .is_none_or(|ext| entry.path().extension().is_some_and(|value| value == ext))
        {
            files.push(entry.into_path());
        }
    }
    Ok(files)
}

/// 存在しないパスも扱えるように、字句的に絶対パスへ正規化する。
pub(crate) fn absolute_path(root: &Path, path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in root.join(path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            component => normalized.push(component.as_os_str()),
        }
    }
    normalized
}

fn site_relative_path(root: &Path, path: &Path) -> Result<PathBuf> {
    let absolute = absolute_path(root, path);
    let mut components = absolute.components();
    for (index, expected) in root.components().enumerate() {
        #[cfg(not(windows))]
        let _ = index;
        let actual = components.next();
        if actual == Some(expected) {
            continue;
        }
        // canonicalize / notify が返す拡張長プレフィックスも同じサイトとして扱う。
        // ファイル名や祖先は解決せず、削除済み入力でもサイト外を受理しない。
        #[cfg(windows)]
        if let (Component::Prefix(expected), Some(Component::Prefix(actual))) = (expected, actual) {
            use std::path::Prefix::{Disk, UNC, VerbatimDisk, VerbatimUNC};
            let equivalent = match (expected.kind(), actual.kind()) {
                (Disk(left) | VerbatimDisk(left), Disk(right) | VerbatimDisk(right)) => {
                    left.eq_ignore_ascii_case(&right)
                }
                (UNC(ls, lp) | VerbatimUNC(ls, lp), UNC(rs, rp) | VerbatimUNC(rs, rp)) => {
                    ls == rs && lp == rp
                }
                _ => false,
            };
            if equivalent {
                continue;
            }
        }
        // TEMP などの 8.3 形式と canonicalize の長い名前を、既存の祖先だけで照合する。
        #[cfg(windows)]
        if matches!(
            (expected, actual),
            (Component::Normal(_), Some(Component::Normal(_)))
        ) {
            let expected: PathBuf = root.components().take(index + 1).collect();
            let actual: PathBuf = absolute.components().take(index + 1).collect();
            match same_file::is_same_file(expected, actual) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).context("Failed to compare changed path ancestors");
                }
            }
        }
        anyhow::bail!("Changed path is outside the site: {}", path.display());
    }
    Ok(components.as_path().to_path_buf())
}

fn find_markdown_sources(config: &Config) -> Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let root = std::env::current_dir().context("Failed to get current directory")?;
    let mut files = Vec::new();
    if let Some(roots) = &config.build.content_roots {
        for dir in roots.iter().map(String::as_str).chain([PARTIALS_DIR]) {
            files.extend(
                source_files(&root.join(dir), Some("md"), &[], true)?
                    .into_iter()
                    .filter(|file| !file.file_name().unwrap().to_string_lossy().starts_with('.')),
            );
        }
    } else {
        let dist = absolute_path(&root, Path::new(&config.dist));
        let mut excluded = vec![dist];
        if matches!(config.r#static, StaticSource::Filtered { .. }) {
            excluded.push(absolute_path(&root, Path::new(config.static_dir())));
        }
        files = source_files(&root, Some("md"), &excluded, true)?;
    }
    Ok(files
        .into_iter()
        .map(|path| path.strip_prefix(&root).unwrap().to_path_buf())
        .filter(|path| {
            let portable = template_path_key(path);
            !config
                .build
                .ignore_files
                .iter()
                .any(|ignore| portable.contains(ignore) || path.to_string_lossy().contains(ignore))
        })
        .partition(|path| path.starts_with(PARTIALS_DIR)))
}

/// 日付のみは UTC 0 時とし、不正・未指定の日付は一覧の末尾に置く。
fn publication_datetime(value: &str) -> Option<i128> {
    OffsetDateTime::parse(value, &Rfc3339)
        .ok()
        .or_else(|| {
            Date::parse(value, format_description!("[year]-[month]-[day]"))
                .ok()
                .map(|date| date.midnight().assume_utc())
        })
        .map(|date| date.unix_timestamp_nanos())
}

/// 一つのビルドでは本文と一覧を同じ原稿から作る。下書きの本文は保持しない。
struct Page {
    source: PathBuf,
    html_path: PathBuf,
    frontmatter: FrontMatter,
    body: String,
}

struct Publication {
    pages: Vec<Page>,
    posts: Vec<PostMetadata>,
}

impl Publication {
    fn read(paths: &[PathBuf], config: &Config) -> Result<Self> {
        let mut pages = Vec::new();
        let mut posts = Vec::new();
        for path in paths {
            let (frontmatter, body) = read_page(path, config)?;
            if frontmatter.draft {
                continue;
            }
            let html_path = config.page_path(path)?;
            let post = post_metadata(&frontmatter, config.page_url(&html_path));
            posts.push((publication_datetime(&post.pub_datetime), post));
            pages.push(Page {
                source: path.clone(),
                html_path,
                frontmatter,
                body,
            });
        }
        posts
            .sort_by(|(a_date, a), (b_date, b)| b_date.cmp(a_date).then_with(|| a.url.cmp(&b.url)));
        let posts = posts.into_iter().map(|(_, post)| post).collect();
        Ok(Self { pages, posts })
    }
}

fn markdown_page_url(html_path: &Path) -> String {
    encoded_site_path(&template_path_key(html_path))
}

fn tag_url(config: &Config, tag: &str) -> String {
    encoded_site_path(&config.build.tags.url_pattern.replace("{tag}", tag))
}

fn encoded_site_path(path: &str) -> String {
    let encoded = path
        .trim_start_matches('/')
        .split('/')
        .map(|segment| utf8_percent_encode(segment, URL_SEGMENT_ENCODE_SET).to_string())
        .collect::<Vec<_>>()
        .join("/");
    format!("/{encoded}")
}

fn tag_output_path(config: &Config, tag: &str) -> PathBuf {
    let path = config.build.tags.url_pattern.replace("{tag}", tag);
    let relative = path.trim_start_matches('/');
    let output = Path::new(&config.dist).join(relative);
    if relative.ends_with('/') {
        output.join("index.html")
    } else {
        output
    }
}

fn tag_output_paths(config: &Config, posts: &[PostMetadata]) -> HashSet<PathBuf> {
    if !config.build.tags.enable {
        return HashSet::new();
    }
    posts
        .iter()
        .flat_map(|post| post.tags.iter().flatten())
        .filter(|tag| is_safe_tag_name(tag))
        .map(|tag| tag_output_path(config, tag))
        .collect()
}

/// 静的ファイルでは公開用の .well-known 以外の隠しパスを除外する。
fn is_public_static_path(relative: &Path) -> bool {
    relative.iter().enumerate().all(|(index, part)| {
        let name = part.to_string_lossy();
        !name.starts_with('.') || (index == 0 && name == ".well-known")
    })
}

fn static_source_files(directory: &Path, config: &Config) -> Result<Vec<PathBuf>> {
    let excluded = match &config.r#static {
        StaticSource::Directory(_) => Vec::new(),
        StaticSource::Filtered { exclude, .. } => {
            exclude.iter().map(|path| directory.join(path)).collect()
        }
    };
    Ok(source_files(directory, None, &excluded, false)?
        .into_iter()
        .filter(|path| {
            path.strip_prefix(directory)
                .is_ok_and(|rel| is_public_static_path(rel) && !config.r#static.excluded(rel))
        })
        .collect())
}

fn input_paths(
    config: &Config,
    partials: &[PathBuf],
    pages: &[PathBuf],
) -> Result<HashSet<PathBuf>> {
    let root = std::env::current_dir().context("Failed to get current directory")?;
    let mut paths: HashSet<_> = partials
        .iter()
        .chain(pages)
        .map(|path| absolute_path(&root, path))
        .collect();
    if let Some(shell) = &config.build.shell {
        paths.insert(root.join(shell));
    }
    for (directory, extension) in [(config.static_dir(), None), (&config.layouts, Some("html"))] {
        let directory = absolute_path(&root, Path::new(directory));
        paths.extend(if extension.is_none() {
            static_source_files(&directory, config)?
        } else {
            source_files(&directory, extension, &[], false)?
        });
    }
    Ok(paths)
}

/// 削除済みのタグ出力を把握し、必要なときだけ全体を再生成する。
pub(crate) struct IncrementalBuilder {
    config_path: PathBuf,
    pub(crate) config: Config,
    tag_outputs: HashSet<PathBuf>,
    posts: Vec<PostMetadata>,
    needs_full_build: bool,
    inputs: HashSet<PathBuf>,
    previews: images::PreviewCache,
}

impl IncrementalBuilder {
    pub(crate) fn start(config_path: &Path) -> Result<Self> {
        Self::initialize(config_path, true)
    }

    fn initialize(config_path: &Path, initial_build: bool) -> Result<Self> {
        let mut config = load_config(config_path)?;
        let (partials, pages) = find_markdown_sources(&config)?;
        let inputs = input_paths(&config, &partials, &pages)?;
        let publication = Publication::read(&pages, &config)?;
        let mut previews = images::PreviewCache::default();
        if initial_build {
            output::build(&mut config, &mut previews, &partials, &publication)?;
        }
        let posts = publication.posts;
        let tag_outputs = tag_output_paths(&config, &posts);
        Ok(Self {
            config_path: config_path.to_path_buf(),
            config,
            tag_outputs,
            posts,
            needs_full_build: false,
            inputs,
            previews,
        })
    }

    pub(crate) fn config_path(&self) -> &Path {
        &self.config_path
    }

    pub(crate) fn has_missing_inputs(&self) -> bool {
        self.inputs
            .iter()
            .any(|path| !path.is_file() || has_symlink_component(path).unwrap_or(true))
    }

    pub(crate) fn rebuild(&mut self, changed_files: &[ChangedFile]) -> Result<()> {
        if changed_files.is_empty() {
            return Ok(());
        }
        let result = self.rebuild_changed(changed_files);
        // 失敗前に書き込まれた出力や失われた出力も、次回まとめて復旧する。
        self.needs_full_build = result.is_err();
        result
    }

    fn rebuild_changed(&mut self, changed_files: &[ChangedFile]) -> Result<()> {
        let root = std::env::current_dir().context("Failed to get current directory")?;
        let mut config = load_config(&self.config_path)?;
        let static_dir = absolute_path(&root, Path::new(config.static_dir()));
        let layouts_dir = absolute_path(&root, Path::new(&config.layouts));
        let dist_dir = absolute_path(&root, Path::new(&config.dist));
        // 通知のプレフィックス・祖先の別名を検証してから、共通の相対形式に揃える。
        let mut public_changes = changed_files.to_vec();
        for changed in &mut public_changes {
            match changed {
                ChangedFile::Markdown(path)
                | ChangedFile::Static(path)
                | ChangedFile::Template(path)
                | ChangedFile::Deleted(path) => *path = site_relative_path(&root, path)?,
                ChangedFile::Config => {}
            }
        }
        // 全体コピーと増分コピーで同じ公開範囲を使う。削除通知も同様に扱う。
        public_changes.retain(|changed| match changed {
            ChangedFile::Static(path) | ChangedFile::Deleted(path) => absolute_path(&root, path)
                .strip_prefix(&static_dir)
                .map(|part| is_public_static_path(part) && !config.r#static.excluded(part))
                .unwrap_or(true),
            ChangedFile::Markdown(path) => {
                path.starts_with(PARTIALS_DIR) || config.content_path(path).is_some()
            }
            _ => true,
        });
        let changed_files = public_changes.as_slice();
        let force_full_build = self.needs_full_build
            || self.has_missing_inputs()
            || changed_files.contains(&ChangedFile::Config);
        if changed_files.is_empty() && !force_full_build {
            return Ok(());
        }
        let mut full_build = force_full_build || config.staged();
        let (partial_files, pages) = find_markdown_sources(&config)?;
        let inputs = input_paths(&config, &partial_files, &pages)?;

        // 書き込みを始める前に、通知に含まれる全パスを検証する。
        for changed in changed_files {
            let path = match changed {
                ChangedFile::Config => {
                    full_build = true;
                    continue;
                }
                ChangedFile::Markdown(path)
                | ChangedFile::Static(path)
                | ChangedFile::Template(path)
                | ChangedFile::Deleted(path) => path,
            };
            let relative = site_relative_path(&root, path)?;
            let absolute = absolute_path(&root, path);
            // 同じ通知バッチには、変更前の設定で分類されたパスも含まれる。
            if force_full_build {
                continue;
            }
            anyhow::ensure!(
                !absolute.starts_with(&dist_dir),
                "Changed path is inside the output directory"
            );
            if !matches!(changed, ChangedFile::Deleted(_)) && has_symlink_component(&absolute)? {
                full_build = true;
                continue;
            }
            if config.is_shell(&relative) {
                full_build = true;
                continue;
            }
            if absolute.is_dir() || relative.starts_with(PARTIALS_DIR) {
                full_build = true;
            }
            if matches!(changed, ChangedFile::Static(_) | ChangedFile::Template(_))
                && pages.contains(&relative)
            {
                full_build = true;
            }
            if matches!(changed, ChangedFile::Static(_) | ChangedFile::Deleted(_))
                && let Ok(relative_static) = absolute.strip_prefix(&static_dir)
            {
                let output = dist_dir.join(relative_static);
                // 全体ビルドと同様に、静的コピーより生成ページを優先する。
                if pages
                    .iter()
                    .any(|page| dist_dir.join(page.with_extension("html")) == output)
                    || self
                        .tag_outputs
                        .iter()
                        .any(|tag| absolute_path(&root, tag) == output)
                {
                    full_build = true;
                }
            }
            match changed {
                ChangedFile::Deleted(_) if path.extension().is_some_and(|ext| ext == "md") => {
                    full_build = true;
                }
                ChangedFile::Static(_) => {
                    anyhow::ensure!(
                        absolute.starts_with(&static_dir),
                        "Static path is outside the static directory"
                    );
                }
                ChangedFile::Template(_) => {
                    anyhow::ensure!(
                        absolute.starts_with(&layouts_dir),
                        "Template path is outside the layouts directory"
                    );
                }
                ChangedFile::Deleted(_) if !absolute.starts_with(&static_dir) => full_build = true,
                ChangedFile::Deleted(_)
                    if !Path::new(&config.dist)
                        .join(absolute.strip_prefix(&static_dir)?)
                        .is_file() =>
                {
                    full_build = true
                }
                _ => {}
            }
        }

        let needs_pages = full_build
            || changed_files
                .iter()
                .any(|file| matches!(file, ChangedFile::Markdown(_) | ChangedFile::Template(_)));
        if !needs_pages {
            for changed in changed_files {
                let (path, deleted) = match changed {
                    ChangedFile::Static(path) => (path, false),
                    ChangedFile::Deleted(path) => (path, true),
                    _ => continue,
                };
                let source = absolute_path(&root, path);
                let output = Path::new(&config.dist).join(source.strip_prefix(&static_dir)?);
                if deleted {
                    if output.is_file() {
                        fs::remove_file(&output)?;
                    }
                } else {
                    copy_static_file(&source, &output)?;
                }
            }
            self.config = config;
            self.inputs = inputs;
            return Ok(());
        }

        let publication = Publication::read(&pages, &config)?;
        let posts = &publication.posts;
        let tag_outputs = tag_output_paths(&config, posts);
        // 公開から下書きへ変わったページも、静的ファイルとの重複を含め全体を再生成する。
        let published_urls: HashSet<_> = posts.iter().map(|post| &post.url).collect();
        full_build |= self
            .posts
            .iter()
            .any(|post| !published_urls.contains(&post.url));
        // 最後の投稿が消えたタグは、任意の URL パターンでも残さない。
        full_build |= !self.tag_outputs.is_subset(&tag_outputs);
        let listing_changed = self
            .posts
            .iter()
            .filter(|post| post.is_post)
            .ne(posts.iter().filter(|post| post.is_post));
        if full_build {
            println!("[INFO] Running full rebuild...");
            output::build(
                &mut config,
                &mut self.previews,
                &partial_files,
                &publication,
            )?;
        } else {
            let templates = load_templates(&config.layouts, config.build.shell.as_deref())?;
            let partials = load_markdown_partials(&partial_files, &config)?;
            let index = PostIndex::new(posts, &config);
            // 全ページが一覧を参照できるため、一覧メタデータ変更時は全ページを更新する。
            let mut affected_pages: HashSet<_> = if listing_changed {
                pages.iter().cloned().collect()
            } else {
                HashSet::new()
            };
            for changed in changed_files {
                match changed {
                    ChangedFile::Markdown(path) => {
                        let relative = site_relative_path(&root, path)?;
                        if pages.contains(&relative) {
                            affected_pages.insert(relative);
                        }
                    }
                    ChangedFile::Template(path) => {
                        let absolute = absolute_path(&root, path);
                        let key = template_path_key(absolute.strip_prefix(&layouts_dir)?);
                        for page in &pages {
                            let html = page.with_extension("html");
                            if determine_template_key(&templates, &html.to_string_lossy())
                                == Some(key.as_ref())
                            {
                                affected_pages.insert(page.clone());
                            }
                        }
                    }
                    ChangedFile::Static(path) => {
                        let source = absolute_path(&root, path);
                        let output =
                            Path::new(&config.dist).join(source.strip_prefix(&static_dir)?);
                        copy_static_file(&source, &output)?;
                    }
                    ChangedFile::Deleted(path) => {
                        let source = absolute_path(&root, path);
                        let output =
                            Path::new(&config.dist).join(source.strip_prefix(&static_dir)?);
                        if output.is_file() {
                            fs::remove_file(output)?;
                        }
                    }
                    ChangedFile::Config => unreachable!(),
                }
            }
            for page in publication
                .pages
                .iter()
                .filter(|page| affected_pages.contains(&page.source))
            {
                render_page(
                    page,
                    &config,
                    &templates,
                    &partials,
                    &index,
                    &mut self.previews,
                )?;
            }
            generate_tag_pages(posts, &config, &templates, &partials, &mut self.previews)?;
        }
        self.config = config;
        self.tag_outputs = tag_outputs;
        self.posts = publication.posts;
        self.inputs = inputs;
        Ok(())
    }
}

fn copy_static_file(source: &Path, output: &Path) -> Result<()> {
    ensure_source_path(source)?;
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, output)
        .with_context(|| format!("Failed to copy static file: {}", source.display()))?;
    println!("Copied: {}", output.display());
    Ok(())
}
