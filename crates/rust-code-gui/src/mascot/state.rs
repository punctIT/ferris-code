use common::Activity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MascotState {
    Idle,
    Thinking,
    Working,
    Waiting,
    Done,
    Sleeping,
    Walking { right: bool },
    Held,
    Offline,
}

impl MascotState {
    pub const KINDS: usize = 9;

    #[cfg(test)]
    pub const ALL: [Self; 10] = [
        Self::Idle,
        Self::Thinking,
        Self::Working,
        Self::Waiting,
        Self::Done,
        Self::Sleeping,
        Self::Walking { right: true },
        Self::Walking { right: false },
        Self::Held,
        Self::Offline,
    ];

    pub(super) fn kind(self) -> usize {
        match self {
            Self::Idle => 0,
            Self::Thinking => 1,
            Self::Working => 2,
            Self::Waiting => 3,
            Self::Done => 4,
            Self::Sleeping => 5,
            Self::Walking { .. } => 6,
            Self::Held => 7,
            Self::Offline => 8,
        }
    }

    pub(super) fn direction(self) -> f32 {
        match self {
            Self::Walking { right: false } => -1.0,
            _ => 1.0,
        }
    }

    pub(super) fn still_time(self) -> f32 {
        match self {
            Self::Idle => 1.2,
            Self::Thinking => 0.16,
            Self::Working => 0.32,
            Self::Waiting => 0.45,
            Self::Done => 1.45,
            Self::Sleeping => 1.0,
            Self::Walking { .. } => 0.3,
            Self::Held => 0.5,
            Self::Offline => 3.0,
        }
    }
}

impl From<Activity> for MascotState {
    fn from(a: Activity) -> Self {
        match a {
            Activity::Idle => Self::Idle,
            Activity::Thinking => Self::Thinking,
            Activity::Working => Self::Working,
            Activity::NeedsInput => Self::Waiting,
            Activity::Done => Self::Done,
        }
    }
}
