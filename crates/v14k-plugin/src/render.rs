//! Key image rendering (tally lights and on-air accents).

use roland_rs::devices::v14k::types::{OnOff, OutputAssign, Source, TallyState};
use roland_rs::devices::v14k::V14kState;

use crate::contracts::ActionSettings;
use crate::kind::ActionKind;

/// Which tally lamps a source key mirrors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TallyCheck {
    Off,
    Pgm,
    Pst,
    Both,
}

impl TallyCheck {
    pub fn parse(value: &str, kind: ActionKind) -> Self {
        match value {
            "off" => Self::Off,
            "pgm" => Self::Pgm,
            "pst" => Self::Pst,
            "both" => Self::Both,
            // Default: PGM keys follow PGM, PST keys follow PST.
            _ if kind == ActionKind::SelectPgm => Self::Pgm,
            _ if kind == ActionKind::SelectPst => Self::Pst,
            _ => Self::Off,
        }
    }

    pub fn active(self, state: TallyState) -> bool {
        match self {
            Self::Off => false,
            Self::Pgm => state.is_program(),
            Self::Pst => state.is_preview(),
            Self::Both => state != TallyState::Off,
        }
    }
}

/// Accent colour drawn over the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Program,
    Preview,
    Both,
    Aux,
    Active,
}

/// Accent for a keypad action, or `None` when the key should stay plain.
pub fn key_accent(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
) -> Option<Accent> {
    match kind {
        ActionKind::SelectPgm | ActionKind::SelectPst => {
            let check = TallyCheck::parse(&settings.tally_check, kind);
            if check == TallyCheck::Off {
                return selected_accent(kind, settings, state);
            }
            let index = tally_index(&settings.source)?;
            let tally = state.tally.get(usize::from(index)).copied()?;
            if !check.active(tally) {
                return None;
            }
            Some(match tally {
                TallyState::Both => Accent::Both,
                TallyState::Program => Accent::Program,
                _ => Accent::Preview,
            })
        }
        ActionKind::Ftb => state
            .output_fade
            .filter(|fade| fade.is_active())
            .map(|_| Accent::Program),
        ActionKind::Dsk => state
            .dsk_pgm
            .filter(|on| *on == OnOff::On)
            .map(|_| Accent::Active),
        ActionKind::Pinp => state
            .pinp_pgm
            .filter(|on| *on == OnOff::On)
            .map(|_| Accent::Active),
        ActionKind::Split => state
            .split
            .filter(|on| *on == OnOff::On)
            .map(|_| Accent::Aux),
        ActionKind::RoiMode => state
            .roi_mode
            .filter(|on| *on == OnOff::On)
            .map(|_| Accent::Active),
        ActionKind::Memory => memory_accent(settings, state),
        ActionKind::OutputAssign => output_accent(settings, state),
        ActionKind::InputAssign => input_accent(settings, state),
        ActionKind::Transition => transition_accent(settings, state),
        ActionKind::AutoMixing => state
            .auto_mixing
            .filter(|on| *on == OnOff::On)
            .map(|_| Accent::Aux),
        ActionKind::AutoSwitching => state
            .auto_switching
            .filter(|on| *on == OnOff::On)
            .map(|_| Accent::Aux),
        ActionKind::AudioInput => audio_input_accent(settings, state),
        ActionKind::AudioOutput => audio_output_accent(settings, state),
        ActionKind::StillCapture | ActionKind::StillDelete => None,
        _ => None,
    }
}

fn selected_accent(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
) -> Option<Accent> {
    let source = Source::parse(&settings.source).ok()?;
    let selected = if kind == ActionKind::SelectPgm {
        state.pgm
    } else {
        state.pst
    };
    if selected != Some(source) {
        return None;
    }
    Some(if kind == ActionKind::SelectPgm {
        Accent::Program
    } else {
        Accent::Preview
    })
}

fn tally_index(source: &str) -> Option<u8> {
    Source::parse(source).ok().and_then(Source::tally_index)
}

fn memory_accent(settings: &ActionSettings, state: &V14kState) -> Option<Accent> {
    let slot: u8 = settings.slot.trim().parse().ok()?;
    if state.memory == roland_rs::devices::v14k::types::MemorySlot::new(slot).ok() {
        Some(Accent::Active)
    } else {
        None
    }
}

fn output_accent(settings: &ActionSettings, state: &V14kState) -> Option<Accent> {
    let port = roland_rs::devices::v14k::types::OutputPort::parse(&settings.output).ok()?;
    let wanted = OutputAssign::parse(&settings.assign).ok()?;
    if state.output_assign[usize::from(port.index())] == Some(wanted) {
        Some(Accent::Active)
    } else {
        None
    }
}

