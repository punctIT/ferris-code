use crate::state::UiState;
use crate::state::side_panels::panels::{DETAILS, PREVIEW, PanelSize, SIDEBAR};
use crate::ui::surfaces::floating_card::AROUND;

const CENTER_COMFORT: f32 = 560.0;
const CENTER_LEAST: f32 = 390.0;

pub(super) struct Openness {
    pub(super) sidebar: f32,
    pub(super) details: f32,
    pub(super) preview: f32,
    pub(super) whole: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fit {
    pub(super) width: f32,
    pub(super) most: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Panels {
    pub(super) sidebar: Fit,
    pub(super) details: Fit,
    pub(super) preview: Fit,
}

fn fit(wanted: f32, room: f32, size: &PanelSize) -> Fit {
    let most = room.clamp(size.min, size.max);
    Fit {
        width: wanted.clamp(size.min, most),
        most,
    }
}

impl Panels {
    pub(super) fn arrange(window: f32, state: &UiState, open: &Openness) -> Self {
        let room = window - CENTER_LEAST - PREVIEW.min * open.preview;
        let sidebar = fit(
            state.sidebar.width,
            room - DETAILS.min * open.details,
            &SIDEBAR,
        );
        let details = fit(
            state.details.width,
            room - sidebar.width * open.sidebar,
            &DETAILS,
        );
        let used = sidebar.width * open.sidebar + details.width * open.details;
        let mut preview = fit(
            state.preview.width,
            window - used - CENTER_COMFORT,
            &PREVIEW,
        );
        preview.width += (window - AROUND - preview.width) * open.whole;
        Self {
            sidebar,
            details,
            preview,
        }
    }
}

pub(in crate::app) fn details_shown(window: f32, state: &UiState, preview: bool) -> bool {
    let sidebar = if state.sidebar.open {
        SIDEBAR.usual
    } else {
        0.0
    };
    let for_both = sidebar + DETAILS.usual + PREVIEW.min + CENTER_COMFORT;
    state.details.open && (!preview || window >= for_both)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arrange(window: f32, sidebar: f32, details: f32, preview: f32) -> Panels {
        let mut state = UiState::default();
        state.sidebar.width = sidebar;
        state.details.width = details;
        let open = Openness {
            sidebar: 1.0,
            details: 1.0,
            preview,
            whole: 0.0,
        };
        Panels::arrange(window, &state, &open)
    }

    #[test]
    fn a_panel_can_fill_the_window() {
        let state = UiState::default();
        let open = |whole| Openness {
            sidebar: 1.0 - whole,
            details: 0.0,
            preview: 1.0,
            whole,
        };
        let width = |whole| Panels::arrange(1500.0, &state, &open(whole)).preview.width;
        assert_eq!(width(0.0), PREVIEW.usual);
        assert!(width(0.5) > width(0.0) && width(0.5) < width(1.0));
        assert_eq!(width(1.0), 1500.0 - AROUND);
    }

    #[test]
    fn a_big_window_gives_every_panel_what_it_wants() {
        let p = arrange(1920.0, 400.0, 450.0, 0.0);
        assert_eq!((p.sidebar.width, p.details.width), (400.0, 450.0));
        assert_eq!((p.sidebar.most, p.details.most), (440.0, 480.0));
    }

    #[test]
    fn the_center_always_keeps_some_room() {
        for window in [900.0, 1000.0, 1200.0, 1440.0] {
            let p = arrange(window, SIDEBAR.max, DETAILS.max, 0.0);
            let center = window - p.sidebar.width - p.details.width;
            assert!(center >= CENTER_LEAST, "{window}: {center}");
        }
    }

    #[test]
    fn panels_never_get_narrower_than_their_minimum() {
        let p = arrange(900.0, SIDEBAR.max, DETAILS.max, 1.0);
        assert_eq!(p.sidebar.width, SIDEBAR.min);
        assert_eq!(p.details.width, DETAILS.min);
        assert_eq!(p.preview.width, PREVIEW.min);
    }

    #[test]
    fn details_step_aside_until_the_preview_is_closed() {
        let mut state = UiState::default();
        for window in [900.0, 1440.0] {
            assert!(details_shown(window, &state, false));
            assert!(!details_shown(window, &state, true));
        }
        assert!(details_shown(1500.0, &state, true));
        state.sidebar.width = SIDEBAR.max;
        assert!(details_shown(1500.0, &state, true));
        state.sidebar.open = false;
        assert!(details_shown(1200.0, &state, true));
        state.details.open = false;
        assert!(!details_shown(1500.0, &state, false));
    }
}
