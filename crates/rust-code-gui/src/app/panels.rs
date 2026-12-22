use crate::state::UiState;
use crate::state::panels::{DETAILS, PREVIEW, PanelSize, SIDEBAR};

const CENTER_COMFORT: f32 = 560.0;
const CENTER_LEAST: f32 = 390.0;

pub(super) struct Openness {
    pub(super) sidebar: f32,
    pub(super) details: f32,
    pub(super) preview: f32,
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
        let preview = fit(
            state.preview.width,
            window - used - CENTER_COMFORT,
            &PREVIEW,
        );
        Self {
            sidebar,
            details,
            preview,
        }
    }
}

pub(super) fn details_have_room(window: f32, state: &UiState, preview: bool) -> bool {
    let sidebar = if state.sidebar.open { SIDEBAR.min } else { 0.0 };
    !preview || window >= sidebar + DETAILS.min + PREVIEW.min + CENTER_LEAST
}

pub(super) fn details_and_preview_fit(window: f32, state: &UiState) -> bool {
    let sidebar = if state.sidebar.open {
        state.sidebar.width
    } else {
        0.0
    };
    window >= sidebar + state.details.width + PREVIEW.min + CENTER_COMFORT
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
        };
        Panels::arrange(window, &state, &open)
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
    fn details_step_aside_when_the_preview_needs_the_room() {
        let mut state = UiState::default();
        assert!(details_have_room(900.0, &state, false));
        assert!(!details_have_room(900.0, &state, true));
        assert!(!details_have_room(1100.0, &state, true));
        assert!(details_have_room(1440.0, &state, true));
        state.sidebar.open = false;
        assert!(details_have_room(1100.0, &state, true));
    }

    #[test]
    fn panels_never_get_narrower_than_their_minimum() {
        let p = arrange(900.0, SIDEBAR.max, DETAILS.max, 1.0);
        assert_eq!(p.sidebar.width, SIDEBAR.min);
        assert_eq!(p.details.width, DETAILS.min);
        assert_eq!(p.preview.width, PREVIEW.min);
    }

    #[test]
    fn details_and_preview_need_a_wide_window() {
        let mut state = UiState::default();
        assert!(details_and_preview_fit(1500.0, &state));
        state.details.width = DETAILS.max;
        assert!(!details_and_preview_fit(1500.0, &state));
        state.sidebar.open = false;
        assert!(details_and_preview_fit(1500.0, &state));
    }
}
