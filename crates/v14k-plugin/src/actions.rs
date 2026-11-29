//! Action registrations.
//!
//! Every manifest UUID gets a thin handler. The `#[streamdeck_action]` macro
//! fills in the `Action` implementation and submits the UUID to the SDK
//! registry; `force_link` keeps the registrations linked into the binary.

use serde_json::Value;
use streamdeck_plugin::{
    streamdeck_action, ActionContext, ActionPayload, DialRotatePayload, EncoderAction,
    KeypadAction, Result, TouchTapPayload,
};

use crate::contracts::ActionSettings;
use crate::kind::ActionKind;
use crate::ops::Gesture;
use crate::state::AppState;

macro_rules! keypad_action {
    ($name:ident, $uuid:literal, $kind:expr) => {
        #[derive(Default)]
        pub struct $name;

        #[streamdeck_action(uuid = $uuid, settings = ActionSettings, state = AppState)]
        impl KeypadAction for $name {
            async fn on_will_appear(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().appear(ctx, $kind, false).await
            }

            async fn on_settings_changed(
                &mut self,
                _previous: &Self::Settings,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().settings_changed(ctx, $kind, false).await
            }

            async fn on_will_disappear(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().disappear(ctx);
                Ok(())
            }

            async fn on_key_down(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().key_gesture(ctx, $kind, Gesture::Down).await
            }

            async fn on_key_up(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().key_gesture(ctx, $kind, Gesture::Up).await
            }

            async fn on_property_inspector_did_appear(
                &mut self,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().pi_appear(ctx)
            }

            async fn on_property_inspector_message(
                &mut self,
                payload: &Value,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().pi_message(ctx, payload).await
            }
        }
    };
}

macro_rules! encoder_action {
    ($name:ident, $uuid:literal, $kind:expr) => {
        #[derive(Default)]
        pub struct $name;

        #[streamdeck_action(uuid = $uuid, settings = ActionSettings, state = AppState)]
        impl EncoderAction for $name {
            async fn on_will_appear(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().appear(ctx, $kind, true).await
            }

            async fn on_settings_changed(
                &mut self,
                _previous: &Self::Settings,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().settings_changed(ctx, $kind, true).await
            }

            async fn on_will_disappear(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().disappear(ctx);
                Ok(())
            }

            async fn on_dial_down(
                &mut self,
                _payload: &ActionPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().dial_press(ctx, $kind).await
            }

            async fn on_dial_rotate(
                &mut self,
                payload: &DialRotatePayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state()
                    .dial_rotate(ctx, $kind, payload.ticks, payload.pressed)
                    .await
            }

            async fn on_touch_tap(
                &mut self,
                _payload: &TouchTapPayload,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().dial_touch(ctx, $kind).await
            }

            async fn on_property_inspector_did_appear(
                &mut self,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().pi_appear(ctx)
            }

            async fn on_property_inspector_message(
                &mut self,
                payload: &Value,
                ctx: &ActionContext<'_, Self::Settings, Self::State>,
            ) -> Result<()> {
                ctx.state().pi_message(ctx, payload).await
            }
        }
    };
}

keypad_action!(
    SelectPgmAction,
    "dev.mikanseilaboratory.v14k.select-pgm",
    ActionKind::SelectPgm
);
keypad_action!(
    SelectPstAction,
    "dev.mikanseilaboratory.v14k.select-pst",
    ActionKind::SelectPst
);
keypad_action!(
    CutAction,
    "dev.mikanseilaboratory.v14k.cut",
    ActionKind::Cut
);
keypad_action!(
    AutoAction,
    "dev.mikanseilaboratory.v14k.auto",
    ActionKind::Auto
);
keypad_action!(
    FtbAction,
    "dev.mikanseilaboratory.v14k.ftb",
    ActionKind::Ftb
);
keypad_action!(
    TransitionAction,
    "dev.mikanseilaboratory.v14k.transition",
    ActionKind::Transition
);
keypad_action!(
    PinpAction,
    "dev.mikanseilaboratory.v14k.pinp",
    ActionKind::Pinp
);
keypad_action!(
    DskAction,
    "dev.mikanseilaboratory.v14k.dsk",
    ActionKind::Dsk
);
keypad_action!(
    SplitAction,
    "dev.mikanseilaboratory.v14k.split",
    ActionKind::Split
);
keypad_action!(
    RoiModeAction,
    "dev.mikanseilaboratory.v14k.roi-mode",
    ActionKind::RoiMode
);
keypad_action!(
    InputAssignAction,
    "dev.mikanseilaboratory.v14k.input-assign",
    ActionKind::InputAssign
);
keypad_action!(
    OutputAssignAction,
    "dev.mikanseilaboratory.v14k.output-assign",
    ActionKind::OutputAssign
);
keypad_action!(
    AudioInputAction,
    "dev.mikanseilaboratory.v14k.audio-input",
    ActionKind::AudioInput
);
keypad_action!(
    AudioOutputAction,
    "dev.mikanseilaboratory.v14k.audio-output",
    ActionKind::AudioOutput
);
keypad_action!(
    AutoMixingAction,
    "dev.mikanseilaboratory.v14k.auto-mixing",
    ActionKind::AutoMixing
);
keypad_action!(
    AutoSwitchingAction,
    "dev.mikanseilaboratory.v14k.auto-switching",
    ActionKind::AutoSwitching
);
keypad_action!(
    MemoryAction,
    "dev.mikanseilaboratory.v14k.memory",
    ActionKind::Memory
);
keypad_action!(
    StillCaptureAction,
    "dev.mikanseilaboratory.v14k.still-capture",
    ActionKind::StillCapture
);
keypad_action!(
    StillDeleteAction,
    "dev.mikanseilaboratory.v14k.still-delete",
    ActionKind::StillDelete
);
keypad_action!(
    CameraAction,
    "dev.mikanseilaboratory.v14k.camera",
    ActionKind::Camera
);
keypad_action!(
    SystemAction,
    "dev.mikanseilaboratory.v14k.system",
    ActionKind::System
);
keypad_action!(
    CustomAction,
    "dev.mikanseilaboratory.v14k.custom",
    ActionKind::Custom
);

