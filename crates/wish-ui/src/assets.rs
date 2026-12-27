//! The icons the design uses, and the assets HeroGPUI's components need.
//!
//! The icons are Lucide's (ISC, `icons/LICENSE`), copied into `icons/` from
//! its 1.43.0 release: only those [`IconName`] lists are compiled in.
//! HeroGPUI ships a Lucide set too, but not every icon the pages use, so the
//! app keeps its own, served under `icons/` beside HeroGPUI's (its chrome
//! glyphs, its Lucide set), which [`UiAssets`] serves after them.

use std::borrow::Cow;

use gpui::{
    AnyElement, App, AssetSource, IntoElement, Pixels, RenderOnce, Result, SharedString,
    StyleRefinement, Styled, Svg, Window, px, svg,
};
use herogpui::HeroGpuiAssets;
use wish_core::model::Pool;

/// Declares [`IconName`] and the files its variants are served from.
macro_rules! icons {
    ($($variant:ident => $file:literal),+ $(,)?) => {
        /// An icon of the design: a Lucide icon (a filled star besides).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum IconName {
            $(
                #[doc = concat!("`icons/", $file, ".svg`.")]
                $variant,
            )+
        }

        impl IconName {
            /// Every icon, in the order declared.
            pub const ALL: &[IconName] = &[$(IconName::$variant),+];

            /// The asset path it is served at.
            pub fn path(self) -> SharedString {
                match self {
                    $(IconName::$variant => SharedString::new_static(concat!("icons/", $file, ".svg")),)+
                }
            }

            fn svg(self) -> &'static [u8] {
                match self {
                    $(IconName::$variant => include_bytes!(concat!("../icons/", $file, ".svg")),)+
                }
            }
        }
    };
}

icons! {
    ArrowDownWideNarrow => "arrow-down-wide-narrow",
    ArrowLeft => "arrow-left",
    ArrowLeftRight => "arrow-left-right",
    ArrowUpNarrowWide => "arrow-up-narrow-wide",
    BookMarked => "book-marked",
    BookOpen => "book-open",
    Calculator => "calculator",
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    Circle => "circle",
    Close => "close",
    CloudDownload => "cloud-download",
    Copy => "copy",
    FlaskConical => "flask-conical",
    FolderOpen => "folder-open",
    Funnel => "funnel",
    Gem => "gem",
    GripVertical => "grip-vertical",
    Import => "import",
    Info => "info",
    LayoutDashboard => "layout-dashboard",
    Minus => "minus",
    PanelLeft => "panel-left",
    Pause => "pause",
    Play => "play",
    Plus => "plus",
    RefreshCw => "refresh-cw",
    ScrollText => "scroll-text",
    Search => "search",
    Settings => "settings",
    Sparkles => "sparkles",
    Sprout => "sprout",
    Star => "star",
    StarFill => "star-fill",
    Swords => "swords",
    Ticket => "ticket",
    TriangleAlert => "triangle-alert",
    UserPen => "user-pen",
    UserPlus => "user-plus",
    UserRound => "user-round",
}

impl From<IconName> for SharedString {
    fn from(icon: IconName) -> Self {
        icon.path()
    }
}

/// An icon, 16 px and in the text's colour unless told otherwise: size and
/// colour it as any element (`.size_4()`, `.text_color(…)`).
#[derive(IntoElement)]
pub struct Icon {
    svg: Svg,
}

impl Icon {
    /// The icon `name`.
    pub fn new(name: IconName) -> Self {
        Self {
            svg: svg().path(name.path()).flex_none(),
        }
    }

    /// 14 px, for a small control.
    pub fn small(self) -> Self {
        self.size(px(14.))
    }

    /// `size` square.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.svg = self.svg.size(size.into());
        self
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Icon::new(name)
    }
}

impl From<Icon> for AnyElement {
    fn from(icon: Icon) -> Self {
        icon.into_any_element()
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        self.svg.style()
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let mut svg = self.svg;
        if svg.style().size.width.is_none() {
            svg = svg.size(px(16.));
        }
        // GPUI paints an svg in its own text colour, not the one it sits in.
        if svg.style().text.color.is_none() {
            svg = svg.text_color(window.text_style().color);
        }
        svg
    }
}

/// The design system's assets: its icons, then HeroGPUI's. An app with
/// assets of its own serves those first and falls back to this.
pub struct UiAssets;

impl AssetSource for UiAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(icon) = IconName::ALL.iter().find(|icon| icon.path() == path) {
            return Ok(Some(Cow::Borrowed(icon.svg())));
        }
        HeroGpuiAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = HeroGpuiAssets.list(path)?;
        paths.extend(
            IconName::ALL
                .iter()
                .map(|icon| icon.path())
                .filter(|icon| icon.starts_with(path)),
        );
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

/// The icon that stands for a banner type, in the sidebar and on its cards.
pub fn pool_icon(pool: Pool) -> IconName {
    match pool {
        Pool::CharacterEvent => IconName::Sparkles,
        Pool::WeaponEvent => IconName::Swords,
        Pool::Standard => IconName::Star,
        Pool::Chronicled => IconName::ScrollText,
        Pool::Beginners => IconName::Sprout,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_served() {
        for icon in IconName::ALL {
            let svg = UiAssets.load(&icon.path()).unwrap().expect("served");
            assert!(svg.starts_with(b"<svg"), "{:?} is not an svg", icon);
        }
    }

    #[test]
    fn herogpuis_own_glyphs_are_served_too() {
        assert!(UiAssets.load(herogpui::icons::CHECK).unwrap().is_some());
    }
}
