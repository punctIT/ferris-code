use appcui::graphics::{CharAttribute, CharFlags, Character, Color};
use appcui::system::{Theme, Themes};

use crate::look::{Palette, bold, ink, on};

#[derive(Clone, Copy)]
struct States {
    normal: CharAttribute,
    focused: CharAttribute,
    hovered: CharAttribute,
    pressed: CharAttribute,
    inactive: CharAttribute,
}

macro_rules! paint {
    ($($place:expr),+ => $states:expr) => {{
        let states: States = $states;
        $(
            $place.normal = states.normal;
            $place.focused = states.focused;
            $place.hovered = states.hovered;
            $place.pressed_or_selected = states.pressed;
            $place.inactive = states.inactive;
        )+
    }};
}

pub fn theme(p: &Palette) -> Theme {
    let mut theme = Theme::new(Themes::DarkGray);
    theme.desktop.character = Character::with_attributes(' ', on(p.bg, p.text));
    texts(&mut theme, p);
    menus(&mut theme, p);
    windows(&mut theme, p);
    buttons(&mut theme, p);
    lists(&mut theme, p);
    reading(&mut theme, p);
    theme
}

fn states(
    normal: CharAttribute,
    focused: CharAttribute,
    hovered: CharAttribute,
    pressed: CharAttribute,
    inactive: Color,
) -> States {
    States {
        normal,
        focused,
        hovered,
        inactive: CharAttribute::new(inactive, normal.background, CharFlags::None),
        pressed,
    }
}

fn texts(theme: &mut Theme, p: &Palette) {
    let text = &mut theme.text;
    text.normal = ink(p.text);
    text.hot_key = ink(p.accent_text);
    text.inactive = ink(p.disabled);
    text.error = ink(p.red);
    text.warning = ink(p.yellow);
    text.hovered = ink(p.accent_text);
    text.focused = ink(p.strong);
    text.highlighted = bold(p.accent_text);
    text.enphasized_1 = ink(p.blue);
    text.enphasized_2 = ink(p.green);
    text.enphasized_3 = ink(p.function);

    let symbol = &mut theme.symbol;
    symbol.inactive = ink(p.disabled);
    symbol.hovered = on(p.accent, p.on_accent);
    symbol.pressed = on(p.selected, p.strong);
    symbol.checked = ink(p.green);
    symbol.unchecked = ink(p.muted);
    symbol.unknown = ink(p.yellow);
    symbol.arrows = ink(p.muted);
    symbol.close = ink(p.red);
    symbol.maximized = ink(p.muted);
    symbol.resize = ink(p.muted);

    theme.tooltip.text = on(p.selected, p.text);
    theme.tooltip.arrow = ink(p.selected);
}

fn menus(theme: &mut Theme, p: &Palette) {
    let sides = [(&mut theme.menu, p.bg), (&mut theme.parent_menu, p.sidebar)];
    for (menu, back) in sides {
        let row = |color: Color| {
            states(
                on(back, color),
                on(back, color),
                on(p.accent, p.on_accent),
                on(p.selected, p.strong),
                p.disabled,
            )
        };
        paint!(menu.text => row(p.secondary));
        paint!(menu.hotkey => row(p.strong));
        paint!(menu.shortcut, menu.symbol => row(p.muted));
    }
}

fn windows(theme: &mut Theme, p: &Palette) {
    let window = &mut theme.window;
    window.normal = on(p.surface, p.text);
    window.inactive = on(p.bg, p.muted);
    window.error = on(p.surface, p.text);
    window.warning = on(p.surface, p.text);
    window.info = on(p.surface, p.text);
    window.bar.focus = CharAttribute::new(p.accent_text, p.surface, CharFlags::Bold);
    window.bar.normal = on(p.surface, p.muted);
    window.bar.resizing = on(p.surface, p.accent_text);
    window.bar.close_button = ink(p.red);
    window.bar.maximize_button = ink(p.muted);
    window.bar.tag = ink(p.muted);
    window.bar.hotkey = ink(p.muted);
    paint!(theme.border => states(
        ink(p.input_border),
        ink(p.accent),
        ink(p.accent_text),
        ink(p.accent),
        p.border,
    ));
    paint!(theme.lines => states(
        ink(p.surface),
        ink(p.surface),
        ink(p.accent_text),
        ink(p.accent),
        p.surface,
    ));
}

