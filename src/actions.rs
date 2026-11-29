//! Action UUIDs and key-press → command mapping.

use roland_rs::devices::v14k::command::{self, V14kCommand};
use roland_rs::devices::v14k::types::{
    AudioBus, AudioBusAssign, AudioDelay, AudioInput, AudioLevel, AudioPort, Camera, CameraPreset,
    DskLevel, FocusDirection, InputAssign, InputChannel, InputScan, MemorySlot, OnOff,
    OutputAssign, OutputPort, Pan, PtSpeed, Roi, Source, StillDelete, StillSource, StillTarget,
    TestPattern, TestTone, Tilt, TransitionKind, TransitionTarget, TransitionTime, ZoomDirection,
};

use crate::settings::ActionSettings;

/// PGM/A source select.
pub const SELECT_PGM: &str = "com.flowingspdg.roland.v14k.select.pgm";
/// PST/B source select.
pub const SELECT_PST: &str = "com.flowingspdg.roland.v14k.select.pst";
/// CUT.
pub const CUT: &str = "com.flowingspdg.roland.v14k.cut";
/// AUTO.
pub const AUTO: &str = "com.flowingspdg.roland.v14k.auto";
/// Output fade.
pub const FTB: &str = "com.flowingspdg.roland.v14k.ftb";
/// Transition kind and time.
pub const TRANSITION: &str = "com.flowingspdg.roland.v14k.transition";
/// PinP.
pub const PINP: &str = "com.flowingspdg.roland.v14k.pinp";
/// DSK.
pub const DSK: &str = "com.flowingspdg.roland.v14k.dsk";
/// SPLIT.
pub const SPLIT: &str = "com.flowingspdg.roland.v14k.split";
/// ROI mode.
pub const ROI_MODE: &str = "com.flowingspdg.roland.v14k.roi.mode";
/// Input assignment.
pub const INPUT_ASSIGN: &str = "com.flowingspdg.roland.v14k.input.assign";
/// Output assignment.
pub const OUTPUT_ASSIGN: &str = "com.flowingspdg.roland.v14k.output.assign";
/// Audio input.
pub const AUDIO_INPUT: &str = "com.flowingspdg.roland.v14k.audio.input";
/// Audio output.
pub const AUDIO_OUTPUT: &str = "com.flowingspdg.roland.v14k.audio.output";
/// Auto mixing.
pub const AUTO_MIXING: &str = "com.flowingspdg.roland.v14k.auto.mixing";
/// Auto switching.
pub const AUTO_SWITCHING: &str = "com.flowingspdg.roland.v14k.auto.switching";
/// Scene memory recall.
pub const MEMORY: &str = "com.flowingspdg.roland.v14k.memory";
/// Still capture.
pub const STILL_CAPTURE: &str = "com.flowingspdg.roland.v14k.still.capture";
/// Still delete.
pub const STILL_DELETE: &str = "com.flowingspdg.roland.v14k.still.delete";
/// PTZ camera.
pub const CAMERA: &str = "com.flowingspdg.roland.v14k.camera";
/// Test pattern / tone / HDCP.
pub const SYSTEM: &str = "com.flowingspdg.roland.v14k.system";
/// Raw command escape hatch.
pub const CUSTOM: &str = "com.flowingspdg.roland.v14k.custom";

/// Encoder: video fader.
pub const DIAL_FADER: &str = "com.flowingspdg.roland.v14k.dial.fader";
/// Encoder: transition time.
pub const DIAL_TRANSITION_TIME: &str = "com.flowingspdg.roland.v14k.dial.transition.time";
/// Encoder: DSK level / gain.
pub const DIAL_DSK: &str = "com.flowingspdg.roland.v14k.dial.dsk";
/// Encoder: PinP position.
pub const DIAL_PINP_POSITION: &str = "com.flowingspdg.roland.v14k.dial.pinp.position";
/// Encoder: SPLIT position.
pub const DIAL_SPLIT_POSITION: &str = "com.flowingspdg.roland.v14k.dial.split.position";
/// Encoder: ROI zoom.
pub const DIAL_ROI_ZOOM: &str = "com.flowingspdg.roland.v14k.dial.roi.zoom";
/// Encoder: ROI position.
pub const DIAL_ROI_POSITION: &str = "com.flowingspdg.roland.v14k.dial.roi.position";
/// Encoder: audio level.
pub const DIAL_AUDIO_LEVEL: &str = "com.flowingspdg.roland.v14k.dial.audio.level";
/// Encoder: camera pan/tilt speed.
pub const DIAL_CAMERA: &str = "com.flowingspdg.roland.v14k.dial.camera";

