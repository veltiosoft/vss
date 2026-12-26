use super::*;
use std::io::Write;

/// レンダリングに失敗しても直前の公開ツリーを残す。退避と置換は同じボリュームで行う。
pub(super) fn build(
    config: &mut Config,
    previews: &mut images::PreviewCache,
    partials: &[PathBuf],
    publication: &Publication,
) -> Result<()> {
    if !config.staged() {
        return render_site(config, previews, partials, publication);
    }

    let dist = PathBuf::from(&config.dist);
    let parent = dist
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let exists = dist.try_exists()?;
    if exists {
        anyhow::ensure!(dist.is_dir(), "dist is not a directory: {}", dist.display());
        if config.build.protect_dist && fs::read_dir(&dist)?.next().is_some() {
            let marker = dist.join(".gitignore");
            anyhow::ensure!(
                read_source_file(&marker).is_ok_and(|s| s == "*\n"),
                "Refusing to replace unrecognized dist: {}",
                dist.display()
            );
        }
    }
    let staging = tempfile::Builder::new()
        .prefix(".vss-build-")
        .tempdir_in(parent)?;
    let next = staging.path().join("next");
    let old = staging.path().join("previous");
    let staging_dir = next
        .to_str()
        .context("Invalid temporary output directory")?
        .into();
    let original = std::mem::replace(&mut config.dist, staging_dir);
    let result = render_site(config, previews, partials, publication);
    config.dist = original;
    result?;
    if exists {
        fs::rename(&dist, &old).context("Failed to back up previous dist")?;
    }
    if let Err(error) = fs::rename(&next, &dist) {
        if exists && let Err(restore) = fs::rename(&old, &dist) {
            let retained = staging.keep();
            anyhow::bail!(
                "Failed to publish ({error}) or restore ({restore}). Previous dist retained in {}",
                retained.display()
            );
        }
        return Err(error).context("Failed to publish dist");
    }
    Ok(())
}

pub(super) fn write(config: &Config, path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create output directory: {}", parent.display()))?;
    }
    if config.staged() {
        // 静的ファイルや既に生成されたページを上書きしない。大小文字の扱いは FS に従う。
        let mut file = fs::File::create_new(path).with_context(|| {
            format!(
                "Cannot create output (possible collision): {}",
                path.display()
            )
        })?;
        file.write_all(bytes)?;
    } else {
        fs::write(path, bytes)
            .with_context(|| format!("Failed to write output file: {}", path.display()))?;
    }
    Ok(())
}