fn input_accent(settings: &ActionSettings, state: &V14kState) -> Option<Accent> {
    let channel = settings
        .input
        .strip_prefix("INPUT")
        .and_then(|n| n.parse::<u8>().ok())
        .and_then(|n| roland_rs::devices::v14k::types::InputChannel::new(n).ok())?;
    let wanted = roland_rs::devices::v14k::types::InputAssign::parse(&settings.assign).ok()?;
    if state.input_assign[usize::from(channel.index())] == Some(wanted) {
        Some(Accent::Active)
    } else {
        None
    }
}

fn transition_accent(settings: &ActionSettings, state: &V14kState) -> Option<Accent> {
    let kind = roland_rs::devices::v14k::types::TransitionKind::parse(match settings.op.as_str() {
        "wipe" => "WIPE",
        _ => "MIX",
    })
    .ok()?;
    if state.transition_kind == Some(kind) {
        Some(Accent::Active)
    } else {
        None
    }
}

fn audio_input_accent(settings: &ActionSettings, state: &V14kState) -> Option<Accent> {
    let input = roland_rs::devices::v14k::types::AudioInput::parse(&settings.input).ok()?;
    if state.audio_input_mute[usize::from(input.index())] == Some(OnOff::On) {
        Some(Accent::Program)
    } else if state.audio_input_solo[usize::from(input.index())] == Some(OnOff::On) {
        Some(Accent::Aux)
    } else {
        None
    }
}

fn audio_output_accent(settings: &ActionSettings, state: &V14kState) -> Option<Accent> {
    let bus = roland_rs::devices::v14k::types::AudioBus::parse(&settings.bus).ok()?;
    if state.audio_output_mute[usize::from(bus.index())] == Some(OnOff::On) {
        Some(Accent::Program)
    } else {
        None
    }
}

/// SVG data URI for an accent, or `None` when the key should be cleared.
pub fn accent_image(accent: Accent) -> String {
    let svg = match accent {
        Accent::Program => solid("#E10600"),
        Accent::Preview => solid("#00A651"),
        Accent::Aux => solid("#F2A900"),
        Accent::Active => solid("#0060A9"),
        Accent::Both => concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"144\" height=\"144\">",
            "<rect width=\"144\" height=\"72\" fill=\"#E10600\"/>",
            "<rect y=\"72\" width=\"144\" height=\"72\" fill=\"#00A651\"/>",
            "</svg>"
        )
        .to_string(),
    };
    format!("data:image/svg+xml;charset=utf8,{svg}")
}

fn solid(fill: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144"><rect width="144" height="144" fill="{fill}"/></svg>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pgm_key_follows_program_tally() {
        let settings = ActionSettings {
            source: "HDMI1".to_string(),
            ..ActionSettings::default()
        };
        let mut state = V14kState::default();
        state.tally[0] = TallyState::Program;
        assert_eq!(
            key_accent(ActionKind::SelectPgm, &settings, &state),
            Some(Accent::Program)
        );
        state.tally[0] = TallyState::Preview;
        assert_eq!(key_accent(ActionKind::SelectPgm, &settings, &state), None);
    }

    #[test]
    fn pst_key_defaults_to_preview_check() {
        let settings = ActionSettings {
            source: "INPUT3".to_string(),
            ..ActionSettings::default()
        };
        let mut state = V14kState::default();
        state.tally[9] = TallyState::Both;
        assert_eq!(
            key_accent(ActionKind::SelectPst, &settings, &state),
            Some(Accent::Both)
        );
    }

    #[test]
    fn tally_check_off_uses_selected_source() {
        let settings = ActionSettings {
            source: "HDMI2".to_string(),
            tally_check: "off".to_string(),
            ..ActionSettings::default()
        };
        let state = V14kState {
            pgm: Some(Source::Hdmi2),
            ..V14kState::default()
        };
        assert_eq!(
            key_accent(ActionKind::SelectPgm, &settings, &state),
            Some(Accent::Program)
        );
    }

    #[test]
    fn accent_images_are_svg_data_uris() {
        assert!(accent_image(Accent::Program).starts_with("data:image/svg+xml"));
        assert!(accent_image(Accent::Both).contains("E10600"));
        assert!(accent_image(Accent::Active).contains("0060A9"));
    }

    #[test]
    fn memory_and_output_accent() {
        let mut state = V14kState {
            memory: roland_rs::devices::v14k::types::MemorySlot::new(3).ok(),
            ..V14kState::default()
        };
        let settings = ActionSettings {
            slot: "3".to_string(),
            ..ActionSettings::default()
        };
        assert_eq!(
            key_accent(ActionKind::Memory, &settings, &state),
            Some(Accent::Active)
        );

        let settings = ActionSettings {
            output: "HDMI4".to_string(),
            assign: "PVW".to_string(),
            ..ActionSettings::default()
        };
        state.output_assign[1] = Some(OutputAssign::Pvw);
        assert_eq!(
            key_accent(ActionKind::OutputAssign, &settings, &state),
            Some(Accent::Active)
        );
    }
}
