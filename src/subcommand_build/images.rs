use super::*;
use dom_query::NodeRef;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use percent_encoding::percent_decode_str;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct ImageConfig {
    pub enable: bool,
    preview_width: u32,
    display_width: u32,
    list_width: u32,
    media: String,
}

impl Default for ImageConfig {
    fn default() -> Self {
        Self {
            enable: false,
            preview_width: 640,
            display_width: 320,
            list_width: 320,
            media: "(min-width: 768px)".into(),
        }
    }
}

impl ImageConfig {
    pub(super) fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            self.preview_width > 0 && self.display_width > 0 && self.list_width > 0,
            "Image widths must be positive"
        );
        Ok(())
    }
}

struct Preview {
    fingerprint: u64,
    width: u32,
    height: u32,
    bytes: Vec<u8>,
}

fn scaled_height(width: u32, height: u32, target: u32) -> u32 {
    ((f64::from(height) * f64::from(target) / f64::from(width)).round() as u32).max(1)
}

fn resize(bytes: &[u8], format: ImageFormat, max_width: u32, fingerprint: u64) -> Result<Preview> {
    let mut reader = ImageReader::with_format(std::io::Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(32768);
    limits.max_image_height = Some(32768);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let width = image.width().min(max_width);
    let height = scaled_height(image.width(), image.height(), width);
    let mut output = Vec::new();
    if image.width() > width {
        image = image.resize_exact(width, height, image::imageops::FilterType::Lanczos3);
    }
    if format == ImageFormat::Jpeg {
        image.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(
            &mut output,
            74,
        ))?;
    } else {
        use image::codecs::png::{CompressionType, FilterType, PngEncoder};
        image.write_with_encoder(PngEncoder::new_with_quality(
            &mut output,
            CompressionType::Best,
            FilterType::Adaptive,
        ))?;
    }
    Ok(Preview {
        fingerprint,
        width,
        height,
        bytes: output,
    })
}

// 1 回の生成では同じ画像を 1 回だけ書く。serve では入力が同一なら再エンコードしない。
#[derive(Default)]
pub(super) struct PreviewCache {
    entries: HashMap<PathBuf, Preview>,
    written: HashSet<PathBuf>,
}

impl PreviewCache {
    pub(super) fn start_build(&mut self) {
        self.written.clear();
    }

    pub(super) fn finish_build(&mut self) {
        self.entries.retain(|path, _| self.written.contains(path));
    }

    fn preview(&mut self, config: &Config, relative: &Path) -> Result<&Preview> {
        if self.written.insert(relative.to_path_buf()) {
            let format = ImageFormat::from_path(relative)?;
            anyhow::ensure!(
                matches!(format, ImageFormat::Jpeg | ImageFormat::Png),
                "Only JPEG and PNG previews are supported: {}",
                relative.display()
            );
            // 静的ファイルとしてコピーしたものだけを読み、入力側のリンクや非公開ファイルを辿らない。
            let dist = Path::new(&config.dist);
            let source = dist.join(relative);
            ensure_source_path(&Path::new(config.static_dir()).join(relative))?;
            let metadata = fs::metadata(&source)?;
            anyhow::ensure!(
                metadata.is_file() && metadata.len() <= 64 * 1024 * 1024,
                "Invalid preview input: {}",
                relative.display()
            );
            let bytes = fs::read(&source)?;
            let width = config.build.images.preview_width;
            let mut hash = DefaultHasher::new();
            width.hash(&mut hash);
            bytes.hash(&mut hash);
            let fingerprint = hash.finish();
            if self
                .entries
                .get(relative)
                .is_none_or(|entry| entry.fingerprint != fingerprint)
            {
                self.entries.insert(
                    relative.to_path_buf(),
                    resize(&bytes, format, width, fingerprint)?,
                );
            }
            let path = dist.join("previews").join(relative);
            output::write(config, &path, &self.entries[relative].bytes)?;
        }
        Ok(&self.entries[relative])
    }

    pub(super) fn add_picture(&mut self, config: &Config, image: &NodeRef<'_>) -> Result<()> {
        let src = image.attr("src").context("Image is missing src")?;
        let raw = src
            .strip_prefix('/')
            .context("Image previews require a root-relative URL")?;
        let name = percent_decode_str(raw).decode_utf8()?;
        anyhow::ensure!(
            name.split('/').all(is_safe_tag_name) && !raw.contains(['?', '#']),
            "Invalid image path: {src}"
        );
        let path = Path::new(name.as_ref());
        anyhow::ensure!(
            is_public_static_path(path) && !config.r#static.excluded(path),
            "Non-public image path: {src}"
        );
        if image.attr("width").is_some() && image.attr("height").is_some() {
            return Ok(());
        }
        let options = &config.build.images;
        let preview = self
            .preview(config, path)
            .with_context(|| format!("Cannot preview {src}"))?;
        let url = format!("/previews{}", encoded_site_path(&name));
        let parent = image.parent().and_then(|node| node.node_name());
        let small = preview.width.min(if parent.as_deref() == Some("li") {
            options.list_width
        } else {
            options.display_width
        });
        let height = scaled_height(preview.width, preview.height, small);
        image.set_attr("src", &url);
        image.set_attr("width", &small.to_string());
        image.set_attr("height", &height.to_string());

        let picture = image.tree.new_element("picture");
        let source = image.tree.new_element("source");
        source.set_attr("media", &options.media);
        source.set_attr("srcset", &url);
        source.set_attr("width", &preview.width.to_string());
        source.set_attr("height", &preview.height.to_string());
        image.wrap_node(&picture);
        picture.prepend_child(&source);
        if parent.as_deref() != Some("a") {
            let link = image.tree.new_element("a");
            link.set_attr("href", &src);
            picture.wrap_node(&link);
        }
        Ok(())
    }
}
