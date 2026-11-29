//! Encoder (Stream Deck + dial) behaviour.
//!
//! Dials send absolute values, so the plugin keeps a per-context [`DialState`]
//! value, seeded from the cached device state, and applies the tick delta to it.
//! Touch taps change what the dial edits (axis, level/gain, ROI slot, …) without
//! sending anything; presses send the associated action (CUT, AUTO, toggles).

use roland_rs::devices::v14k::command::{self, V14kCommand};
use roland_rs::devices::v14k::types::{
    AudioLevel, DskLevel, OnOff, PinpPosition, Roi, RoiPosition, RoiZoom, SplitPosition,
    TransitionTarget, TransitionTime, VideoFaderLevel,
};
use roland_rs::devices::v14k::V14kState;

use crate::contracts::ActionSettings;
use crate::kind::ActionKind;
use crate::ops::{parse_audio_bus, parse_audio_input, parse_camera, parse_roi};

/// Per-context dial state.
#[derive(Debug, Clone, Default)]
pub struct DialState {
    /// Last value seen or sent (optimistic until the poll catches up).
    pub value: Option<i32>,
    /// Secondary selector: axis, level/gain, ROI slot, …
    pub alt: u8,
}

/// Result of a dial interaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialOutcome {
    /// Send this command.
    Command(V14kCommand),
    /// Only the display changed.
    Refresh,
    /// Nothing to do.
    None,
}

/// Handle a rotation.
pub fn rotate(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &mut DialState,
    ticks: i64,
    pressed: bool,
) -> DialOutcome {
    if ticks == 0 {
        return DialOutcome::None;
    }
    let base = dial
        .value
        .or_else(|| read_value(kind, settings, state, dial))
        .unwrap_or_else(|| default_value(kind));
    let step = step_size(kind, pressed) * ticks;
    let next = clamp(base + step as i32, kind);
    dial.value = Some(next);
    match build_value_command(kind, settings, state, dial, next) {
        Some(command) => DialOutcome::Command(command),
        None => DialOutcome::None,
    }
}

/// Handle an encoder press.
pub fn press(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
    _dial: &mut DialState,
) -> DialOutcome {
    let command = match kind {
        ActionKind::DialFader => Some(command::cut()),
        ActionKind::DialTransitionTime => Some(command::auto()),
        ActionKind::DialDsk => Some(command::dsk_pgm_toggle()),
        ActionKind::DialPinpPosition => Some(command::pinp_pgm_toggle()),
        ActionKind::DialSplitPosition => Some(command::split_toggle()),
        ActionKind::DialRoiZoom | ActionKind::DialRoiPosition => {
            let next = if state.roi_mode == Some(OnOff::On) {
                OnOff::Off
            } else {
                OnOff::On
            };
            Some(command::roi_mode(next))
        }
        ActionKind::DialAudioLevel => audio_mute_command(settings, None),
        ActionKind::DialCamera => parse_camera(&settings.camera)
            .ok()
            .map(|camera| command::camera_auto_focus(camera, OnOff::On)),
        _ => None,
    };
    match command {
        Some(command) => DialOutcome::Command(command),
        None => DialOutcome::None,
    }
}

/// Handle a touch tap.
pub fn touch(
    kind: ActionKind,
    settings: &ActionSettings,
    _state: &V14kState,
    dial: &mut DialState,
) -> DialOutcome {
    match kind {
        ActionKind::DialFader => DialOutcome::Command(command::auto()),
        ActionKind::DialTransitionTime => {
            dial.alt = (dial.alt + 1) % 4;
            DialOutcome::Refresh
        }
        ActionKind::DialDsk | ActionKind::DialPinpPosition | ActionKind::DialRoiPosition => {
            dial.alt = if dial.alt == 0 { 1 } else { 0 };
            DialOutcome::Refresh
        }
        ActionKind::DialSplitPosition => {
            dial.alt = (dial.alt + 1) % 3;
            DialOutcome::Refresh
        }
        ActionKind::DialRoiZoom => {
            dial.alt = (dial.alt + 1) % 4;
            DialOutcome::Refresh
        }
        ActionKind::DialAudioLevel => match audio_mute_command(settings, Some(true)) {
            Some(command) => DialOutcome::Command(command),
            None => DialOutcome::None,
        },
        ActionKind::DialCamera => parse_camera(&settings.camera)
            .ok()
            .map(|camera| DialOutcome::Command(command::camera_zoom_reset(camera)))
            .unwrap_or(DialOutcome::None),
        _ => DialOutcome::None,
    }
}

