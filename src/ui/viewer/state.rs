use crate::app::jobs::spawn_blocking_or_inline;
use crate::config::localization::t;
use crate::fs::text::{self, DETECT_SAMPLE_BYTES, EncodingPolicy, IndexJob, TextDocument};
use crate::fs::vfs::Vfs;
use crate::syntax::{SyntaxCache, SyntaxLimits};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// Largest file read whole: images decoded by the viewer (the editor uses the
/// same cap). Text and hex are paged, whatever the size.
pub const VIEWER_MAX_BYTES: u64 = 64 * 1024 * 1024;
/// Bytes shown per hex row.
pub const HEX_ROW_BYTES: usize = 16;

/// Viewing mode for the internal file viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewerMode {
    Text,
    Hex,
    Image,
}

/// State for the internal F3 viewer.
#[derive(Debug, Clone)]
pub struct ViewerState {
    pub path: PathBuf,
    /// The content, paged from disk (text and hex modes).
    pub doc: TextDocument,
    /// Loaded image data if applicable.
    pub image_data: Option<std::sync::Arc<image::DynamicImage>>,
    pub is_image: bool,
    pub is_text: bool,
    pub mode: ViewerMode,
    /// Vertical scroll offset (line, hex row index, or image character row).
    pub scroll: usize,
    /// Last search query
    pub last_search: Option<String>,
    pub last_case_sensitive: bool,
    /// True while the content is still being opened in the background.
    pub loading: bool,
    /// Message for the status line (e.g. "not found"), cleared on the next search.
    pub notice: Option<String>,
    /// Syntax highlighter of text mode (`None`: plain text, off or too
    /// large). Painting fills its cache, hence the cell.
    pub syntax: RefCell<Option<SyntaxCache>>,
    /// Highlighting limits changed while loading: applied to the content
    /// once it arrives (the background job used the earlier ones).
    pub pending_syntax: Option<SyntaxLimits>,
    /// The settings `syntax` was chosen with (kept to choose again after
    /// an encoding change).
    pub syntax_limits: SyntaxLimits,
    /// Lines selected for copying (text mode).
    pub selection: Option<super::selection::LineSelection>,
    /// The cursor line of text mode: selections start from it, and a copy
    /// with nothing selected takes it.
    pub cursor: usize,
    /// The line a left-button press landed on: dragging from it selects.
    pub drag_anchor: Option<usize>,
    /// Where text mode painted its lines last frame (filled by painting).
    pub layout: RefCell<super::selection::TextLayout>,
    /// The content was read as administrator (a local file this user may
    /// not read); the status line says so.
    pub as_admin: bool,
    /// The file was refused and reading it as administrator needs the
    /// sudo password: the app asks the user (once) when it arrives.
    pub needs_admin: bool,
}

/// Reads at most the given number of bytes of a local file as
/// administrator, without asking for a password (see
/// `fs::privileges::read_file_as_admin`).
pub type AdminReader = fn(&Path, u64) -> anyhow::Result<Vec<u8>>;

pub(crate) fn is_image_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(
                ext.to_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp" | "tif" | "tiff" | "ico" | "tga"
            )
        })
        .unwrap_or(false)
}

/// Decodes the image file `path` read into `bytes` (format from the
/// extension, else sniffed from the content).
pub fn decode_image(path: &Path, bytes: Vec<u8>) -> Option<image::DynamicImage> {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes));
    let reader = match image::ImageFormat::from_path(path) {
        Ok(format) => {
            let mut reader = reader;
            reader.set_format(format);
            reader
        }
        Err(_) => reader.with_guessed_format().ok()?,
    };
    reader.decode().ok()
}

/// Builds a line index on Tokio's blocking pool (inline without a runtime).
fn spawn_index(job: IndexJob) {
    spawn_blocking_or_inline(move || job.run());
}

impl ViewerState {
    /// Opens `path` on `vfs`: detects its encoding from the first bytes and
    /// starts indexing lines in the background, so even huge local files
    /// open at once (other sources are read whole, up to
    /// [`VIEWER_MAX_BYTES`]). Skips image decoding when `allow_image` is false.
    pub fn load_with_images(
        vfs: &dyn Vfs,
        path: PathBuf,
        allow_image: bool,
        policy: EncodingPolicy,
    ) -> Self {
        Self::load_with_admin(vfs, path, allow_image, policy, None)
    }