fn buttons(theme: &mut Theme, p: &Palette) {
    let regular = &mut theme.button.regular;
    let button = |color: Color| {
        states(
            on(p.selected, color),
            on(p.accent, p.on_accent),
            on(p.accent_text, p.on_accent),
            on(p.accent, p.on_accent),
            p.disabled,
        )
    };
    paint!(regular.text => button(p.text));
    paint!(regular.hotkey => button(p.accent_text));
    regular.shadow = ink(p.surface);

    let framed = &mut theme.button.framed;
    let edge = |color: Color| {
        states(
            ink(color),
            ink(p.accent_text),
            ink(p.strong),
            ink(p.accent),
            p.disabled,
        )
    };
    paint!(framed.text => edge(p.text));
    paint!(framed.hotkey => edge(p.accent_text));
    paint!(framed.border => edge(p.input_border));
    framed.dark_margin = ink(p.border);
    framed.light_margin = ink(p.input_border);

    let tab = |color: Color| {
        states(
            on(p.sidebar, color),
            on(p.sidebar, color),
            on(p.selected, p.strong),
            on(p.selected, p.accent_text),
            p.disabled,
        )
    };
    paint!(theme.tab.text => tab(p.muted));
    paint!(theme.tab.hotkey => tab(p.muted));
    paint!(theme.accordion.text => tab(p.muted));
    paint!(theme.accordion.hotkey => tab(p.muted));
    let turned = |color: Color| {
        states(
            ink(color),
            on(p.selected, color),
            on(p.accent, p.on_accent),
            on(p.accent, p.on_accent),
            p.disabled,
        )
    };
    paint!(theme.toggle_button.selected => turned(p.accent_text));
    paint!(theme.toggle_button.unselected => turned(p.muted));
}

fn lists(theme: &mut Theme, p: &Palette) {
    let current = &mut theme.list_current_item;
    current.focus = on(p.selected, p.accent_text);
    current.over_inactive = on(p.selected, p.text);
    current.over_selection = on(p.selected, p.accent_text);
    current.normal = ink(p.accent_text);
    current.selected = on(p.selected, p.strong);
    current.icon = ink(p.accent_text);

    let header = states(
        on(p.surface, p.muted),
        on(p.surface, p.muted),
        on(p.selected, p.strong),
        on(p.selected, p.strong),
        p.disabled,
    );
    paint!(theme.header.text => header);
    paint!(theme.header.hotkey => header);
    paint!(theme.header.symbol => header);

    let bar = |color: Color| {
        states(
            ink(color),
            ink(color),
            ink(p.accent_text),
            ink(p.accent),
            p.border,
        )
    };
    paint!(theme.scrollbar.arrow => bar(p.muted));
    paint!(theme.scrollbar.bar => bar(p.border));
    paint!(theme.scrollbar.position => bar(p.muted));
    theme.searchbar.normal = on(p.surface, p.muted);
    theme.searchbar.focused = on(p.selected, p.strong);
    theme.searchbar.count = on(p.selected, p.muted);
    paint!(theme.editor => states(
        on(p.bg, p.secondary),
        on(p.bg, p.strong),
        on(p.bg, p.strong),
        on(p.selected, p.strong),
        p.disabled,
    ));
}

fn reading(theme: &mut Theme, p: &Palette) {
    let page = &mut theme.markdown;
    page.text = ink(p.text);
    page.bold = bold(p.strong);
    page.italic = CharAttribute::new(p.text, Color::Transparent, CharFlags::Italic);
    page.link = CharAttribute::new(p.blue, Color::Transparent, CharFlags::Underline);
    page.code = ink(p.inline_code);
    page.code_block = on(p.code_bg, p.code_text);
    page.h1 = bold(p.accent_text);
    page.h2 = bold(p.strong);
    page.h3 = bold(p.text);
    page.ordered_list = ink(p.accent_text);
    page.unordered_list = ink(p.accent_text);
    page.table = ink(p.border);
    page.table_header = bold(p.strong);
    theme.progressbar.background = p.selected;
    theme.progressbar.progress = p.accent;
    theme.progressbar.text = p.strong;
    let link = CharAttribute::new(p.blue, Color::Transparent, CharFlags::Underline);
    paint!(theme.hyperlink => states(link, link, bold(p.accent_text), link, p.disabled));
}