/// Title and value shown on the dial display.
pub fn feedback(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &DialState,
) -> (String, String) {
    let value = dial
        .value
        .or_else(|| read_value(kind, settings, state, dial));
    match kind {
        ActionKind::DialFader => (
            "Fader".to_string(),
            value
                .map(|v| v.to_string())
                .unwrap_or_else(|| "-".to_string()),
        ),
        ActionKind::DialTransitionTime => {
            let target = transition_target(settings, dial);
            let tenths = value.unwrap_or(10).max(0);
            (
                format!("Time {}", target.as_str()),
                format!("{}.{}s", tenths / 10, tenths % 10),
            )
        }
        ActionKind::DialDsk => (
            if dial.alt == 0 {
                "DSK Level"
            } else {
                "DSK Gain"
            }
            .to_string(),
            value
                .map(|v| v.to_string())
                .unwrap_or_else(|| "-".to_string()),
        ),
        ActionKind::DialPinpPosition => (
            if dial.alt == 0 { "PinP H" } else { "PinP V" }.to_string(),
            percent(value.unwrap_or(0)),
        ),
        ActionKind::DialSplitPosition => (
            match dial.alt {
                1 => "SPLIT PST",
                2 => "SPLIT Center",
                _ => "SPLIT PGM",
            }
            .to_string(),
            percent(value.unwrap_or(0)),
        ),
        ActionKind::DialRoiZoom => {
            let roi = Roi::new(dial.alt + 1).unwrap_or(Roi::ROI1);
            (
                format!("{roi} Zoom"),
                format!("{:.1}%", value.unwrap_or(1000) as f32 / 10.0),
            )
        }
        ActionKind::DialRoiPosition => {
            let roi = parse_roi(&settings.roi).unwrap_or(Roi::ROI1);
            (
                format!("{roi} {}", if dial.alt == 0 { "H" } else { "V" }),
                percent(value.unwrap_or(0)),
            )
        }
        ActionKind::DialAudioLevel => (
            audio_label(settings),
            match value {
                Some(level) if level <= -801 => "-INF".to_string(),
                Some(level) => format!("{:.1}dB", level as f32 / 10.0),
                None => "-".to_string(),
            },
        ),
        ActionKind::DialCamera => (
            format!("{} Speed", settings.camera),
            value.unwrap_or(12).to_string(),
        ),
        _ => ("Roland V-1-4K".to_string(), String::new()),
    }
}

fn percent(value: i32) -> String {
    let sign = if value > 0 { "+" } else { "" };
    format!("{sign}{:.1}%", value as f32 / 10.0)
}

fn audio_label(settings: &ActionSettings) -> String {
    if settings.op == "output" {
        format!("Audio {}", settings.bus)
    } else {
        format!("Audio {}", settings.input)
    }
}

fn transition_target(settings: &ActionSettings, dial: &DialState) -> TransitionTarget {
    if dial.alt == 0 {
        TransitionTarget::parse(&settings.target).unwrap_or(TransitionTarget::Mix)
    } else {
        TransitionTarget::ALL[usize::from(dial.alt % 4)]
    }
}

fn step_size(kind: ActionKind, pressed: bool) -> i64 {
    let coarse = if pressed { 10 } else { 1 };
    match kind {
        ActionKind::DialFader => 16 * coarse,
        ActionKind::DialTransitionTime => coarse,
        ActionKind::DialRoiZoom => 10 * coarse,
        _ => coarse,
    }
}