    /// [`Self::load_with_images`]; a file the system refuses to this user
    /// is read with `admin`, when given (the first [`VIEWER_MAX_BYTES`]).
    pub fn load_with_admin(
        vfs: &dyn Vfs,
        path: PathBuf,
        allow_image: bool,
        policy: EncodingPolicy,
        admin: Option<AdminReader>,
    ) -> Self {
        let mut as_admin = false;
        let mut needs_admin = false;
        let mut notice = None;
        let opened = match (vfs.open_store(&path, VIEWER_MAX_BYTES), admin) {
            (Err(e), Some(read)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                match read(&path, VIEWER_MAX_BYTES + 1) {
                    Ok(mut bytes) => {
                        as_admin = true;
                        if bytes.len() as u64 > VIEWER_MAX_BYTES {
                            bytes.truncate(VIEWER_MAX_BYTES as usize);
                            notice = Some(t("viewer_admin_first_part").replacen(
                                "{}",
                                &bytesize::ByteSize::b(VIEWER_MAX_BYTES).to_string(),
                                1,
                            ));
                        }
                        let store: std::sync::Arc<dyn text::ByteStore> =
                            std::sync::Arc::new(text::store::MemStore::new(bytes));
                        Ok(store)
                    }
                    Err(err) if crate::fs::privileges::needs_admin_password(&err) => {
                        needs_admin = true;
                        Err(e)
                    }
                    Err(err) => Err(std::io::Error::other(format!("{err:#}"))),
                }
            }
            (opened, _) => opened,
        };
        let opened = opened.and_then(|store| {
            let sample = store.read_range(0, DETECT_SAMPLE_BYTES as u64)?;
            Ok((store, sample))
        });
        let (store, sample) = match opened {
            Ok(opened) => opened,
            Err(e) => {
                let msg = t("viewer_read_error")
                    .replacen("{}", &crate::fs::display_path(&path), 1)
                    .replacen("{}", &e.to_string(), 1);
                let mut refused = Self::from_text(path, vec![msg]);
                refused.needs_admin = needs_admin;
                return refused;
            }
        };
        let size = store.len();
        let detected = text::detect(&sample, sample.len() as u64 >= size, policy);
        let image_data = (allow_image && size <= VIEWER_MAX_BYTES && is_image_extension(&path))
            .then(|| decode_image(&path, store.read_range(0, size).ok()?))
            .flatten()
            .map(std::sync::Arc::new);
        let (doc, job) = TextDocument::new(store, detected.encoding, detected.bom_len);
        spawn_index(job);
        let is_text = !detected.binary;
        let mode = match (&image_data, is_text) {
            (Some(_), _) => ViewerMode::Image,
            (None, true) => ViewerMode::Text,
            (None, false) => ViewerMode::Hex,
        };
        Self {
            is_image: image_data.is_some(),
            image_data,
            is_text,
            mode,
            as_admin,
            notice,
            ..Self::with_doc(path, doc)
        }
    }

    /// Placeholder shown while [`Self::load_with_images`] runs in the background.
    pub fn loading(path: PathBuf) -> Self {
        let mut state = Self::from_text(path, vec![t("viewer_loading")]);
        state.loading = true;
        state
    }

    /// Text-only state (listings, messages, errors).
    pub fn from_text(path: PathBuf, lines: Vec<String>) -> Self {
        Self::with_doc(path, TextDocument::from_lines(&lines))
    }

    fn with_doc(path: PathBuf, doc: TextDocument) -> Self {
        Self {
            path,
            doc,
            image_data: None,
            is_image: false,
            is_text: true,
            mode: ViewerMode::Text,
            scroll: 0,
            last_search: None,
            last_case_sensitive: false,
            loading: false,
            notice: None,
            syntax: RefCell::new(None),
            pending_syntax: None,
            syntax_limits: SyntaxLimits::default(),
            selection: None,
            cursor: 0,
            drag_anchor: None,
            layout: RefCell::default(),
            as_admin: false,
            needs_admin: false,
        }
    }

    /// Picks the syntax highlighter for a text file (by name and first
    /// line) when `limits` allow it.
    pub fn detect_syntax(&mut self, limits: &SyntaxLimits) {
        self.syntax_limits = *limits;
        let cache = if self.is_text && !self.is_image {
            let first = self.doc.lines(0, 1).pop().unwrap_or_default();
            limits.cache_for(&self.path, &first, self.doc.len())
        } else {
            None
        };
        *self.syntax.get_mut() = cache;
    }

