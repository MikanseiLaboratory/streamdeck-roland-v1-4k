//! Action identifiers shared by the registry, the runtime and the manifest.

/// Plugin UUID prefix.
pub const PREFIX: &str = "dev.mikanseilaboratory.v14k.";

/// Every action exposed by this plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActionKind {
    SelectPgm,
    SelectPst,
    Cut,
    Auto,
    Ftb,
    Transition,
    Pinp,
    Dsk,
    Split,
    RoiMode,
    InputAssign,
    OutputAssign,
    AudioInput,
    AudioOutput,
    AutoMixing,
    AutoSwitching,
    Memory,
    StillCapture,
    StillDelete,
    Camera,
    System,
    Custom,
    DialFader,
    DialTransitionTime,
    DialDsk,
    DialPinpPosition,
    DialSplitPosition,
    DialRoiZoom,
    DialRoiPosition,
    DialAudioLevel,
    DialCamera,
}

impl ActionKind {
    /// Manifest UUID.
    pub const fn uuid(self) -> &'static str {
        match self {
            Self::SelectPgm => "dev.mikanseilaboratory.v14k.select-pgm",
            Self::SelectPst => "dev.mikanseilaboratory.v14k.select-pst",
            Self::Cut => "dev.mikanseilaboratory.v14k.cut",
            Self::Auto => "dev.mikanseilaboratory.v14k.auto",
            Self::Ftb => "dev.mikanseilaboratory.v14k.ftb",
            Self::Transition => "dev.mikanseilaboratory.v14k.transition",
            Self::Pinp => "dev.mikanseilaboratory.v14k.pinp",
            Self::Dsk => "dev.mikanseilaboratory.v14k.dsk",
            Self::Split => "dev.mikanseilaboratory.v14k.split",
            Self::RoiMode => "dev.mikanseilaboratory.v14k.roi-mode",
            Self::InputAssign => "dev.mikanseilaboratory.v14k.input-assign",
            Self::OutputAssign => "dev.mikanseilaboratory.v14k.output-assign",
            Self::AudioInput => "dev.mikanseilaboratory.v14k.audio-input",
            Self::AudioOutput => "dev.mikanseilaboratory.v14k.audio-output",
            Self::AutoMixing => "dev.mikanseilaboratory.v14k.auto-mixing",
            Self::AutoSwitching => "dev.mikanseilaboratory.v14k.auto-switching",
            Self::Memory => "dev.mikanseilaboratory.v14k.memory",
            Self::StillCapture => "dev.mikanseilaboratory.v14k.still-capture",
            Self::StillDelete => "dev.mikanseilaboratory.v14k.still-delete",
            Self::Camera => "dev.mikanseilaboratory.v14k.camera",
            Self::System => "dev.mikanseilaboratory.v14k.system",
            Self::Custom => "dev.mikanseilaboratory.v14k.custom",
            Self::DialFader => "dev.mikanseilaboratory.v14k.dial-fader",
            Self::DialTransitionTime => "dev.mikanseilaboratory.v14k.dial-transition-time",
            Self::DialDsk => "dev.mikanseilaboratory.v14k.dial-dsk",
            Self::DialPinpPosition => "dev.mikanseilaboratory.v14k.dial-pinp-position",
            Self::DialSplitPosition => "dev.mikanseilaboratory.v14k.dial-split-position",
            Self::DialRoiZoom => "dev.mikanseilaboratory.v14k.dial-roi-zoom",
            Self::DialRoiPosition => "dev.mikanseilaboratory.v14k.dial-roi-position",
            Self::DialAudioLevel => "dev.mikanseilaboratory.v14k.dial-audio-level",
            Self::DialCamera => "dev.mikanseilaboratory.v14k.dial-camera",
        }
    }

    /// `true` for Stream Deck + encoder actions.
    pub const fn is_encoder(self) -> bool {
        matches!(
            self,
            Self::DialFader
                | Self::DialTransitionTime
                | Self::DialDsk
                | Self::DialPinpPosition
                | Self::DialSplitPosition
                | Self::DialRoiZoom
                | Self::DialRoiPosition
                | Self::DialAudioLevel
                | Self::DialCamera
        )
    }

    /// Short identifier after [`PREFIX`] (`select-pgm`, `dial-fader`, …).
    pub fn slug(self) -> &'static str {
        self.uuid().strip_prefix(PREFIX).unwrap_or("")
    }

    /// Look up an action from its full manifest UUID.
    #[must_use]
    pub fn from_uuid(uuid: &str) -> Option<Self> {
        let slug = uuid.strip_prefix(PREFIX)?;
        Self::ALL.iter().copied().find(|kind| kind.slug() == slug)
    }

    /// Every action kind.
    pub const ALL: [Self; 31] = [
        Self::SelectPgm,
        Self::SelectPst,
        Self::Cut,
        Self::Auto,
        Self::Ftb,
        Self::Transition,
        Self::Pinp,
        Self::Dsk,
        Self::Split,
        Self::RoiMode,
        Self::InputAssign,
        Self::OutputAssign,
        Self::AudioInput,
        Self::AudioOutput,
        Self::AutoMixing,
        Self::AutoSwitching,
        Self::Memory,
        Self::StillCapture,
        Self::StillDelete,
        Self::Camera,
        Self::System,
        Self::Custom,
        Self::DialFader,
        Self::DialTransitionTime,
        Self::DialDsk,
        Self::DialPinpPosition,
        Self::DialSplitPosition,
        Self::DialRoiZoom,
        Self::DialRoiPosition,
        Self::DialAudioLevel,
        Self::DialCamera,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_are_unique_and_parse_back() {
        let mut seen = std::collections::HashSet::new();
        for kind in ActionKind::ALL {
            assert!(seen.insert(kind.uuid()), "duplicate UUID {}", kind.uuid());
            assert_eq!(ActionKind::from_uuid(kind.uuid()), Some(kind));
        }
    }

    #[test]
    fn encoder_kinds_are_classified() {
        assert!(ActionKind::DialFader.is_encoder());
        assert!(!ActionKind::SelectPgm.is_encoder());
        assert_eq!(ActionKind::SelectPgm.slug(), "select-pgm");
        assert_eq!(ActionKind::DialAudioLevel.slug(), "dial-audio-level");
    }
}
