//! Stream Deck action registrations.
//!
//! Every manifest UUID gets a thin handler that delegates to [`crate::runtime`].
//! The `#[streamdeck_action]` macro fills in the `Action` implementation and
//! submits the UUID to the SDK registry; `force_link` keeps the modules from
//! being dropped by the linker.

use serde_json::Value;
use streamdeck_plugin::{
    streamdeck_action, ActionContext, ActionPayload, DialRotatePayload, EncoderAction,
    KeypadAction, Result, TouchTapPayload,
};

use crate::actions::{
    Gesture, AUDIO_INPUT, AUDIO_OUTPUT, AUTO, AUTO_MIXING, AUTO_SWITCHING, CAMERA, CUSTOM, CUT,
    DIAL_AUDIO_LEVEL, DIAL_CAMERA, DIAL_DSK, DIAL_FADER, DIAL_PINP_POSITION, DIAL_ROI_POSITION,
    DIAL_ROI_ZOOM, DIAL_SPLIT_POSITION, DIAL_TRANSITION_TIME, DSK, FTB, INPUT_ASSIGN, MEMORY,
    OUTPUT_ASSIGN, PINP, ROI_MODE, SELECT_PGM, SELECT_PST, SPLIT, STILL_CAPTURE, STILL_DELETE,
    SYSTEM, TRANSITION,
};
use crate::runtime::AppState;
use crate::settings::ActionSettings;
#[derive(Default)]
pub struct SelectPgmAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.select.pgm", settings = ActionSettings, state = AppState)]
impl KeypadAction for SelectPgmAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, SELECT_PGM, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, SELECT_PGM, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, SELECT_PGM, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, SELECT_PGM, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct SelectPstAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.select.pst", settings = ActionSettings, state = AppState)]
impl KeypadAction for SelectPstAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, SELECT_PST, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, SELECT_PST, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, SELECT_PST, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, SELECT_PST, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct CutAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.cut", settings = ActionSettings, state = AppState)]
impl KeypadAction for CutAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, CUT, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, CUT, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, CUT, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, CUT, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct AutoAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.auto", settings = ActionSettings, state = AppState)]
impl KeypadAction for AutoAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, AUTO, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, AUTO, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, AUTO, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, AUTO, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct FtbAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.ftb", settings = ActionSettings, state = AppState)]
impl KeypadAction for FtbAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, FTB, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, FTB, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, FTB, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, FTB, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct TransitionAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.transition", settings = ActionSettings, state = AppState)]
impl KeypadAction for TransitionAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, TRANSITION, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, TRANSITION, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, TRANSITION, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, TRANSITION, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct PinpAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.pinp", settings = ActionSettings, state = AppState)]
impl KeypadAction for PinpAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, PINP, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, PINP, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, PINP, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, PINP, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct DskAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dsk", settings = ActionSettings, state = AppState)]
impl KeypadAction for DskAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DSK, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, DSK, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, DSK, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, DSK, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct SplitAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.split", settings = ActionSettings, state = AppState)]
impl KeypadAction for SplitAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, SPLIT, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, SPLIT, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, SPLIT, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, SPLIT, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct RoiModeAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.roi.mode", settings = ActionSettings, state = AppState)]
impl KeypadAction for RoiModeAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, ROI_MODE, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, ROI_MODE, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, ROI_MODE, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, ROI_MODE, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct InputAssignAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.input.assign", settings = ActionSettings, state = AppState)]
impl KeypadAction for InputAssignAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, INPUT_ASSIGN, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, INPUT_ASSIGN, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, INPUT_ASSIGN, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, INPUT_ASSIGN, Gesture::Up)
            .await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct OutputAssignAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.output.assign", settings = ActionSettings, state = AppState)]
impl KeypadAction for OutputAssignAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, OUTPUT_ASSIGN, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, OUTPUT_ASSIGN, false)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, OUTPUT_ASSIGN, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, OUTPUT_ASSIGN, Gesture::Up)
            .await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct AudioInputAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.audio.input", settings = ActionSettings, state = AppState)]
impl KeypadAction for AudioInputAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, AUDIO_INPUT, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, AUDIO_INPUT, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, AUDIO_INPUT, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, AUDIO_INPUT, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct AudioOutputAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.audio.output", settings = ActionSettings, state = AppState)]
impl KeypadAction for AudioOutputAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, AUDIO_OUTPUT, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, AUDIO_OUTPUT, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, AUDIO_OUTPUT, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, AUDIO_OUTPUT, Gesture::Up)
            .await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct AutoMixingAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.auto.mixing", settings = ActionSettings, state = AppState)]
impl KeypadAction for AutoMixingAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, AUTO_MIXING, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, AUTO_MIXING, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, AUTO_MIXING, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, AUTO_MIXING, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct AutoSwitchingAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.auto.switching", settings = ActionSettings, state = AppState)]
impl KeypadAction for AutoSwitchingAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, AUTO_SWITCHING, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, AUTO_SWITCHING, false)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, AUTO_SWITCHING, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, AUTO_SWITCHING, Gesture::Up)
            .await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct MemoryAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.memory", settings = ActionSettings, state = AppState)]