    /// Re-reads the content in `encoding` (chosen by the user) as text.
    pub fn set_encoding(&mut self, encoding: &'static encoding_rs::Encoding) {
        spawn_index(self.doc.set_encoding(encoding));
        self.is_text = true;
        // The first line (a shebang, a mode line) may read differently now.
        let limits = self.syntax_limits;
        self.detect_syntax(&limits);
        self.mode = ViewerMode::Text;
        self.scroll = 0;
        self.notice = None;
        self.selection = None;
        self.cursor = 0;
    }

    pub fn toggle_mode(&mut self) {
        if self.is_image && !self.is_text {
            self.mode = match self.mode {
                ViewerMode::Image => ViewerMode::Hex,
                _ => ViewerMode::Image,
            };
        } else if !self.is_image {
            self.mode = match self.mode {
                ViewerMode::Text => ViewerMode::Hex,
                _ => ViewerMode::Text,
            };
        } else {
            self.mode = match self.mode {
                ViewerMode::Text => ViewerMode::Hex,
                ViewerMode::Hex => ViewerMode::Image,
                ViewerMode::Image => ViewerMode::Text,
            };
        }
        self.scroll = 0;
        self.selection = None;
        self.cursor = 0;
    }

    /// Rows of content in the current mode (lines indexed so far in text
    /// mode, none to scroll in image mode).
    pub fn content_rows(&self) -> usize {
        match self.mode {
            ViewerMode::Text => self.doc.line_count() as usize,
            ViewerMode::Hex => self.doc.len().div_ceil(HEX_ROW_BYTES as u64) as usize,
            // The picture is fitted whole into the viewer.
            ViewerMode::Image => 0,
        }
    }

    /// Largest scroll offset in the current mode.
    pub fn last_scroll(&self) -> usize {
        self.content_rows().saturating_sub(1)
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll = self.scroll.saturating_sub(amount);
    }

    /// Scroll offset that fills the screen with the last rows (hex mode:
    /// End and paging stop there instead of leaving one row on screen).
    pub fn last_page_scroll(&self) -> usize {
        self.content_rows().saturating_sub(self.text_rows())
    }

    pub fn scroll_down(&mut self, amount: usize) {
        let last = match self.mode {
            ViewerMode::Hex => self.last_page_scroll(),
            _ => self.last_scroll(),
        };
        self.scroll = (self.scroll + amount).min(last).max(self.scroll.min(last));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(path: PathBuf, allow_image: bool) -> ViewerState {
        ViewerState::load_with_images(
            &crate::fs::vfs::LocalVfs,
            path,
            allow_image,
            EncodingPolicy::Detect,
        )
    }

    #[test]
    fn load_with_images_false_skips_decode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dot.png");
        image::RgbImage::new(1, 1).save(&path).unwrap();

        let with_img = load(path.clone(), true);
        assert!(with_img.image_data.is_some());
        assert_eq!(with_img.mode, ViewerMode::Image);

        let no_img = load(path, false);
        assert!(no_img.image_data.is_none());
        assert_ne!(no_img.mode, ViewerMode::Image);
    }

    /// A local file this user may not read is read with the admin reader
    /// when one is given; a reader that needs the password marks the
    /// viewer so the app asks.
    #[cfg(unix)]
    #[test]
    fn a_refused_file_is_read_as_administrator_when_allowed() {
        use std::os::unix::fs::PermissionsExt;
        if crate::fs::is_elevated() {
            return; // root reads it anyway
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("secret.txt");
        std::fs::write(&path, "mine\n").unwrap();
        let open = |admin: Option<AdminReader>| {
            ViewerState::load_with_admin(
                &crate::fs::vfs::LocalVfs,
                path.clone(),
                false,
                EncodingPolicy::Detect,
                admin,
            )
        };
        let readable = open(Some(|_, _| unreachable!("readable: no sudo")));
        assert!(!readable.as_admin);

        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        let shown = open(Some(|_, _| Ok(b"root only\n".to_vec())));
        assert!(shown.as_admin && !shown.needs_admin);
        assert_eq!(shown.doc.lines(0, 5), ["root only"]);
        let status = super::super::status::status_text(&shown, None, 10);
        assert!(status.contains(&t("viewer_status_admin")), "{status}");

        let asked = open(Some(|_, _| {
            Err(crate::fs::privileges::NeedsAdminPassword.into())
        }));
        assert!(asked.needs_admin && !asked.as_admin);
        assert!(asked.doc.lines(0, 1)[0].contains("secret.txt"));

        let off = open(None);
        assert!(!off.needs_admin && !off.as_admin);
    }

    #[test]
    fn missing_file_shows_error_instead_of_empty_viewer() {
        let vs = load(PathBuf::from("/definitely/missing.txt"), false);
        let lines = vs.doc.lines(0, 10);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("missing.txt"));
        assert_eq!(vs.mode, ViewerMode::Text);
    }