/// Encoder action UUIDs (rendered on Stream Deck +).
pub const ENCODER_ACTIONS: &[&str] = &[
    DIAL_FADER,
    DIAL_TRANSITION_TIME,
    DIAL_DSK,
    DIAL_PINP_POSITION,
    DIAL_SPLIT_POSITION,
    DIAL_ROI_ZOOM,
    DIAL_ROI_POSITION,
    DIAL_AUDIO_LEVEL,
    DIAL_CAMERA,
];

/// `true` when the action is an encoder (dial) action.
pub fn is_encoder_action(action: &str) -> bool {
    ENCODER_ACTIONS.contains(&action)
}

/// A key-press gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    Down,
    Up,
}

/// Commands produced by one user gesture.
#[derive(Debug, Clone)]
pub struct Job {
    pub commands: Vec<V14kCommand>,
    /// Delay after the last command, for multi-step operations.
    pub settle_ms: u64,
}

impl Job {
    fn one(command: V14kCommand) -> Self {
        Self {
            commands: vec![command],
            settle_ms: 0,
        }
    }

    fn sequence(commands: Vec<V14kCommand>, settle_ms: u64) -> Self {
        Self {
            commands,
            settle_ms,
        }
    }
}

/// Build the command(s) for a key press.
pub fn build_job(
    action: &str,
    settings: &ActionSettings,
    gesture: Gesture,
) -> Result<Option<Job>, String> {
    let on = OnOff::from_bool(settings.state);
    match action {
        SELECT_PGM if gesture == Gesture::Down => Ok(Some(Job::one(command::pgm(parse_source(
            &settings.source,
        )?)))),
        SELECT_PST if gesture == Gesture::Down => Ok(Some(Job::one(command::pst(parse_source(
            &settings.source,
        )?)))),
        CUT if gesture == Gesture::Down => Ok(Some(Job::one(match settings.source.as_str() {
            "" => command::cut(),
            source => command::cut_to(parse_source(source)?),
        }))),
        AUTO if gesture == Gesture::Down => Ok(Some(Job::one(build_auto(settings)?))),
        FTB if gesture == Gesture::Down => Ok(Some(Job::one(match settings.op.as_str() {
            "set" => command::output_fade(on),
            _ => command::output_fade_toggle(),
        }))),
        TRANSITION if gesture == Gesture::Down => Ok(Some(Job::one(build_transition(settings)?))),
        PINP if gesture == Gesture::Down => Ok(Some(Job::one(match settings.op.as_str() {
            "pgm_set" => command::pinp_pgm(on),
            "pvw_toggle" => command::pinp_pvw_toggle(),
            "pvw_set" => command::pinp_pvw(on),
            _ => command::pinp_pgm_toggle(),
        }))),
        DSK if gesture == Gesture::Down => Ok(Some(Job::one(build_dsk(settings)?))),
        SPLIT if gesture == Gesture::Down => Ok(Some(Job::one(match settings.op.as_str() {
            "set" => command::split(on),
            _ => command::split_toggle(),
        }))),
        ROI_MODE if gesture == Gesture::Down => Ok(Some(Job::one(match settings.op.as_str() {
            "off" => command::roi_mode(OnOff::Off),
            _ => command::roi_mode(OnOff::On),
        }))),
        INPUT_ASSIGN if gesture == Gesture::Down => Ok(Some(Job::one(command::input_assign(
            parse_input_channel(&settings.input)?,
            parse_input_assign(&settings.assign)?,
        )))),
        OUTPUT_ASSIGN if gesture == Gesture::Down => Ok(Some(Job::one(command::output_assign(
            parse_output_port(&settings.output)?,
            parse_output_assign(&settings.assign)?,
        )))),
        AUDIO_INPUT if gesture == Gesture::Down => Ok(Some(Job::one(build_audio_input(settings)?))),
        AUDIO_OUTPUT if gesture == Gesture::Down => {
            Ok(Some(Job::one(build_audio_output(settings)?)))
        }
        AUTO_MIXING if gesture == Gesture::Down => Ok(Some(Job::one(match settings.op.as_str() {
            "set" => command::auto_mixing(on),
            _ => command::auto_mixing_toggle(),
        }))),
        AUTO_SWITCHING if gesture == Gesture::Down => {
            Ok(Some(Job::one(match settings.op.as_str() {
                "set" => command::auto_switching(on),
                "scan" => command::input_scan(
                    InputScan::parse(&settings.scan)
                        .map_err(|_| format!("unknown scan order {}", settings.scan))?,
                ),
                _ => command::auto_switching_toggle(),
            })))
        }
        MEMORY if gesture == Gesture::Down => Ok(Some(Job::one(command::load_memory(
            parse_memory_slot(&settings.slot)?,
        )))),
        STILL_CAPTURE if gesture == Gesture::Down => {
            let sequence = command::capture_still(
                parse_still_source(&settings.still_source)?,
                parse_still_target(&settings.still_target)?,
            );
            Ok(Some(Job::sequence(
                sequence.to_vec(),
                roland_rs::devices::v14k::CAPTURE_SETTLE_MS,
            )))
        }
        STILL_DELETE if gesture == Gesture::Down => {
            let sequence = command::delete_still(parse_still_delete(&settings.still_target)?);
            Ok(Some(Job::sequence(
                sequence.to_vec(),
                roland_rs::devices::v14k::CAPTURE_SETTLE_MS,
            )))
        }
        CAMERA => build_camera(settings, gesture),
        SYSTEM if gesture == Gesture::Down => Ok(Some(Job::one(build_system(settings)?))),
        CUSTOM if gesture == Gesture::Down => {
            let text = settings.custom.trim();
            if text.is_empty() {
                return Err("custom command is empty".to_string());
            }
            let text = text.trim_end_matches(';');
            Ok(Some(Job::one(raw_command(text))))
        }
        _ if gesture == Gesture::Up => Ok(None),
        _ => Err(format!("unknown action {action}")),
    }
}