fn default_value(kind: ActionKind) -> i32 {
    match kind {
        ActionKind::DialTransitionTime => 10,
        ActionKind::DialDsk => 128,
        ActionKind::DialRoiZoom => 1000,
        ActionKind::DialAudioLevel => 0,
        ActionKind::DialCamera => 12,
        _ => 0,
    }
}

fn clamp(value: i32, kind: ActionKind) -> i32 {
    let (min, max) = match kind {
        ActionKind::DialFader => (0, VideoFaderLevel::MAX as i32),
        ActionKind::DialTransitionTime => (0, TransitionTime::MAX as i32),
        ActionKind::DialDsk => (0, 255),
        ActionKind::DialPinpPosition => (-500, 500),
        ActionKind::DialSplitPosition => (-500, 500),
        ActionKind::DialRoiZoom => (RoiZoom::MIN as i32, RoiZoom::MAX as i32),
        ActionKind::DialRoiPosition => (-1920, 1920),
        ActionKind::DialAudioLevel => (
            AudioLevel::NEG_INF.as_i16() as i32,
            AudioLevel::MAX_TENTHS as i32,
        ),
        ActionKind::DialCamera => (1, 24),
        _ => (0, 4095),
    };
    value.clamp(min, max)
}

fn read_value(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &DialState,
) -> Option<i32> {
    match kind {
        ActionKind::DialFader => state.video_fader.map(i32::from),
        ActionKind::DialTransitionTime => {
            let target = transition_target(settings, dial);
            state.transition_time[usize::from(target.index())].map(i32::from)
        }
        ActionKind::DialDsk => {
            if dial.alt == 0 {
                state.dsk_level.map(i32::from)
            } else {
                state.dsk_gain.map(i32::from)
            }
        }
        ActionKind::DialPinpPosition => state.pinp_position.map(|position| {
            if dial.alt == 0 {
                i32::from(position.h)
            } else {
                i32::from(position.v)
            }
        }),
        ActionKind::DialSplitPosition => state.split_position.map(|position| match dial.alt {
            1 => i32::from(position.pst),
            2 => i32::from(position.center),
            _ => i32::from(position.pgm),
        }),
        ActionKind::DialRoiZoom => {
            let roi = Roi::new(dial.alt + 1).unwrap_or(Roi::ROI1);
            state.roi_zoom[usize::from(roi.index())].map(|zoom| i32::from(zoom.as_u16()))
        }
        ActionKind::DialRoiPosition => {
            let roi = parse_roi(&settings.roi).unwrap_or(Roi::ROI1);
            state.roi_position[usize::from(roi.index())].map(|position| {
                if dial.alt == 0 {
                    i32::from(position.h)
                } else {
                    i32::from(position.v)
                }
            })
        }
        ActionKind::DialAudioLevel => {
            if settings.op == "output" {
                parse_audio_bus(&settings.bus)
                    .ok()
                    .and_then(|bus| state.audio_output_level[usize::from(bus.index())])
                    .map(|level| i32::from(level.as_i16()))
            } else {
                parse_audio_input(&settings.input)
                    .ok()
                    .and_then(|input| state.audio_input_level[usize::from(input.index())])
                    .map(|level| i32::from(level.as_i16()))
            }
        }
        _ => None,
    }
}

