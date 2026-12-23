use gpui::{
    AnyElement, AnyView, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    StyleRefinement, Styled as _, WeakEntity, Window, div,
};

use focus_kit::size;

use crate::shell::Shell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Titlebar,
    Statusbar,
    Tabs { second: bool },
    Outline,
    Links,
    Info,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Part::Titlebar => "titlebar",
            Part::Statusbar => "statusbar",
            Part::Tabs { .. } => "tabs",
            Part::Outline => "outline",
            Part::Links => "links",
            Part::Info => "info",
        }
    }
}

pub struct Piece {
    shell: WeakEntity<Shell>,
    part: Part,
}

impl Render for Piece {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        focus_kit::draws::count(self.part.name());
        let part = self.part;
        let drawn = self.shell.update(cx, |shell, cx| match part {
            Part::Titlebar => shell.render_titlebar(window, cx),
            Part::Statusbar => shell.render_statusbar(cx),
            Part::Tabs { second } => shell.render_tabs(second, window, cx),
            Part::Outline => shell.render_outline(cx),
            Part::Links => shell.render_links(cx),
            Part::Info => shell.render_info(cx),
        });
        // A kept view is laid out on its own, where a row is only as wide as what it holds.
        let filled = div().flex().flex_col().size_full();
        filled.children(drawn.ok())
    }
}

pub struct Pieces {
    titlebar: Entity<Piece>,
    statusbar: Entity<Piece>,
    tabs: [Entity<Piece>; 2],
    outline: Entity<Piece>,
    links: Entity<Piece>,
    info: Entity<Piece>,
}

impl Pieces {
    pub fn new(cx: &mut Context<Shell>) -> Pieces {
        let shell = cx.entity().downgrade();
        let mut piece = |part| {
            let shell = shell.clone();
            cx.new(|_| Piece { shell, part })
        };
        Pieces {
            titlebar: piece(Part::Titlebar),
            statusbar: piece(Part::Statusbar),
            tabs: [false, true].map(|second| piece(Part::Tabs { second })),
            outline: piece(Part::Outline),
            links: piece(Part::Links),
            info: piece(Part::Info),
        }
    }

    pub fn titlebar(&self) -> AnyElement {
        bar(&self.titlebar, size::TITLE_BAR)
    }

    pub fn statusbar(&self) -> AnyElement {
        bar(&self.statusbar, size::STATUS_BAR)
    }

    pub fn tabs(&self, second: bool) -> AnyElement {
        bar(&self.tabs[usize::from(second)], size::TAB_BAR)
    }

    pub fn outline(&self) -> AnyElement {
        kept(&self.outline)
    }

    pub fn links(&self) -> AnyElement {
        kept(&self.links)
    }

    pub fn info(&self) -> AnyElement {
        kept(&self.info)
    }
}

fn bar(piece: &Entity<Piece>, height: gpui::Pixels) -> AnyElement {
    #[cfg(test)]
    if PLAIN.get() {
        let place = div().flex_none().w_full().h(height);
        return place.child(piece.clone()).into_any_element();
    }
    let style = StyleRefinement::default().flex_none().w_full().h(height);
    keep(piece.clone().into(), style)
}

pub fn kept<V: Render>(view: &Entity<V>) -> AnyElement {
    keep(view.clone().into(), StyleRefinement::default().size_full())
}

fn keep(view: AnyView, style: StyleRefinement) -> AnyElement {
    #[cfg(test)]
    if PLAIN.get() {
        return view.into_any_element();
    }
    view.cached(style).into_any_element()
}

#[cfg(test)]
thread_local! {
    /// Draws every view in its parent, as if none was kept.
    pub static PLAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