/// Build a command from free text; the protocol appends the semicolon.
pub fn raw_command(text: &str) -> V14kCommand {
    let mut line = String::with_capacity(text.len() + 1);
    line.push_str(text.trim_end_matches(';'));
    line.push(';');
    V14kCommand::Plain(line)
}

fn build_auto(settings: &ActionSettings) -> Result<V14kCommand, String> {
    match settings.op.as_str() {
        "source" => Ok(command::auto_to(parse_source(&settings.source)?)),
        "source_timed" => Ok(command::auto_to_timed(
            parse_source(&settings.source)?,
            parse_transition_time(&settings.time)?,
        )),
        _ => Ok(command::auto()),
    }
}

fn build_transition(settings: &ActionSettings) -> Result<V14kCommand, String> {
    match settings.op.as_str() {
        "wipe" => Ok(command::transition_kind(TransitionKind::Wipe)),
        "time" => Ok(command::transition_time(
            parse_target(&settings.target)?,
            parse_transition_time(&settings.time)?,
        )),
        _ => Ok(command::transition_kind(TransitionKind::Mix)),
    }
}

fn build_dsk(settings: &ActionSettings) -> Result<V14kCommand, String> {
    let on = OnOff::from_bool(settings.state);
    Ok(match settings.op.as_str() {
        "pgm_set" => command::dsk_pgm(on),
        "pvw_toggle" => command::dsk_pvw_toggle(),
        "pvw_set" => command::dsk_pvw(on),
        "source" => command::dsk_source(parse_source(&settings.source)?),
        "level" => command::dsk_level(DskLevel::new(parse_u8(&settings.level, "level", 255)?)),
        "gain" => command::dsk_gain(DskLevel::new(parse_u8(&settings.gain, "gain", 255)?)),
        _ => command::dsk_pgm_toggle(),
    })
}

