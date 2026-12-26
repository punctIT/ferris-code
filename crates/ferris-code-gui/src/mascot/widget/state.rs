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
    Announcing,
}

impl MascotState {
    pub const KINDS: usize = 10;

    #[cfg(test)]
    pub const ALL: [Self; 11] = [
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
        Self::Announcing,
    ];

    pub(in crate::mascot) fn kind(self) -> usize {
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
            Self::Announcing => 9,
        }
    }

    pub(in crate::mascot) fn direction(self) -> f32 {
        match self {
            Self::Walking { right: false } => -1.0,
            _ => 1.0,
        }
    }

    pub(in crate::mascot) fn still_time(self) -> f32 {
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
            Self::Announcing => 2.2,
        }
    }
}

impl From<Activity> for MascotState {
    fn from(a: Activity) -> Self {
        match a {
            Activity::Idle | Activity::Queued => Self::Idle,
            Activity::Thinking => Self::Thinking,
            Activity::Working => Self::Working,
            Activity::NeedsInput => Self::Waiting,
            Activity::Done => Self::Done,
            Activity::Offline => Self::Offline,
            Activity::Asleep | Activity::LimitReached { .. } => Self::Sleeping,
        }
    }
}