    #[test]
    fn non_utf8_text_opens_as_text_and_encoding_can_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("latin1.txt");
        let (bytes, _, _) = encoding_rs::WINDOWS_1252
            .encode("El pingüino comió piñas en la montaña con su señora.\n");
        std::fs::write(&path, &bytes).unwrap();
        let mut vs = load(path, false);
        assert!(vs.is_text);
        assert_eq!(vs.mode, ViewerMode::Text);
        assert_eq!(vs.doc.encoding(), encoding_rs::WINDOWS_1252);
        assert!(vs.doc.lines(0, 1)[0].contains("pingüino"));
        vs.set_encoding(encoding_rs::UTF_8);
        assert!(vs.doc.lines(0, 1)[0].contains('\u{FFFD}'));
    }

    #[test]
    fn an_encoding_change_detects_the_language_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("run");
        let utf16: Vec<u8> = "#!/bin/bash\necho hi\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        std::fs::write(&path, utf16).unwrap();
        let mut vs = load(path, false);
        vs.detect_syntax(&SyntaxLimits {
            enabled: true,
            max_bytes: 1 << 20,
        });
        vs.set_encoding(encoding_rs::WINDOWS_1252);
        assert!(vs.syntax.borrow().is_none(), "read as bytes: no shebang");
        vs.set_encoding(encoding_rs::UTF_16LE);
        assert_eq!(
            vs.syntax
                .borrow()
                .as_ref()
                .map(|c| c.language().to_string()),
            Some("Shell".into())
        );
    }

    #[test]
    fn binary_opens_in_hex_with_rows_from_size() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("blob.bin");
        std::fs::write(&path, [0u8, 1, 2, 3].repeat(10)).unwrap();
        let mut vs = load(path, false);
        assert!(!vs.is_text);
        assert_eq!(vs.mode, ViewerMode::Hex);
        assert_eq!(vs.content_rows(), 3);
        // The three rows fit on the screen: nothing to scroll.
        vs.scroll_down(10);
        assert_eq!(vs.scroll, 0);
        // Neither text nor image: the toggle never offers image mode.
        vs.toggle_mode();
        assert_eq!(vs.mode, ViewerMode::Text);
        vs.toggle_mode();
        assert_eq!(vs.mode, ViewerMode::Hex);
    }

    /// Hex mode stops paging (and End) at a full last screen instead of
    /// leaving only the last row on it.
    #[test]
    fn hex_paging_stops_at_a_full_last_screen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("blob.bin");
        std::fs::write(&path, [0u8, 1, 2, 3].repeat(400)).unwrap();
        let mut vs = load(path, false);
        assert_eq!(vs.content_rows(), 100);
        let rows = vs.text_rows();
        vs.scroll_down(1000);
        assert_eq!(vs.scroll, 100 - rows);
        assert_eq!(vs.last_page_scroll(), 100 - rows);
    }

    #[test]
    fn image_mode_has_nothing_to_scroll() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tall.png");
        image::RgbImage::new(4, 400).save(&path).unwrap();
        let mut vs = load(path, true);
        assert_eq!(vs.mode, ViewerMode::Image);
        vs.scroll_down(50);
        vs.scroll = vs.last_scroll();
        assert_eq!(vs.scroll, 0);
    }

    #[test]
    fn image_extension_recognises_common_formats() {
        assert!(is_image_extension(Path::new("a.PNG")));
        assert!(is_image_extension(Path::new("b.jpeg")));
        assert!(!is_image_extension(Path::new("c.rs")));
        assert!(!is_image_extension(Path::new("noext")));
    }

    #[test]
    fn text_mode_toggles_to_hex_and_back() {
        let mut state = ViewerState::from_text("n.txt".into(), vec!["a".into(), "b".into()]);
        state.scroll = 1;
        state.toggle_mode();
        assert_eq!(state.mode, ViewerMode::Hex);
        assert_eq!(state.scroll, 0);
        state.toggle_mode();
        assert_eq!(state.mode, ViewerMode::Text);
    }

    #[test]
    fn scroll_up_saturates_at_zero() {
        let mut state = ViewerState::from_text("n.txt".into(), vec!["a".into()]);
        state.scroll_up(3);
        assert_eq!(state.scroll, 0);
        state.scroll = 1;
        state.scroll_down(10);
        assert_eq!(state.scroll, 0);
    }
}