fn build_audio_input(settings: &ActionSettings) -> Result<V14kCommand, String> {
    let input = parse_audio_input(&settings.input)?;
    let on = OnOff::from_bool(settings.state);
    Ok(match settings.op.as_str() {
        "level" => command::audio_input_level(input, parse_level(&settings.level)?),
        "mute_toggle" => command::audio_input_mute_toggle(input),
        "mute_set" => command::audio_input_mute(input, on),
        "solo_toggle" => command::audio_input_solo_toggle(input),
        "solo_set" => command::audio_input_solo(input, on),
        "hpf_set" => command::audio_input_hpf(input, on),
        "gate_set" => command::audio_input_gate(input, on),
        "delay" => {
            let tenths = parse_u16(&settings.delay, "delay", AudioDelay::MAX)?;
            let delay = AudioDelay::new(tenths).map_err(|_| "delay out of range".to_string())?;
            command::audio_input_delay(input, delay)
        }
        other => return Err(format!("unknown audio input operation {other}")),
    })
}

fn build_audio_output(settings: &ActionSettings) -> Result<V14kCommand, String> {
    let bus = parse_audio_bus(&settings.bus)?;
    Ok(match settings.op.as_str() {
        "level" => command::audio_output_level(bus, parse_level(&settings.level)?),
        "mute_set" => command::audio_output_mute(bus, OnOff::from_bool(settings.state)),
        "assign" => command::audio_output_assign(
            parse_audio_port(&settings.output)?,
            AudioBusAssign::parse(&settings.assign)
                .map_err(|_| format!("unknown audio bus assignment {}", settings.assign))?,
        ),
        other => return Err(format!("unknown audio output operation {other}")),
    })
}

fn build_camera(settings: &ActionSettings, gesture: Gesture) -> Result<Option<Job>, String> {
    let camera = parse_camera(&settings.camera)?;
    let job = match (settings.op.as_str(), gesture) {
        ("pan_tilt", Gesture::Down) => command::camera_pan_tilt(
            camera,
            Pan::parse(&settings.pan)
                .map_err(|_| format!("unknown pan direction {}", settings.pan))?,
            Tilt::parse(&settings.tilt)
                .map_err(|_| format!("unknown tilt direction {}", settings.tilt))?,
        ),
        ("pan_tilt", Gesture::Up) => command::camera_pan_tilt(camera, Pan::Stop, Tilt::Stop),
        ("zoom", Gesture::Down) => command::camera_zoom(
            camera,
            ZoomDirection::parse(&settings.zoom)
                .map_err(|_| format!("unknown zoom direction {}", settings.zoom))?,
        ),
        ("zoom", Gesture::Up) => command::camera_zoom(camera, ZoomDirection::Stop),
        ("zoom_reset", Gesture::Down) => command::camera_zoom_reset(camera),
        ("focus", Gesture::Down) => command::camera_focus(
            camera,
            FocusDirection::parse(&settings.focus)
                .map_err(|_| format!("unknown focus direction {}", settings.focus))?,
        ),
        ("focus", Gesture::Up) => command::camera_focus(camera, FocusDirection::Stop),
        ("preset", Gesture::Down) => {
            command::camera_preset(camera, parse_camera_preset(&settings.preset)?)
        }
        ("af_set", Gesture::Down) => {
            command::camera_auto_focus(camera, OnOff::from_bool(settings.state))
        }
        ("ae_set", Gesture::Down) => {
            command::camera_auto_exposure(camera, OnOff::from_bool(settings.state))
        }
        ("speed", Gesture::Down) => {
            command::camera_pt_speed(camera, parse_pt_speed(&settings.speed)?)
        }
        (_, Gesture::Up) => return Ok(None),
        (other, _) => return Err(format!("unknown camera operation {other}")),
    };
    Ok(Some(Job::one(job)))
}