fn build_value_command(
    kind: ActionKind,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &DialState,
    value: i32,
) -> Option<V14kCommand> {
    match kind {
        ActionKind::DialFader => VideoFaderLevel::new(value as u16)
            .ok()
            .map(command::video_fader),
        ActionKind::DialTransitionTime => {
            let target = transition_target(settings, dial);
            TransitionTime::new(value as u8)
                .ok()
                .map(|time| command::transition_time(target, time))
        }
        ActionKind::DialDsk => {
            let level = DskLevel::new(value as u8);
            Some(if dial.alt == 0 {
                command::dsk_level(level)
            } else {
                command::dsk_gain(level)
            })
        }
        ActionKind::DialPinpPosition => {
            let current = state.pinp_position.unwrap_or(PinpPosition { h: 0, v: 0 });
            let position = if dial.alt == 0 {
                PinpPosition::new(value as i16, current.v)
            } else {
                PinpPosition::new(current.h, value as i16)
            };
            position.ok().map(command::pinp_position)
        }
        ActionKind::DialSplitPosition => {
            let current = state.split_position.unwrap_or(SplitPosition {
                pgm: 0,
                pst: 0,
                center: 0,
            });
            let position = match dial.alt {
                1 => SplitPosition::new(current.pgm, value as i16, current.center),
                2 => SplitPosition::new(current.pgm, current.pst, value as i16),
                _ => SplitPosition::new(value as i16, current.pst, current.center),
            };
            position.ok().map(command::split_position)
        }
        ActionKind::DialRoiZoom => {
            let roi = Roi::new(dial.alt + 1).unwrap_or(Roi::ROI1);
            RoiZoom::new(value as u16)
                .ok()
                .map(|zoom| command::roi_zoom(roi, zoom))
        }
        ActionKind::DialRoiPosition => {
            let roi = parse_roi(&settings.roi).unwrap_or(Roi::ROI1);
            let current =
                state.roi_position[usize::from(roi.index())].unwrap_or(RoiPosition { h: 0, v: 0 });
            let position = if dial.alt == 0 {
                RoiPosition::new(value as i16, current.v)
            } else {
                RoiPosition::new(current.h, value as i16)
            };
            position
                .ok()
                .map(|position| command::roi_position(roi, position))
        }
        ActionKind::DialAudioLevel => {
            let level = AudioLevel::from_tenths(value as i16).ok()?;
            if settings.op == "output" {
                let bus = parse_audio_bus(&settings.bus).ok()?;
                Some(command::audio_output_level(bus, level))
            } else {
                let input = parse_audio_input(&settings.input).ok()?;
                Some(command::audio_input_level(input, level))
            }
        }
        ActionKind::DialCamera => {
            let camera = parse_camera(&settings.camera).ok()?;
            let speed = roland_rs::devices::v14k::types::PtSpeed::new(value as u8).ok()?;
            Some(command::camera_pt_speed(camera, speed))
        }
        _ => None,
    }
}

