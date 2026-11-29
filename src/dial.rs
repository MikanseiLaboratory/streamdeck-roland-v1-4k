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

use crate::actions::{
    parse_audio_bus, parse_audio_input, parse_camera, parse_roi, DIAL_AUDIO_LEVEL, DIAL_CAMERA,
    DIAL_DSK, DIAL_FADER, DIAL_PINP_POSITION, DIAL_ROI_POSITION, DIAL_ROI_ZOOM,
    DIAL_SPLIT_POSITION, DIAL_TRANSITION_TIME,
};
use crate::settings::ActionSettings;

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
    action: &str,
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
        .or_else(|| read_value(action, settings, state, dial))
        .unwrap_or_else(|| default_value(action));
    let step = step_size(action, pressed) * ticks;
    let next = clamp(base + step as i32, action);
    dial.value = Some(next);
    match build_value_command(action, settings, state, dial, next) {
        Some(command) => DialOutcome::Command(command),
        None => DialOutcome::None,
    }
}

/// Handle an encoder press.
pub fn press(
    action: &str,
    settings: &ActionSettings,
    state: &V14kState,
    _dial: &mut DialState,
) -> DialOutcome {
    let command = match action {
        DIAL_FADER => Some(command::cut()),
        DIAL_TRANSITION_TIME => Some(command::auto()),
        DIAL_DSK => Some(command::dsk_pgm_toggle()),
        DIAL_PINP_POSITION => Some(command::pinp_pgm_toggle()),
        DIAL_SPLIT_POSITION => Some(command::split_toggle()),
        DIAL_ROI_ZOOM | DIAL_ROI_POSITION => {
            let next = if state.roi_mode == Some(OnOff::On) {
                OnOff::Off
            } else {
                OnOff::On
            };
            Some(command::roi_mode(next))
        }
        DIAL_AUDIO_LEVEL => audio_mute_command(settings, None),
        DIAL_CAMERA => parse_camera(&settings.camera)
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
    action: &str,
    settings: &ActionSettings,
    _state: &V14kState,
    dial: &mut DialState,
) -> DialOutcome {
    match action {
        DIAL_FADER => DialOutcome::Command(command::auto()),
        DIAL_TRANSITION_TIME => {
            dial.alt = (dial.alt + 1) % 4;
            DialOutcome::Refresh
        }
        DIAL_DSK | DIAL_PINP_POSITION | DIAL_ROI_POSITION => {
            dial.alt = if dial.alt == 0 { 1 } else { 0 };
            DialOutcome::Refresh
        }
        DIAL_SPLIT_POSITION => {
            dial.alt = (dial.alt + 1) % 3;
            DialOutcome::Refresh
        }
        DIAL_ROI_ZOOM => {
            dial.alt = (dial.alt + 1) % 4;
            DialOutcome::Refresh
        }
        DIAL_AUDIO_LEVEL => match audio_mute_command(settings, Some(true)) {
            Some(command) => DialOutcome::Command(command),
            None => DialOutcome::None,
        },
        DIAL_CAMERA => parse_camera(&settings.camera)
            .ok()
            .map(|camera| DialOutcome::Command(command::camera_zoom_reset(camera)))
            .unwrap_or(DialOutcome::None),
        _ => DialOutcome::None,
    }
}

/// Title and value shown on the dial display.
pub fn feedback(
    action: &str,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &DialState,
) -> (String, String) {
    let value = dial
        .value
        .or_else(|| read_value(action, settings, state, dial));
    match action {
        DIAL_FADER => (
            "Fader".to_string(),
            value
                .map(|v| v.to_string())
                .unwrap_or_else(|| "-".to_string()),
        ),
        DIAL_TRANSITION_TIME => {
            let target = transition_target(settings, dial);
            let tenths = value.unwrap_or(10).max(0);
            (
                format!("Time {}", target.as_str()),
                format!("{}.{}s", tenths / 10, tenths % 10),
            )
        }
        DIAL_DSK => (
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
        DIAL_PINP_POSITION => (
            if dial.alt == 0 { "PinP H" } else { "PinP V" }.to_string(),
            percent(value.unwrap_or(0)),
        ),
        DIAL_SPLIT_POSITION => (
            match dial.alt {
                1 => "SPLIT PST",
                2 => "SPLIT Center",
                _ => "SPLIT PGM",
            }
            .to_string(),
            percent(value.unwrap_or(0)),
        ),
        DIAL_ROI_ZOOM => {
            let roi = Roi::new(dial.alt + 1).unwrap_or(Roi::ROI1);
            (
                format!("{roi} Zoom"),
                format!("{:.1}%", value.unwrap_or(1000) as f32 / 10.0),
            )
        }
        DIAL_ROI_POSITION => {
            let roi = parse_roi(&settings.roi).unwrap_or(Roi::ROI1);
            (
                format!("{roi} {}", if dial.alt == 0 { "H" } else { "V" }),
                percent(value.unwrap_or(0)),
            )
        }
        DIAL_AUDIO_LEVEL => (
            audio_label(settings),
            match value {
                Some(level) if level <= -801 => "-INF".to_string(),
                Some(level) => format!("{:.1}dB", level as f32 / 10.0),
                None => "-".to_string(),
            },
        ),
        DIAL_CAMERA => (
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

fn step_size(action: &str, pressed: bool) -> i64 {
    let coarse = if pressed { 10 } else { 1 };
    match action {
        DIAL_FADER => 16 * coarse,
        DIAL_TRANSITION_TIME => coarse,
        DIAL_ROI_ZOOM => 10 * coarse,
        _ => coarse,
    }
}

fn default_value(action: &str) -> i32 {
    match action {
        DIAL_TRANSITION_TIME => 10,
        DIAL_DSK => 128,
        DIAL_ROI_ZOOM => 1000,
        DIAL_AUDIO_LEVEL => 0,
        DIAL_CAMERA => 12,
        _ => 0,
    }
}

fn clamp(value: i32, action: &str) -> i32 {
    let (min, max) = match action {
        DIAL_FADER => (0, VideoFaderLevel::MAX as i32),
        DIAL_TRANSITION_TIME => (0, TransitionTime::MAX as i32),
        DIAL_DSK => (0, 255),
        DIAL_PINP_POSITION => (-500, 500),
        DIAL_SPLIT_POSITION => (-500, 500),
        DIAL_ROI_ZOOM => (RoiZoom::MIN as i32, RoiZoom::MAX as i32),
        DIAL_ROI_POSITION => (-1920, 1920),
        DIAL_AUDIO_LEVEL => (
            AudioLevel::NEG_INF.as_i16() as i32,
            AudioLevel::MAX_TENTHS as i32,
        ),
        DIAL_CAMERA => (1, 24),
        _ => (0, 4095),
    };
    value.clamp(min, max)
}

fn read_value(
    action: &str,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &DialState,
) -> Option<i32> {
    match action {
        DIAL_FADER => state.video_fader.map(i32::from),
        DIAL_TRANSITION_TIME => {
            let target = transition_target(settings, dial);
            state.transition_time[usize::from(target.index())].map(i32::from)
        }
        DIAL_DSK => {
            if dial.alt == 0 {
                state.dsk_level.map(i32::from)
            } else {
                state.dsk_gain.map(i32::from)
            }
        }
        DIAL_PINP_POSITION => state.pinp_position.map(|position| {
            if dial.alt == 0 {
                i32::from(position.h)
            } else {
                i32::from(position.v)
            }
        }),
        DIAL_SPLIT_POSITION => state.split_position.map(|position| match dial.alt {
            1 => i32::from(position.pst),
            2 => i32::from(position.center),
            _ => i32::from(position.pgm),
        }),
        DIAL_ROI_ZOOM => {
            let roi = Roi::new(dial.alt + 1).unwrap_or(Roi::ROI1);
            state.roi_zoom[usize::from(roi.index())].map(|zoom| i32::from(zoom.as_u16()))
        }
        DIAL_ROI_POSITION => {
            let roi = parse_roi(&settings.roi).unwrap_or(Roi::ROI1);
            state.roi_position[usize::from(roi.index())].map(|position| {
                if dial.alt == 0 {
                    i32::from(position.h)
                } else {
                    i32::from(position.v)
                }
            })
        }
        DIAL_AUDIO_LEVEL => {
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
    action: &str,
    settings: &ActionSettings,
    state: &V14kState,
    dial: &DialState,
    value: i32,
) -> Option<V14kCommand> {
    match action {
        DIAL_FADER => VideoFaderLevel::new(value as u16)
            .ok()
            .map(command::video_fader),
        DIAL_TRANSITION_TIME => {
            let target = transition_target(settings, dial);
            TransitionTime::new(value as u8)
                .ok()
                .map(|time| command::transition_time(target, time))
        }
        DIAL_DSK => {
            let level = DskLevel::new(value as u8);
            Some(if dial.alt == 0 {
                command::dsk_level(level)
            } else {
                command::dsk_gain(level)
            })
        }
        DIAL_PINP_POSITION => {
            let current = state.pinp_position.unwrap_or(PinpPosition { h: 0, v: 0 });
            let position = if dial.alt == 0 {
                PinpPosition::new(value as i16, current.v)
            } else {
                PinpPosition::new(current.h, value as i16)
            };
            position.ok().map(command::pinp_position)
        }
        DIAL_SPLIT_POSITION => {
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
        DIAL_ROI_ZOOM => {
            let roi = Roi::new(dial.alt + 1).unwrap_or(Roi::ROI1);
            RoiZoom::new(value as u16)
                .ok()
                .map(|zoom| command::roi_zoom(roi, zoom))
        }
        DIAL_ROI_POSITION => {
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
        DIAL_AUDIO_LEVEL => {
            let level = AudioLevel::from_tenths(value as i16).ok()?;
            if settings.op == "output" {
                let bus = parse_audio_bus(&settings.bus).ok()?;
                Some(command::audio_output_level(bus, level))
            } else {
                let input = parse_audio_input(&settings.input).ok()?;
                Some(command::audio_input_level(input, level))
            }
        }
        DIAL_CAMERA => {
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
        let outcome = rotate(DIAL_FADER, &settings(""), &state, &mut dial, 1, false);
        assert_eq!(command_text(outcome), "VFL:16;");
        let outcome = rotate(DIAL_FADER, &settings(""), &state, &mut dial, 1, true);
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
        let outcome = rotate(DIAL_FADER, &settings(""), &state, &mut dial, 5, false);
        assert_eq!(command_text(outcome), "VFL:4095;");
        dial.value = Some(5);
        let outcome = rotate(DIAL_FADER, &settings(""), &state, &mut dial, -5, false);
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
            command_text(rotate(DIAL_DSK, &settings(""), &state, &mut dial, 2, false)),
            "KYG:DSK1,130;"
        );
        dial.alt = 0;
        assert_eq!(
            command_text(rotate(
                DIAL_DSK,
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
            touch(DIAL_PINP_POSITION, &settings(""), &state, &mut dial),
            DialOutcome::Refresh
        );
        assert_eq!(dial.alt, 1);
        assert_eq!(
            command_text(rotate(
                DIAL_PINP_POSITION,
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
                DIAL_AUDIO_LEVEL,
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
                DIAL_ROI_ZOOM,
                &settings(""),
                &state,
                &mut dial,
                1,
                false
            )),
            "ROIZM:ROI3,1010;"
        );
        let (title, value) = feedback(DIAL_ROI_ZOOM, &settings(""), &state, &dial);
        assert_eq!(title, "ROI3 Zoom");
        assert_eq!(value, "101.0%");
    }

    #[test]
    fn encoder_press_sends_expected_commands() {
        let mut dial = DialState::default();
        assert_eq!(
            command_text(press(
                DIAL_FADER,
                &settings(""),
                &V14kState::default(),
                &mut dial
            )),
            "CUT;"
        );
        assert_eq!(
            command_text(press(
                DIAL_TRANSITION_TIME,
                &settings(""),
                &V14kState::default(),
                &mut dial
            )),
            "ATO;"
        );
        assert_eq!(
            command_text(press(
                DIAL_SPLIT_POSITION,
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
        let (title, value) = feedback(DIAL_FADER, &settings(""), &state, &DialState::default());
        assert_eq!(title, "Fader");
        assert_eq!(value, "2048");

        let dial = DialState {
            value: None,
            alt: 1,
        };
        let (title, value) = feedback(DIAL_PINP_POSITION, &settings(""), &state, &dial);
        assert_eq!(title, "PinP V");
        assert_eq!(value, "0.0%");
    }
}