fn build_system(settings: &ActionSettings) -> Result<V14kCommand, String> {
    Ok(match settings.op.as_str() {
        "tone" => command::test_tone(
            TestTone::parse(&settings.tone)
                .map_err(|_| format!("unknown test tone {}", settings.tone))?,
        ),
        "hdcp_set" => command::hdcp(OnOff::from_bool(settings.state)),
        _ => command::test_pattern(
            TestPattern::parse(&settings.pattern)
                .map_err(|_| format!("unknown test pattern {}", settings.pattern))?,
        ),
    })
}

// ---------------------------------------------------------------------------
// Setting parsers
// ---------------------------------------------------------------------------

fn parse_source(token: &str) -> Result<Source, String> {
    Source::parse(token).map_err(|_| format!("unknown source {token}"))
}

fn parse_input_channel(token: &str) -> Result<InputChannel, String> {
    let number = token
        .strip_prefix("INPUT")
        .and_then(|n| n.parse::<u8>().ok())
        .ok_or_else(|| format!("unknown input channel {token}"))?;
    InputChannel::new(number).map_err(|_| format!("input channel out of range {token}"))
}

fn parse_input_assign(token: &str) -> Result<InputAssign, String> {
    InputAssign::parse(token).map_err(|_| format!("unknown input assignment {token}"))
}

fn parse_output_port(token: &str) -> Result<OutputPort, String> {
    OutputPort::parse(token).map_err(|_| format!("unknown output port {token}"))
}

fn parse_output_assign(token: &str) -> Result<OutputAssign, String> {
    OutputAssign::parse(token).map_err(|_| format!("unknown output assignment {token}"))
}

/// Parse an audio input token.
pub fn parse_audio_input(token: &str) -> Result<AudioInput, String> {
    AudioInput::parse(token).map_err(|_| format!("unknown audio input {token}"))
}

/// Parse an audio bus token.
pub fn parse_audio_bus(token: &str) -> Result<AudioBus, String> {
    AudioBus::parse(token).map_err(|_| format!("unknown audio bus {token}"))
}

fn parse_audio_port(token: &str) -> Result<AudioPort, String> {
    AudioPort::parse(token).map_err(|_| format!("unknown audio port {token}"))
}

fn parse_target(token: &str) -> Result<TransitionTarget, String> {
    TransitionTarget::parse(token).map_err(|_| format!("unknown transition target {token}"))
}

fn parse_transition_time(token: &str) -> Result<TransitionTime, String> {
    let tenths = parse_u8(token, "time", TransitionTime::MAX)?;
    TransitionTime::new(tenths).map_err(|_| format!("transition time out of range {tenths}"))
}

fn parse_level(token: &str) -> Result<AudioLevel, String> {
    AudioLevel::parse(token).map_err(|_| format!("audio level out of range {token}"))
}

fn parse_memory_slot(token: &str) -> Result<MemorySlot, String> {
    let slot = parse_u8(token, "memory", 8)?;
    MemorySlot::new(slot).map_err(|_| format!("memory slot out of range {slot}"))
}

fn parse_still_source(token: &str) -> Result<StillSource, String> {
    match token {
        "HDMI1" => Ok(StillSource::Hdmi1),
        "HDMI2" => Ok(StillSource::Hdmi2),
        "HDMI3" => Ok(StillSource::Hdmi3),
        "HDMI4" => Ok(StillSource::Hdmi4),
        "HDMI5" => Ok(StillSource::Hdmi5),
        other => Err(format!("unknown still source {other}")),
    }
}