fn audio_mute_command(settings: &ActionSettings, force_on: Option<bool>) -> Option<V14kCommand> {
    if settings.op == "output" {
        let bus = parse_audio_bus(&settings.bus).ok()?;
        Some(match force_on {
            Some(on) => command::audio_output_mute(bus, OnOff::from_bool(on)),
            None => command::audio_output_mute(bus, OnOff::On),
        })
    } else {
        let input = parse_audio_input(&settings.input).ok()?;
        Some(match force_on {
            Some(on) => command::audio_input_solo(input, OnOff::from_bool(on)),
            None => command::audio_input_mute_toggle(input),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(op: &str) -> ActionSettings {
        ActionSettings {
            op: op.to_string(),
            ..ActionSettings::default()
        }
    }

    fn command_text(outcome: DialOutcome) -> String {
        match outcome {
            DialOutcome::Command(command) => command.encode_body(),
            other => panic!("expected command, got {other:?}"),
        }
    }

    #[test]
    fn fader_rotates_in_sixteenths() {
        let state = V14kState::default();
        let mut dial = DialState::default();
        let outcome = rotate(
            ActionKind::DialFader,
            &settings(""),
            &state,
            &mut dial,
            1,
            false,
        );
        assert_eq!(command_text(outcome), "VFL:16;");
        let outcome = rotate(
            ActionKind::DialFader,
            &settings(""),
            &state,
            &mut dial,
            1,
            true,
        );
        assert_eq!(command_text(outcome), "VFL:176;");
        assert_eq!(dial.value, Some(176));
    }

    #[test]
    fn fader_clamps_to_range() {
        let state = V14kState::default();
        let mut dial = DialState {
            value: Some(4090),
            alt: 0,
        };
        let outcome = rotate(
            ActionKind::DialFader,
            &settings(""),
            &state,
            &mut dial,
            5,
            false,
        );
        assert_eq!(command_text(outcome), "VFL:4095;");
        dial.value = Some(5);
        let outcome = rotate(
            ActionKind::DialFader,
            &settings(""),
            &state,
            &mut dial,
            -5,
            false,
        );
        assert_eq!(command_text(outcome), "VFL:0;");
    }

    #[test]
    fn dsk_alt_switches_between_level_and_gain() {
        let state = V14kState::default();
        let mut dial = DialState {
            value: Some(128),
            alt: 1,
        };
        assert_eq!(
            command_text(rotate(
                ActionKind::DialDsk,
                &settings(""),
                &state,
                &mut dial,
                2,
                false
            )),
            "KYG:DSK1,130;"
        );
        dial.alt = 0;
        assert_eq!(
            command_text(rotate(
                ActionKind::DialDsk,
                &settings(""),
                &state,
                &mut dial,
                -2,
                false
            )),
            "KYL:DSK1,128;"
        );
    }

    #[test]
    fn pinp_touch_switches_axis() {
        let state = V14kState::default();
        let mut dial = DialState::default();
        assert_eq!(
            touch(
                ActionKind::DialPinpPosition,
                &settings(""),
                &state,
                &mut dial
            ),
            DialOutcome::Refresh
        );
        assert_eq!(dial.alt, 1);
        assert_eq!(
            command_text(rotate(
                ActionKind::DialPinpPosition,
                &settings(""),
                &state,
                &mut dial,
                10,
                false
            )),
            "PIP:PinP1,0,10;"
        );
    }

    #[test]
    fn audio_level_reaches_neg_inf() {
        let state = V14kState::default();
        let mut dial = DialState {
            value: Some(-800),
            alt: 0,
        };
        let mut settings = settings("input");
        settings.input = "XLR1".to_string();
        assert_eq!(
            command_text(rotate(
                ActionKind::DialAudioLevel,
                &settings,
                &state,
                &mut dial,
                -5,
                false
            )),
            "IAL:XLR1,-INF;"
        );
    }

    #[test]
    fn roi_zoom_uses_touch_selected_slot() {
        let state = V14kState::default();
        let mut dial = DialState {
            value: Some(1000),
            alt: 2,
        };
        assert_eq!(
            command_text(rotate(
                ActionKind::DialRoiZoom,
                &settings(""),
                &state,
                &mut dial,
                1,
                false
            )),
            "ROIZM:ROI3,1010;"
        );
        let (title, value) = feedback(ActionKind::DialRoiZoom, &settings(""), &state, &dial);
        assert_eq!(title, "ROI3 Zoom");
        assert_eq!(value, "101.0%");
    }

    #[test]
    fn encoder_press_sends_expected_commands() {
        let mut dial = DialState::default();
        assert_eq!(
            command_text(press(
                ActionKind::DialFader,
                &settings(""),
                &V14kState::default(),
                &mut dial
            )),
            "CUT;"
        );
        assert_eq!(
            command_text(press(
                ActionKind::DialTransitionTime,
                &settings(""),
                &V14kState::default(),
                &mut dial
            )),
            "ATO;"
        );
        assert_eq!(
            command_text(press(
                ActionKind::DialSplitPosition,
                &settings(""),
                &V14kState::default(),
                &mut dial
            )),
            "SPS:SPLIT1;"
        );
    }

    #[test]
    fn feedback_formats_values() {
        let state = V14kState {
            video_fader: Some(2048),
            ..V14kState::default()
        };
        let (title, value) = feedback(
            ActionKind::DialFader,
            &settings(""),
            &state,
            &DialState::default(),
        );
        assert_eq!(title, "Fader");
        assert_eq!(value, "2048");

        let dial = DialState {
            value: None,
            alt: 1,
        };
        let (title, value) = feedback(ActionKind::DialPinpPosition, &settings(""), &state, &dial);
        assert_eq!(title, "PinP V");
        assert_eq!(value, "0.0%");
    }
}
