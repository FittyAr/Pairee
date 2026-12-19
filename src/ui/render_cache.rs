//! Values the renderer derives from the configuration (the parsed theme,
//! the compiled highlight rules). Each is rebuilt only when its source
//! changes, whatever code path changed it, and shared between frames.

use crate::config::settings::types::ColorDepth;
use crate::config::theme::Theme;
use crate::ui::highlight::{HighlightRule, Highlighter};
use crate::ui::resolved_theme::ResolvedTheme;
use std::borrow::Borrow;
use std::sync::{Arc, Mutex};

/// `D` built from a source `S`, rebuilt when the source differs from the
/// one it was built from.
pub struct Derived<S: ToOwned + ?Sized, D> {
    slot: Mutex<Option<(S::Owned, Arc<D>)>>,
}

impl<S: ToOwned + ?Sized, D> Default for Derived<S, D> {
    fn default() -> Self {
        Self {
            slot: Mutex::new(None),
        }
    }
}

impl<S: ToOwned + PartialEq + ?Sized, D> Derived<S, D> {
    /// The value for `source`, built with `build` only when it changed.
    pub fn get(&self, source: &S, build: impl FnOnce(&S) -> D) -> Arc<D> {
        let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        match slot.as_ref() {
            Some((built_from, value)) if built_from.borrow() == source => Arc::clone(value),
            _ => {
                let value = Arc::new(build(source));
                *slot = Some((source.to_owned(), Arc::clone(&value)));
                value
            }
        }
    }

    /// Forgets the value, so the next [`Derived::get`] builds it again.
    fn clear(&self) {
        *self.slot.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// The derived render values of an [`crate::app::context::AppContext`].
#[derive(Default)]
pub struct RenderCache {
    theme: Derived<Theme, ResolvedTheme>,
    highlighter: Derived<[HighlightRule], Highlighter>,
    /// The color depth both were built for.
    depth: Mutex<ColorDepth>,
}

impl RenderCache {
    /// `theme` parsed, its colors as a terminal of `depth` draws them.
    pub fn theme(&self, theme: &Theme, depth: ColorDepth) -> Arc<ResolvedTheme> {
        self.follow(depth);
        self.theme
            .get(theme, |theme| ResolvedTheme::new(theme).adapted(depth))
    }

    /// `rules` compiled, their colors as a terminal of `depth` draws them.
    pub fn highlighter(&self, rules: &[HighlightRule], depth: ColorDepth) -> Arc<Highlighter> {
        self.follow(depth);
        self.highlighter
            .get(rules, |rules| Highlighter::new(rules).adapted(depth))
    }

    /// Rebuilds everything once the color depth changes.
    fn follow(&self, depth: ColorDepth) {
        let mut built_for = self.depth.lock().unwrap_or_else(|e| e.into_inner());
        if *built_for != depth {
            self.theme.clear();
            self.highlighter.clear();
            *built_for = depth;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn rebuilds_only_when_the_source_changes() {
        let derived: Derived<str, usize> = Derived::default();
        let builds = Cell::new(0);
        let build = |s: &str| {
            builds.set(builds.get() + 1);
            s.len()
        };
        assert_eq!(*derived.get("ab", build), 2);
        assert_eq!(*derived.get("ab", build), 2);
        assert_eq!(builds.get(), 1);
        assert_eq!(*derived.get("abc", build), 3);
        assert_eq!(builds.get(), 2);
    }

    #[test]
    fn theme_follows_config_changes() {
        let cache = RenderCache::default();
        let exact = ColorDepth::TrueColor;
        let slate = cache.theme(&Theme::default(), exact);
        let blue = cache.theme(&Theme::classic_blue(), exact);
        assert_ne!(*slate, *blue);
        assert!(Arc::ptr_eq(
            &blue,
            &cache.theme(&Theme::classic_blue(), exact)
        ));
        // Another color depth rebuilds it with the nearest colors.
        let few = cache.theme(&Theme::classic_blue(), ColorDepth::Ansi16);
        assert_eq!(few.panel_bg, ratatui::style::Color::Blue);
        assert_eq!(blue.panel_bg, ratatui::style::Color::Rgb(0, 0, 0xAA));
    }
}
