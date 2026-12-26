# vss

Veltiosoft Static Site Generator.

## Documentation

- [Getting started](https://veltiosoft.github.io/vss/)
- [Cookbook](https://veltiosoft.github.io/vss/cookbook.html)

To add a recipe, create `site/cookbook-<topic>.md`, set `title` and `description`
in its front matter, and link to the generated `.html` page from the relevant
category in `site/cookbook.md`. Use one task per page, show what to change in each
file, and include a way to verify the result.

## Versioning

vss uses [Calendar Versioning](https://calver.org/). Versions follow **`YYYY.M.MICRO`**;
for example, `2026.10.0` is the first release of October 2026, and the final number
counts releases within that month. Segments are unpadded, so every version is also
a valid SemVer string.

## License

vss is licensed under the [Apache License, Version 2.0](LICENSE).
See [third-party notices](THIRD_PARTY_NOTICES.md) for the license and source
code of the MPL-2.0 dependencies included in vss releases.

## Create a site

```sh
vss new my-site
cd my-site
vss build
vss serve
```

You can also run `vss new .` in an existing directory, including a Git
repository. Unrelated files (including hidden files and `.git/`) are preserved,
and existing directories are reused. Conflicts with skeleton paths are checked
before any skeleton files or directories are created. Existing files are never
overwritten; there is no `--force` option. Symbolic links in the destination path
or skeleton paths are rejected; unrelated links are left untouched.
Generated text files use UTF-8 and LF line endings on every OS.

Set `base_url` in `vss.toml` to your public URL, then publish the contents of
`dist/`. The development server reloads pages open in the browser after each
successful rebuild. The live-reload script is served only by `vss serve`; it is
not written to `dist/`. If your Content Security Policy restricts scripts or
connections, it must allow both from the preview page's own origin for live
reload to work. When you stop `vss serve` with `Ctrl+C`, connected pages stop
retrying. After restarting the server, reload the preview page to reconnect.

`vss new` does not create or modify a site-root `.gitignore`. Instead, both
`vss build` and `vss serve` generate a `.gitignore` containing `*` and a final
newline inside the configured output directory (`dist` in `vss.toml`). It ignores
all contents, including itself, and is recreated with the output directory on
each full build. Already tracked files remain tracked; use `git rm --cached`
if you need to remove them from Git's index.

## Install an AI Agent skill

```sh
vss skill install --dir ./path/to/skills
```

`--dir` is required and names the **parent directory**: the bundled skill is
installed at `./path/to/skills/vss/SKILL.md`. Missing parent directories are
created. Relative paths are resolved from the current working directory;
absolute paths and quoted paths containing spaces are also supported.

By default, an existing `vss` entry (even an empty directory) causes an error.
To reinstall the bundled skill, explicitly allow replacement:

```sh
vss skill install --dir ./path/to/skills --force
```

`--force` replaces only `vss/SKILL.md` and leaves other files unchanged.
Back up any customizations to `SKILL.md` before replacing it.
The command rejects symbolic links at `vss` or `vss/SKILL.md`, even with `--force`.

Success prints the absolute path of the installed file. Failures report the
cause and return a nonzero exit status.

This command works outside a site without `vss.toml`. It does not select an
Agent-specific destination, edit Agent configuration, or download external
skills. See `vss skill install --help` for command-line usage.

## Input files

By default, Markdown discovery skips directories whose names start with `.`, at any depth
below the site root. This applies to pages and Markdown partials, so files inside
`.claude/`, `.github/`, or `posts/.drafts/` are not rendered or included in tag
pages. The site root itself and dot-prefixed Markdown filenames are still allowed.
Static copying excludes dotfiles and dot-directories, except for `.well-known/`
at the static root. Hidden paths inside `.well-known/` are still excluded.
Templates can use internal dot-directories and explicitly configured dot-prefixed
source roots.

`dist`, `static`, and `layouts` must be relative directories inside the site.
The site root, parent traversal, absolute paths, and overlapping input/output
paths are rejected before old outputs are removed. Output paths cannot traverse
symbolic links or overlap `partials/`, `.git/`, or the configuration file.

Symbolic links are excluded from builds, including links to Markdown, partials,
templates, static files, and directories containing them. Use regular files and
directories for content you want to publish. In `vss serve`, replacing an input
with a symbolic link triggers a full rebuild that removes its previous output.

YAML front matter is limited to 64 KiB per file. Each file can have at most
128 tags, with at most 256 UTF-8 bytes per tag. These limits also apply to
Markdown partials. Invalid front matter or exceeded limits cause a build error;
the Markdown body is not subject to the front matter size limit.

## Drafts and article indexes

Set `draft: true` in Markdown front matter to exclude a page from HTML generation,
tag pages, and indexes. It also hides Markdown partials. `vss serve` removes stale
generated outputs when a published page becomes a draft. No draft-preview option
is provided. Static files are copied independently; do not put private content in
`static/`.

Set `is_post: true` to include a published page in the `posts` list available to
ordinary page templates. Without a posts directory both flags default to `false`. They require YAML booleans.
Quoted strings, numbers, and `null` are errors. Tagless articles are included. Each `posts` entry provides `title`,
`description`, `author`, `pub_datetime`, `url`, and `tags`.
`all_tags` provides the selected articles' tag names, URLs, and article counts.

```html
<ul>{{#posts}}<li><a href="{{url}}">{{title}}</a> {{pub_datetime}}</li>{{/posts}}</ul>
<ul>{{#all_tags}}<li><a href="{{url}}">{{name}}</a> ({{count}})</li>{{/all_tags}}</ul>
```

Create ordinary Markdown pages and matching templates for these indexes, for
example `posts/index.md` and `layouts/posts/index.html`. No additional output
paths are generated automatically. Articles are sorted by `pub_datetime`
(RFC 3339 or `YYYY-MM-DD`) descending, then URL ascending; missing or invalid
dates sort last. Date-only values use UTC midnight. The optional posts directory setting below
enables a fallback from `pub_datetime` to `date`.

Existing tag pages retain tagged ordinary pages regardless of `is_post`, and use
the same date ordering. Changes to article metadata update the rendered indexes
when `vss serve` rebuilds the site.

## Page URLs in templates

Regular page and tag-page templates receive two top-level values:

- `page_url` is the current page's path from the site root, without the path
  prefix from `base_url`. Path segments are percent-encoded. By default, regular pages keep
  their generated filenames: `index.md` uses `/index.html` and
  `posts/hello/index.md` uses `/posts/hello/index.html`. Tag pages follow
  `build.tags.url_pattern`, so a default tag URL is `/tags/news/`.
- `canonical_url` is the absolute HTTP(S) URL for that page. For example,
  both `base_url = "https://example.com/blog"` and
  `base_url = "https://example.com/blog/"` give the homepage
  `https://example.com/blog/index.html`. To generate this value, use an absolute
  HTTP(S) `base_url` with no credentials, query, or fragment. If `base_url` is
  missing or does not meet these requirements, `canonical_url` is empty and
  `page_url` is still available.

With `build.pretty_urls = true`, `page_url` and `canonical_url` use the directory URL for each `index.html`. The root `404.html` keeps its filename.
The `url` inside `{{#posts}}` still points to the listed article.

To emit a canonical link, add the same snippet inside `<head>` in
`layouts/default.html` and `layouts/tags/default.html` (or your configured tag
layout):

```html
{{#canonical_url}}
<link rel="canonical" href="{{canonical_url}}">
{{/canonical_url}}
```

Run `vss build` and check the generated `<head>` in both page types. vss does not
insert this element automatically. For pages that should not emit it, such as
a custom 404 page, leave the snippet out of their layout.

## Heading anchors and table of contents

To make Markdown headings linkable, add the following to `vss.toml` (or add
the key to your existing `[build.markdown]` table):

```toml
[build.markdown]
heading_anchors = true
```

The default is `false`, which leaves the generated HTML unchanged. When
enabled, regular pages get IDs on their Markdown headings even if the layout
does not display a table of contents. Raw HTML, code blocks, and Markdown
partials do not contribute entries. The setting does not enable raw HTML.

Regular page templates receive `headings` in rendered order. Each entry
contains `level` (1–6), `text` (plain text with inline Markdown formatting
removed), and `id` (the exact value written to the heading). Use
`has_headings` to omit the navigation when the list is empty:

```html
{{#has_headings}}
<nav aria-label="Table of contents">
  <ol>
    {{#headings}}
    <li data-level="{{level}}"><a href="#{{id}}">{{text}}</a></li>
    {{/headings}}
  </ol>
</nav>
{{/has_headings}}
<main>{{{contents}}}</main>
```

IDs follow GitHub-style slug rules: uppercase letters are lowercased, spaces
become hyphens, and most punctuation is dropped. Japanese text is kept.
If a heading ID would collide with another heading, a footnote, or a footnote
reference, it gains `-1`, `-2`, and so on until the ID is free. If the slug is
empty, the base ID is `section`; if the plain-text label is empty, the ID is
used as the label. Avoid using the same IDs in hand-written HTML and layouts.
If you are migrating a site, verify the published fragments before replacing
the old pages.

For example, two `## 生活` headings produce `id="生活"` and `id="生活-1"`.
Run `vss build` or `vss serve` and open the page with `#生活-1` appended to its
URL, or follow the second entry in the table of contents. Both links target the
same heading. The opt-in renderer also supports GFM, but whitespace and
footnote markup may differ from the default renderer. For example, a footnote
previously linked as `#user-content-fn-note` becomes `#fn-note`. References and
return links within the page use the new IDs; external links to the old IDs
must be updated if you enable the setting.

## Building an existing blog

All the settings below are optional. The sample assumes that both content
directories already exist. It uses one shared shell and keeps directory URLs.

```toml
site_title = "Field notes"
base_url = "https://example.org"
static = { directory = "public", exclude = ["models", "studies"] }

[build]
content_roots = ["src/content", "pages"]
pretty_urls = true
shell = "shell.html"
protect_dist = true
sitemap = true

[build.posts]
directory = "posts"
author = "Editor"
recent = 5

[build.markdown]
heading_ids = true
reserved_ids = ["main", "toc"]
toc_min_headings = 3

[build.feed]
enable = true
title = "Field notes"
by_tag = true

[build.images]
enable = true
preview_width = 640
display_width = 320
list_width = 240
media = "(min-width: 768px)"

[build.html]
mark_current = true
table_scopes = true
wrap_long_lines = true
```

### Inputs and public URLs

Without `content_roots`, vss searches the site root. To isolate a site you can
keep it in its own directory, put drafts in dot-directories, or exclude paths
with `build.ignore_files` (substring matches on site-relative paths).
Use a nonempty `content_roots` list to publish only the Markdown below those
directories. They must exist and be disjoint from each other, `static`,
`layouts`, `partials` and `dist`. Explicit roots skip dot-prefixed files and
directories. Root-level Markdown partials remain available separately.

The string setting `static = "public"` still works. The table form also accepts
a list of paths relative to the static directory. Excluding `models` skips that
subtree and keeps `models-new` and `sub/models`. The table form excludes the
static tree from page discovery. Use normal relative paths with `/` separators.

Each content root maps to the site root. With the example above, vss produces
the following files and URLs.

| Source | Output under dist | URL |
| --- | --- | --- |
| `pages/index.md` | `index.html` | `/` |
| `pages/posts/index.md` | `posts/index.html` | `/posts/` |
| `src/content/posts/one.md` | `posts/one/index.html` | `/posts/one/` |
| `pages/404.md` | `404.html` | `/404.html` |

By default, `posts/one.md` produces `posts/one.html`. With `pretty_urls`, vss
also shortens root-relative links ending in `/index.html` and keeps query
strings and fragments. Layout lookup uses the output path. `post_slug` does
not change the output path. Configure your host to serve directory indexes
and check how it handles trailing slashes and missing pages.

Content roots, pretty URLs, feeds, sitemaps, image previews or `protect_dist`
enable staged builds. vss renders a fresh tree next to `dist`, rejects output
collisions and replaces the old tree only after rendering succeeds.
`protect_dist` refuses to replace a nonempty directory without the vss
`.gitignore` marker. The development server regenerates this tree on input
changes and reuses unchanged image previews in memory.

### Shell and page data

With `build.shell`, put exactly one `{{{body}}}` in the shared HTML file.
vss inserts each layout there before compiling the template, including the
tag layout. In `shell.html` you can use the following markup.

```html
<!doctype html>
<html><head>
<title>{{title}} | {{site_title}}</title>
{{^is_404}}{{#canonical_url}}<link rel="canonical" href="{{canonical_url}}">{{/canonical_url}}{{/is_404}}
<link rel="alternate" type="application/atom+xml" href="/feed.xml">
</head><body><main>{{{body}}}</main></body></html>
```

Both page types expose `page_url` and `canonical_url` as described above.
`canonical_url` is also available on the root 404 page. The example uses
`is_404` to omit the canonical link there. Tag titles are prefixed with `#`.
Ordinary pages also expose `subtitle` and
`is_post`. A page in the configured posts directory defaults to an article,
except for its own `index.md`. An explicit Boolean `is_post` takes precedence.
Use `{{#recent_posts}}…{{/recent_posts}}` on ordinary pages to list the first
`recent` posts (zero by default).

To add a table of contents to `layouts/default.html`, use the following fragment.

```html
<article>
  <h1 id="main">{{title}}</h1>
  {{#is_post}}{{#has_toc}}
    <ol id="toc">{{#toc}}<li><a href="#{{id}}">{{text}}</a></li>{{/toc}}</ol>
  {{/has_toc}}{{/is_post}}
  {{{contents}}}
</article>
```

To keep the default Markdown renderer, `heading_ids` adds IDs to the rendered
`h2` through `h6` elements, preserving existing IDs. For the full Markdown
heading list, use `heading_anchors` as described above. It takes precedence
when both options are enabled. Both modes respect IDs listed in `reserved_ids`.

A positive `toc_min_headings` enables heading IDs and makes `toc` available
when the number of level 2 headings reaches that threshold. Each `toc` entry
uses the ID and text from the corresponding heading. The default of zero
disables `toc`. The threshold never filters the full `headings` list.

The `build.html` options mark matching navigation links with `aria-current`,
supply missing table header scopes, and allow line breaks in long code,
link and heading text. These options are off by default.

### Atom, sitemap and images

Feeds and sitemaps require an absolute HTTP(S) `base_url` without credentials,
a query or a fragment. Their URLs retain its path prefix. The sitemap contains
all published Markdown pages and generated tag pages except `/404.html`.
Atom also requires `build.posts.author` as the feed author and fallback article
author. An explicit article author takes precedence. The feed at `/feed.xml`
lists published articles. With tag pages enabled, `by_tag` also generates
`/feeds/tags/<tag>.xml` for each tag in `all_tags`.

When a posts directory is configured, a missing `pub_datetime` on an article
falls back to `date`. Use RFC 3339, `YYYY-MM-DD` or a local `YYYY-MM-DD HH:mm`
in `date`. Only the calendar day of a local time is published at midnight UTC.
The time breaks ties in the Atom feed. A missing or invalid article date
fails feed generation. An empty feed uses the Unix epoch.

Image previews require local root-relative URLs. vss keeps original files,
applies EXIF orientation and writes JPEG or PNG previews under `previews/`
without upscaling. It preserves existing links and wraps unlinked images
in links to their originals. The fallback image uses `display_width`, or
`list_width` directly inside a list item. The `media` query selects the wider
source. Set both dimensions on a template image to skip resizing it.
The decoder limits input size to 64 MiB, each dimension to 32,768 pixels
and its allocation budget to 256 MiB.

## Portable tag names

Tags with filenames that are unsafe on Windows are excluded from rendered tag
links and tag-page generation on every OS; they do not fail the build. No filename
substitution is performed, so sanitization cannot introduce name collisions.
Excluded names contain `?`, `*`, `<`, `>`, `|`, or `"`, end with a dot or space, or
use a reserved device name such as `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, or
`LPT1`–`LPT9` (case-insensitive, including extensions). `CONIN$`, `CONOUT$`, and
the Windows-reserved superscript-digit variants are also excluded. Existing
restrictions on traversal, path separators, colons, and control characters remain.

Safe tags keep their existing URL encoding and output paths: `C++` uses
`/tags/C%2B%2B/` and `dist/tags/C++/index.html`; `a b` uses `/tags/a%20b/` and
`dist/tags/a b/index.html`. Japanese tag names are unchanged.

## Development server

The development server accepts only `localhost` and `127.0.0.1` Host headers
(with an optional port). It does not serve hidden paths, except public files
under the root `.well-known/` directory. It serves a generated `404.html` with
HTTP status 404 for missing pages. With pretty URLs it redirects directory
requests to their trailing-slash URL.

## Markdown partials

Place reusable Markdown in a `partials/` directory at the site root (the working
directory where you run `vss build` or `vss serve`). These files are converted to
HTML at build time and are available in page and tag-page templates. They do not
produce standalone pages or contribute posts to tag pages.

For example, put an announcement in `partials/news.md`:

```markdown
**News:** Our opening hours have changed.
```

Then include it in `layouts/default.html`:

```html
{{#partials.news}}
<aside class="news">
  <h2>News</h2>
  {{{partials.news}}}
</aside>
{{/partials.news}}
```

Use triple braces to insert the rendered HTML. Double braces (`{{partials.news}}`)
escape it. The section is omitted when the file is absent or its rendered HTML is
empty, including blank files and files containing only YAML front matter.
Use `{{^partials.news}}No news{{/partials.news}}` for an empty-state message.

- Names are relative to `partials/`, without the `.md` extension. A nested file
  such as `partials/footer/contact.md` is referenced as `{{{partials.footer/contact}}}`.
- YAML front matter is removed before Markdown conversion; its metadata is not
  exposed as page metadata.
- `build.ignore_files` and `build.markdown.allow_dangerous_html` apply to these
  files just as they do to ordinary pages.
- `vss serve` rebuilds pages when partials are added, changed, or removed.
- `partials/` is reserved at the site root. Move Markdown intended to be published
  as standalone pages to another directory. A nested directory such as
  `posts/partials/` still contains ordinary pages.

This feature provides rendered Markdown values. HTML template includes using
ramhorns' `{{>file}}` syntax are not supported.

