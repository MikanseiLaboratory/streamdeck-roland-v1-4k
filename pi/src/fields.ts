import type { ActionSettings } from "./generated/contracts";

export type FieldKind = "text" | "number" | "select" | "checkbox";

export type Field = {
  key: keyof ActionSettings;
  label: string;
  kind: FieldKind;
  options?: [string, string][];
  placeholder?: string;
};

export const SOURCES: [string, string][] = [
  ["HDMI1", "HDMI IN 1"],
  ["HDMI2", "HDMI IN 2"],
  ["HDMI3", "HDMI IN 3"],
  ["HDMI4", "HDMI IN 4"],
  ["HDMI5", "HDMI IN 5"],
  ["STILL1", "STILL 1"],
  ["STILL2", "STILL 2"],
  ["INPUT1", "INPUT 1"],
  ["INPUT2", "INPUT 2"],
  ["INPUT3", "INPUT 3"],
  ["INPUT4", "INPUT 4"],
  ["INPUT5", "INPUT 5"],
  ["INPUT6", "INPUT 6"],
  ["INPUT7", "INPUT 7"],
  ["INPUT8", "INPUT 8"]
];

const AUDIO_INPUTS: [string, string][] = [
  ["XLR1", "XLR 1"],
  ["USB", "USB"],
  ["HDMI1", "HDMI 1"],
  ["HDMI2", "HDMI 2"],
  ["HDMI3", "HDMI 3"],
  ["HDMI4", "HDMI 4"],
  ["HDMI5", "HDMI 5"]
];

const AUDIO_BUSES: [string, string][] = [
  ["MAIN", "MAIN"],
  ["AUX1", "AUX 1"],
  ["AUX2", "AUX 2"],
  ["USB", "USB"]
];

const AUDIO_PORTS: [string, string][] = [
  ["HDMI1", "HDMI 1"],
  ["HDMI2", "HDMI 2"],
  ["HDMI3", "HDMI 3"],
  ["HDMI4", "HDMI 4"],
  ["HDMI5", "HDMI 5"],
  ["XLR1", "XLR 1"],
  ["USB", "USB"],
  ["PHONES", "PHONES"]
];

const BUS_ASSIGNS: [string, string][] = [
  ["MAIN", "MAIN"],
  ["AUX1", "AUX 1"],
  ["AUX2", "AUX 2"],
  ["MONITOR", "MONITOR"]
];

const INPUT_CHANNELS: [string, string][] = [
  ["INPUT1", "INPUT 1"],
  ["INPUT2", "INPUT 2"],
  ["INPUT3", "INPUT 3"],
  ["INPUT4", "INPUT 4"],
  ["INPUT5", "INPUT 5"],
  ["INPUT6", "INPUT 6"],
  ["INPUT7", "INPUT 7"],
  ["INPUT8", "INPUT 8"]
];

const INPUT_ASSIGNS: [string, string][] = [
  ["HDMI", "HDMI"],
  ["STILL1", "STILL 1"],
  ["STILL2", "STILL 2"],
  ["BLACK", "BLACK"],
  ["N/A", "N/A"]
];

const OUTPUT_PORTS: [string, string][] = [
  ["HDMI3", "HDMI OUT 3"],
  ["HDMI4", "HDMI OUT 4"]
];

const OUTPUT_ASSIGNS: [string, string][] = [
  ["PGM", "PGM"],
  ["PVW", "PVW"],
  ...INPUT_CHANNELS
];

const TARGETS: [string, string][] = [
  ["MIX", "MIX"],
  ["WIPE", "WIPE"],
  ["DSK1", "DSK"],
  ["OUTPUTFADE", "Output Fade"]
];

const CAMERAS: [string, string][] = [
  ["CAMERA1", "CAMERA 1"],
  ["CAMERA2", "CAMERA 2"],
  ["CAMERA3", "CAMERA 3"],
  ["CAMERA4", "CAMERA 4"],
  ["CAMERA5", "CAMERA 5"]
];

const MEMORIES: [string, string][] = [
  ["1", "MEMORY 1"],
  ["2", "MEMORY 2"],
  ["3", "MEMORY 3"],
  ["4", "MEMORY 4"],
  ["5", "MEMORY 5"],
  ["6", "MEMORY 6"],
  ["7", "MEMORY 7"],
  ["8", "MEMORY 8"]
];

