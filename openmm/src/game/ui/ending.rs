//! MM6.exe 0x4A6D54. The Control Center movie is shared, but the
//! destination depends on which special house the event selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    ControlCenter { victory: bool },
    Dome,
    FinalSequence,
    Explosion,
    Victory,
    Loss,
}

impl Ending {
    pub fn start(victory: bool) -> Self {
        Self::ControlCenter { victory }
    }

    pub(crate) fn screen(self) -> &'static str {
        match self {
            Self::ControlCenter { .. } => "ending_control",
            Self::Dome => "ending_dome",
            Self::FinalSequence => "ending_sequence",
            Self::Explosion => "ending_explosion",
            Self::Victory => "ending_victory",
            Self::Loss => "ending_loss",
        }
    }

    pub(crate) fn next(self) -> Option<Self> {
        match self {
            Self::ControlCenter { victory: true } => Some(Self::Dome),
            Self::ControlCenter { victory: false } => Some(Self::Explosion),
            Self::Dome => Some(Self::FinalSequence),
            Self::FinalSequence => Some(Self::Victory),
            Self::Explosion => Some(Self::Loss),
            Self::Victory | Self::Loss => None,
        }
    }
}