fn parse_still_target(token: &str) -> Result<StillTarget, String> {
    match token {
        "STILL2" => Ok(StillTarget::Still2),
        "STILL1" => Ok(StillTarget::Still1),
        other => Err(format!("unknown still target {other}")),
    }
}

fn parse_still_delete(token: &str) -> Result<StillDelete, String> {
    match token {
        "ALL" => Ok(StillDelete::All),
        "STILL2" => Ok(StillDelete::Still2),
        "STILL1" => Ok(StillDelete::Still1),
        other => Err(format!("unknown still delete target {other}")),
    }
}

/// Parse a camera token.
pub fn parse_camera(token: &str) -> Result<Camera, String> {
    Camera::parse(token).map_err(|_| format!("unknown camera {token}"))
}

fn parse_camera_preset(token: &str) -> Result<CameraPreset, String> {
    let number = token
        .strip_prefix("PRESET")
        .unwrap_or(token)
        .parse::<u8>()
        .map_err(|_| format!("camera preset must be a number: {token}"))?;
    CameraPreset::new(number).map_err(|_| format!("camera preset must be 1-100: {token}"))
}

/// Parse an unsigned number below `max`.
pub fn parse_u8(token: &str, what: &str, max: u8) -> Result<u8, String> {
    let value: u8 = token
        .trim()
        .parse()
        .map_err(|_| format!("{what} must be a number"))?;
    if value > max {
        return Err(format!("{what} must be 0-{max}"));
    }
    Ok(value)
}

/// Parse an unsigned number below `max`.
pub fn parse_u16(token: &str, what: &str, max: u16) -> Result<u16, String> {
    let value: u16 = token
        .trim()
        .parse()
        .map_err(|_| format!("{what} must be a number"))?;
    if value > max {
        return Err(format!("{what} must be 0-{max}"));
    }
    Ok(value)
}

/// Validate an ROI index.
pub fn parse_roi(token: &str) -> Result<Roi, String> {
    Roi::parse(token).map_err(|_| format!("unknown ROI {token}"))
}