encoder_action!(
    FaderAction,
    "dev.mikanseilaboratory.v14k.dial-fader",
    ActionKind::DialFader
);
encoder_action!(
    TransitionTimeAction,
    "dev.mikanseilaboratory.v14k.dial-transition-time",
    ActionKind::DialTransitionTime
);
encoder_action!(
    DskDialAction,
    "dev.mikanseilaboratory.v14k.dial-dsk",
    ActionKind::DialDsk
);
encoder_action!(
    PinpPositionAction,
    "dev.mikanseilaboratory.v14k.dial-pinp-position",
    ActionKind::DialPinpPosition
);
encoder_action!(
    SplitPositionAction,
    "dev.mikanseilaboratory.v14k.dial-split-position",
    ActionKind::DialSplitPosition
);
encoder_action!(
    RoiZoomAction,
    "dev.mikanseilaboratory.v14k.dial-roi-zoom",
    ActionKind::DialRoiZoom
);
encoder_action!(
    RoiPositionAction,
    "dev.mikanseilaboratory.v14k.dial-roi-position",
    ActionKind::DialRoiPosition
);
encoder_action!(
    AudioLevelAction,
    "dev.mikanseilaboratory.v14k.dial-audio-level",
    ActionKind::DialAudioLevel
);
encoder_action!(
    CameraDialAction,
    "dev.mikanseilaboratory.v14k.dial-camera",
    ActionKind::DialCamera
);

/// Force every registered action to be linked into the binary.
pub fn force_link() {
    let _ = std::any::type_name::<SelectPgmAction>();
    let _ = std::any::type_name::<SelectPstAction>();
    let _ = std::any::type_name::<CutAction>();
    let _ = std::any::type_name::<AutoAction>();
    let _ = std::any::type_name::<FtbAction>();
    let _ = std::any::type_name::<TransitionAction>();
    let _ = std::any::type_name::<PinpAction>();
    let _ = std::any::type_name::<DskAction>();
    let _ = std::any::type_name::<SplitAction>();
    let _ = std::any::type_name::<RoiModeAction>();
    let _ = std::any::type_name::<InputAssignAction>();
    let _ = std::any::type_name::<OutputAssignAction>();
    let _ = std::any::type_name::<AudioInputAction>();
    let _ = std::any::type_name::<AudioOutputAction>();
    let _ = std::any::type_name::<AutoMixingAction>();
    let _ = std::any::type_name::<AutoSwitchingAction>();
    let _ = std::any::type_name::<MemoryAction>();
    let _ = std::any::type_name::<StillCaptureAction>();
    let _ = std::any::type_name::<StillDeleteAction>();
    let _ = std::any::type_name::<CameraAction>();
    let _ = std::any::type_name::<SystemAction>();
    let _ = std::any::type_name::<CustomAction>();
    let _ = std::any::type_name::<FaderAction>();
    let _ = std::any::type_name::<TransitionTimeAction>();
    let _ = std::any::type_name::<DskDialAction>();
    let _ = std::any::type_name::<PinpPositionAction>();
    let _ = std::any::type_name::<SplitPositionAction>();
    let _ = std::any::type_name::<RoiZoomAction>();
    let _ = std::any::type_name::<RoiPositionAction>();
    let _ = std::any::type_name::<AudioLevelAction>();
    let _ = std::any::type_name::<CameraDialAction>();
}