impl KeypadAction for MemoryAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, MEMORY, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, MEMORY, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, MEMORY, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, MEMORY, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct StillCaptureAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.still.capture", settings = ActionSettings, state = AppState)]
impl KeypadAction for StillCaptureAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, STILL_CAPTURE, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, STILL_CAPTURE, false)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, STILL_CAPTURE, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, STILL_CAPTURE, Gesture::Up)
            .await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct StillDeleteAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.still.delete", settings = ActionSettings, state = AppState)]
impl KeypadAction for StillDeleteAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, STILL_DELETE, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, STILL_DELETE, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, STILL_DELETE, Gesture::Down)
            .await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .key_gesture(ctx, STILL_DELETE, Gesture::Up)
            .await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct CameraAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.camera", settings = ActionSettings, state = AppState)]
impl KeypadAction for CameraAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, CAMERA, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, CAMERA, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, CAMERA, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, CAMERA, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct SystemAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.system", settings = ActionSettings, state = AppState)]
impl KeypadAction for SystemAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, SYSTEM, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, SYSTEM, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, SYSTEM, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, SYSTEM, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct CustomAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.custom", settings = ActionSettings, state = AppState)]
impl KeypadAction for CustomAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, CUSTOM, false).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, CUSTOM, false).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_key_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, CUSTOM, Gesture::Down).await
    }

    async fn on_key_up(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().key_gesture(ctx, CUSTOM, Gesture::Up).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct FaderAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.fader", settings = ActionSettings, state = AppState)]
impl EncoderAction for FaderAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_FADER, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, DIAL_FADER, true).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_FADER).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_FADER, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_FADER).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct TransitionTimeAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.transition.time", settings = ActionSettings, state = AppState)]
impl EncoderAction for TransitionTimeAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_TRANSITION_TIME, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, DIAL_TRANSITION_TIME, true)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_TRANSITION_TIME).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_TRANSITION_TIME, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_TRANSITION_TIME).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct DskDialAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.dsk", settings = ActionSettings, state = AppState)]
impl EncoderAction for DskDialAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_DSK, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, DIAL_DSK, true).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_DSK).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_DSK, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_DSK).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct PinpPositionAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.pinp.position", settings = ActionSettings, state = AppState)]
impl EncoderAction for PinpPositionAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_PINP_POSITION, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, DIAL_PINP_POSITION, true)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_PINP_POSITION).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_PINP_POSITION, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_PINP_POSITION).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct SplitPositionAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.split.position", settings = ActionSettings, state = AppState)]
impl EncoderAction for SplitPositionAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_SPLIT_POSITION, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, DIAL_SPLIT_POSITION, true)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_SPLIT_POSITION).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_SPLIT_POSITION, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_SPLIT_POSITION).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct RoiZoomAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.roi.zoom", settings = ActionSettings, state = AppState)]
impl EncoderAction for RoiZoomAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_ROI_ZOOM, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, DIAL_ROI_ZOOM, true).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_ROI_ZOOM).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_ROI_ZOOM, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_ROI_ZOOM).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct RoiPositionAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.roi.position", settings = ActionSettings, state = AppState)]
impl EncoderAction for RoiPositionAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_ROI_POSITION, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, DIAL_ROI_POSITION, true)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_ROI_POSITION).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_ROI_POSITION, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_ROI_POSITION).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct AudioLevelAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.audio.level", settings = ActionSettings, state = AppState)]
impl EncoderAction for AudioLevelAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_AUDIO_LEVEL, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .settings_changed(ctx, DIAL_AUDIO_LEVEL, true)
            .await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_AUDIO_LEVEL).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_AUDIO_LEVEL, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_AUDIO_LEVEL).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

#[derive(Default)]
pub struct CameraDialAction;

#[streamdeck_action(uuid = "com.flowingspdg.roland.v14k.dial.camera", settings = ActionSettings, state = AppState)]
impl EncoderAction for CameraDialAction {
    async fn on_will_appear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().appear(ctx, DIAL_CAMERA, true).await
    }

    async fn on_settings_changed(
        &mut self,
        _previous: &ActionSettings,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().settings_changed(ctx, DIAL_CAMERA, true).await
    }

    async fn on_will_disappear(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().disappear(ctx);
        Ok(())
    }

    async fn on_dial_down(
        &mut self,
        _payload: &ActionPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_press(ctx, DIAL_CAMERA).await
    }

    async fn on_dial_rotate(
        &mut self,
        payload: &DialRotatePayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state()
            .dial_rotate(ctx, DIAL_CAMERA, payload.ticks, payload.pressed)
            .await
    }

    async fn on_touch_tap(
        &mut self,
        _payload: &TouchTapPayload,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().dial_touch(ctx, DIAL_CAMERA).await
    }

    async fn on_property_inspector_did_appear(
        &mut self,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_appear(ctx)
    }

    async fn on_property_inspector_message(
        &mut self,
        payload: &Value,
        ctx: &ActionContext<'_, ActionSettings, AppState>,
    ) -> Result<()> {
        ctx.state().pi_message(ctx, payload).await
    }
}

/// Force every registered action module to be linked into the binary.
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