/// Validate a camera pan/tilt speed.
pub fn parse_pt_speed(token: &str) -> Result<PtSpeed, String> {
    let speed = parse_u8(token, "speed", PtSpeed::MAX)?;
    PtSpeed::new(speed).map_err(|_| "speed out of range".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_op(op: &str) -> ActionSettings {
        ActionSettings {
            op: op.to_string(),
            ..ActionSettings::default()
        }
    }

    fn body(job: Option<Job>) -> String {
        job.expect("job")
            .commands
            .first()
            .expect("command")
            .encode_body()
    }

    #[test]
    fn source_selection_and_cut() {
        let mut settings = ActionSettings {
            source: "HDMI2".to_string(),
            ..ActionSettings::default()
        };
        assert_eq!(
            body(build_job(SELECT_PGM, &settings, Gesture::Down).unwrap()),
            "PGM:HDMI2;"
        );
        assert_eq!(
            body(build_job(CUT, &settings, Gesture::Down).unwrap()),
            "CUT:HDMI2;"
        );
        settings.source = String::new();
        assert_eq!(
            body(build_job(CUT, &settings, Gesture::Down).unwrap()),
            "CUT;"
        );
    }

    #[test]
    fn transition_operations() {
        let mut settings = with_op("time");
        settings.target = "OUTPUTFADE".to_string();
        settings.time = "25".to_string();
        assert_eq!(
            body(build_job(TRANSITION, &settings, Gesture::Down).unwrap()),
            "TIM:OUTPUTFADE,25;"
        );
        assert_eq!(
            body(build_job(TRANSITION, &with_op("wipe"), Gesture::Down).unwrap()),
            "TRS:WIPE;"
        );
    }

    #[test]
    fn dsk_operations() {
        let mut settings = with_op("level");
        settings.level = "200".to_string();
        assert_eq!(
            body(build_job(DSK, &settings, Gesture::Down).unwrap()),
            "KYL:DSK1,200;"
        );
        assert_eq!(
            body(build_job(DSK, &with_op("pgm_toggle"), Gesture::Down).unwrap()),
            "DSK:DSK1;"
        );
        let mut source = with_op("source");
        source.source = "STILL1".to_string();
        assert_eq!(
            body(build_job(DSK, &source, Gesture::Down).unwrap()),
            "DSS:DSK1,STILL1;"
        );
    }

    #[test]
    fn audio_operations() {
        let mut settings = with_op("level");
        settings.input = "XLR1".to_string();
        settings.level = "-INF".to_string();
        assert_eq!(
            body(build_job(AUDIO_INPUT, &settings, Gesture::Down).unwrap()),
            "IAL:XLR1,-INF;"
        );
        let mut output = with_op("level");
        output.bus = "MAIN".to_string();
        output.level = "-50".to_string();
        assert_eq!(
            body(build_job(AUDIO_OUTPUT, &output, Gesture::Down).unwrap()),
            "OAL:MAIN,-50;"
        );
        let assign = with_op("assign");
        let mut assign = assign;
        assign.output = "PHONES".to_string();
        assign.assign = "MONITOR".to_string();
        assert_eq!(
            body(build_job(AUDIO_OUTPUT, &assign, Gesture::Down).unwrap()),
            "AOS:PHONES,MONITOR;"
        );
    }

    #[test]
    fn still_capture_is_a_sequence() {
        let settings = ActionSettings {
            still_source: "HDMI3".to_string(),
            still_target: "STILL2".to_string(),
            ..ActionSettings::default()
        };
        let job = build_job(STILL_CAPTURE, &settings, Gesture::Down)
            .unwrap()
            .unwrap();
        assert_eq!(job.commands.len(), 3);
        assert_eq!(job.commands[0].encode_body(), "DTH:0A0500,02;");
        assert_eq!(job.commands[1].encode_body(), "DTH:0A0501,01;");
        assert_eq!(job.commands[2].encode_body(), "DTH:0A0502,01;");
        assert_eq!(job.settle_ms, roland_rs::devices::v14k::CAPTURE_SETTLE_MS);
    }

    #[test]
    fn camera_press_and_release() {
        let mut settings = with_op("pan_tilt");
        settings.camera = "CAMERA2".to_string();
        settings.pan = "LEFT".to_string();
        settings.tilt = "UP".to_string();
        assert_eq!(
            body(build_job(CAMERA, &settings, Gesture::Down).unwrap()),
            "CAMPT:CAMERA2,LEFT,UP;"
        );
        assert_eq!(
            body(build_job(CAMERA, &settings, Gesture::Up).unwrap()),
            "CAMPT:CAMERA2,STOP,STOP;"
        );
        let mut preset = with_op("preset");
        preset.camera = "CAMERA2".to_string();
        preset.preset = "12".to_string();
        assert_eq!(
            body(build_job(CAMERA, &preset, Gesture::Down).unwrap()),
            "CAMPR:CAMERA2,PRESET12;"
        );
    }

    #[test]
    fn custom_command_gets_semicolon() {
        let settings = ActionSettings {
            custom: "PGM:HDMI4".to_string(),
            ..ActionSettings::default()
        };
        let job = build_job(CUSTOM, &settings, Gesture::Down)
            .unwrap()
            .unwrap();
        assert_eq!(job.commands[0].encode_line(), "PGM:HDMI4;\n");
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let mut settings = ActionSettings {
            source: "HDMI9".to_string(),
            ..ActionSettings::default()
        };
        assert!(build_job(SELECT_PGM, &settings, Gesture::Down).is_err());
        settings.op = "level".to_string();
        settings.level = "999".to_string();
        assert!(build_job(DSK, &settings, Gesture::Down).is_err());
    }

    #[test]
    fn encoder_actions_are_classified() {
        assert!(is_encoder_action(DIAL_FADER));
        assert!(!is_encoder_action(SELECT_PGM));
    }
}