const ROIS: [string, string][] = [
  ["ROI1", "ROI 1"],
  ["ROI2", "ROI 2"],
  ["ROI3", "ROI 3"],
  ["ROI4", "ROI 4"]
];

const ON_OFF: [string, string][] = [
  ["on", "On"],
  ["off", "Off"]
];

const STATE: Field = { key: "state", label: "On", kind: "checkbox" };
const TIME: Field = { key: "time", label: "Time (0.1 s)", kind: "number" };
const SOURCE: Field = { key: "source", label: "Source", kind: "select", options: SOURCES };

function op(options: [string, string][]): Field {
  return { key: "op", label: "Operation", kind: "select", options };
}

export function fieldsFor(slug: string): Field[] {
  switch (slug) {
    case "select-pgm":
    case "select-pst":
      return [
        SOURCE,
        {
          key: "tallyCheck",
          label: "Tally check",
          kind: "select",
          options: [
            ["", "Auto"],
            ["off", "Off"],
            ["pgm", "PGM"],
            ["pst", "PST"],
            ["both", "PGM + PST"]
          ]
        }
      ];
    case "cut":
      return [SOURCE];
    case "auto":
      return [
        op([
          ["", "AUTO"],
          ["source", "AUTO to source"],
          ["source_timed", "AUTO to source + time"]
        ]),
        SOURCE,
        TIME
      ];
    case "ftb":
      return [op([["toggle", "Toggle"], ["set", "Set"]]), STATE];
    case "transition":
      return [
        op([["mix", "MIX"], ["wipe", "WIPE"], ["time", "Time"]]),
        { key: "target", label: "Target", kind: "select", options: TARGETS },
        TIME
      ];
    case "pinp":
      return [
        op([
          ["pgm_toggle", "PGM toggle"],
          ["pgm_set", "PGM set"],
          ["pvw_toggle", "PVW toggle"],
          ["pvw_set", "PVW set"]
        ]),
        STATE
      ];
    case "dsk":
      return [
        op([
          ["pgm_toggle", "PGM toggle"],
          ["pgm_set", "PGM set"],
          ["pvw_toggle", "PVW toggle"],
          ["pvw_set", "PVW set"],
          ["source", "Fill source"],
          ["level", "Level"],
          ["gain", "Gain"]
        ]),
        SOURCE,
        { key: "level", label: "Level (0-255)", kind: "text" },
        { key: "gain", label: "Gain (0-255)", kind: "text" },
        STATE
      ];
    case "split":
      return [op([["toggle", "Toggle"], ["set", "Set"]]), STATE];
    case "roi-mode":
      return [op(ON_OFF)];
    case "input-assign":
      return [
        { key: "input", label: "Input", kind: "select", options: INPUT_CHANNELS },
        { key: "assign", label: "Source", kind: "select", options: INPUT_ASSIGNS }
      ];
    case "output-assign":
      return [
        { key: "output", label: "Output", kind: "select", options: OUTPUT_PORTS },
        { key: "assign", label: "Bus", kind: "select", options: OUTPUT_ASSIGNS }
      ];
    case "audio-input":
      return [
        op([
          ["level", "Level"],
          ["mute_toggle", "Mute toggle"],
          ["mute_set", "Mute set"],
          ["solo_toggle", "Solo toggle"],
          ["solo_set", "Solo set"],
          ["hpf_set", "HPF"],
          ["gate_set", "Gate"],
          ["delay", "Delay"]
        ]),
        { key: "input", label: "Input", kind: "select", options: AUDIO_INPUTS },
        { key: "level", label: "Level (-INF or 0.1 dB)", kind: "text" },
        { key: "delay", label: "Delay (0.1 ms)", kind: "text" },
        STATE
      ];
    case "audio-output":
      return [
        op([["level", "Level"], ["mute_set", "Mute"], ["assign", "Assign"]]),
        { key: "bus", label: "Bus", kind: "select", options: AUDIO_BUSES },
        { key: "level", label: "Level (-INF or 0.1 dB)", kind: "text" },
        { key: "output", label: "Connector", kind: "select", options: AUDIO_PORTS },
        { key: "assign", label: "Assign", kind: "select", options: BUS_ASSIGNS },
        STATE
      ];
    case "auto-mixing":
      return [op([["toggle", "Toggle"], ["set", "Set"]]), STATE];
    case "auto-switching":
      return [
        op([["toggle", "Toggle"], ["set", "Set"], ["scan", "Scan order"]]),
        {
          key: "scan",
          label: "Scan order",
          kind: "select",
          options: [
            ["NORMAL", "Normal"],
            ["REVERSE", "Reverse"],
            ["RANDOM", "Random"]
          ]
        },
        STATE
      ];
    case "memory":
      return [{ key: "slot", label: "Memory", kind: "select", options: MEMORIES }];
    case "still-capture":
      return [
        {
          key: "stillSource",
          label: "Source",
          kind: "select",
          options: SOURCES.filter(([value]) => value.startsWith("HDMI"))
        },
        {
          key: "stillTarget",
          label: "Still",
          kind: "select",
          options: [
            ["STILL1", "STILL 1"],
            ["STILL2", "STILL 2"]
          ]
        }
      ];
    case "still-delete":
      return [
        {
          key: "stillTarget",
          label: "Still",
          kind: "select",
          options: [
            ["STILL1", "STILL 1"],
            ["STILL2", "STILL 2"],
            ["ALL", "All"]
          ]
        }
      ];
    case "camera":
      return [
        op([
          ["pan_tilt", "Pan / tilt (hold)"],
          ["zoom", "Zoom (hold)"],
          ["zoom_reset", "Zoom reset"],
          ["focus", "Focus (hold)"],
          ["preset", "Preset"],
          ["af_set", "Auto focus"],
          ["ae_set", "Auto exposure"],
          ["speed", "Pan/tilt speed"]
        ]),
        { key: "camera", label: "Camera", kind: "select", options: CAMERAS },
        {
          key: "pan",
          label: "Pan",
          kind: "select",
          options: [
            ["STOP", "Stop"],
            ["LEFT", "Left"],
            ["RIGHT", "Right"]
          ]
        },
        {
          key: "tilt",
          label: "Tilt",
          kind: "select",
          options: [
            ["STOP", "Stop"],
            ["UP", "Up"],
            ["DOWN", "Down"]
          ]
        },
        {
          key: "zoom",
          label: "Zoom",
          kind: "select",
          options: [
            ["STOP", "Stop"],
            ["WIDE_FAST", "Wide fast"],
            ["WIDE_SLOW", "Wide slow"],
            ["TELE_SLOW", "Tele slow"],
            ["TELE_FAST", "Tele fast"]
          ]
        },
        {
          key: "focus",
          label: "Focus",
          kind: "select",
          options: [
            ["STOP", "Stop"],
            ["NEAR", "Near"],
            ["FAR", "Far"]
          ]
        },
        { key: "preset", label: "Preset (1-100)", kind: "text" },
        { key: "speed", label: "Pan/tilt speed", kind: "text" },
        STATE
      ];
    case "system":
      return [
        op([
          ["pattern", "Test pattern"],
          ["tone", "Test tone"],
          ["hdcp_set", "HDCP"]
        ]),
        {
          key: "pattern",
          label: "Test pattern",
          kind: "select",
          options: [
            ["OFF", "Off"],
            ["COLORBAR", "Color bar"]
          ]
        },
        {
          key: "tone",
          label: "Test tone",
          kind: "select",
          options: [
            ["OFF", "Off"],
            ["-20", "-20 dB"],
            ["-10", "-10 dB"],
            ["0dB", "0 dB"]
          ]
        },
        STATE
      ];
    case "custom":
      return [
        {
          key: "custom",
          label: "Command",
          kind: "text",
          placeholder: "PGM:HDMI1 (semicolon added)"
        }
      ];
    case "dial-transition-time":
      return [{ key: "target", label: "Target", kind: "select", options: TARGETS }];
    case "dial-roi-position":
      return [{ key: "roi", label: "ROI", kind: "select", options: ROIS }];
    case "dial-audio-level":
      return [
        op([["input", "Input"], ["output", "Output"]]),
        { key: "input", label: "Input", kind: "select", options: AUDIO_INPUTS },
        { key: "bus", label: "Bus", kind: "select", options: AUDIO_BUSES }
      ];
    case "dial-camera":
      return [{ key: "camera", label: "Camera", kind: "select", options: CAMERAS }];
    default:
      return [];
  }
}
