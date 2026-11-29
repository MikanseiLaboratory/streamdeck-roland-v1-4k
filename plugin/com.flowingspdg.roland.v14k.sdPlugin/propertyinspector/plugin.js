const PREFIX = "com.flowingspdg.roland.v14k.";

const SOURCE_TOKENS = [
  "HDMI1", "HDMI2", "HDMI3", "HDMI4", "HDMI5",
  "STILL1", "STILL2",
  "INPUT1", "INPUT2", "INPUT3", "INPUT4", "INPUT5", "INPUT6", "INPUT7", "INPUT8",
];
const AUDIO_INPUTS = ["XLR1", "USB", "HDMI1", "HDMI2", "HDMI3", "HDMI4", "HDMI5"];
const AUDIO_PORTS = ["HDMI1", "HDMI2", "HDMI3", "HDMI4", "HDMI5", "XLR1", "USB", "PHONES"];
const BUSES = ["MAIN", "AUX1", "AUX2", "USB"];
const BUS_ASSIGNS = ["MAIN", "AUX1", "AUX2", "MONITOR"];
const INPUT_ASSIGNS = ["HDMI", "STILL1", "STILL2", "BLACK", "N/A"];
const OUTPUT_PORTS = ["HDMI3", "HDMI4"];

const OP_OPTIONS = {
  "ftb": [["toggle", "Toggle"], ["set", "Set"]],
  "auto": [["", "AUTO"], ["source", "AUTO to source"], ["source_timed", "AUTO to source + time"]],
  "transition": [["mix", "MIX"], ["wipe", "WIPE"], ["time", "Time"]],
  "pinp": [["pgm_toggle", "PGM toggle"], ["pgm_set", "PGM set"], ["pvw_toggle", "PVW toggle"], ["pvw_set", "PVW set"]],
  "dsk": [
    ["pgm_toggle", "PGM toggle"], ["pgm_set", "PGM set"],
    ["pvw_toggle", "PVW toggle"], ["pvw_set", "PVW set"],
    ["source", "Fill source"], ["level", "Level"], ["gain", "Gain"],
  ],
  "split": [["toggle", "Toggle"], ["set", "Set"]],
  "roi.mode": [["on", "On"], ["off", "Off"]],
  "audio.input": [
    ["level", "Level"], ["mute_toggle", "Mute toggle"], ["mute_set", "Mute set"],
    ["solo_toggle", "Solo toggle"], ["solo_set", "Solo set"],
    ["hpf_set", "HPF"], ["gate_set", "Gate"], ["delay", "Delay"],
  ],
  "audio.output": [["level", "Level"], ["mute_set", "Mute"], ["assign", "Assign"]],
  "auto.mixing": [["toggle", "Toggle"], ["set", "Set"]],
  "auto.switching": [["toggle", "Toggle"], ["set", "Set"], ["scan", "Scan order"]],
  "camera": [
    ["pan_tilt", "Pan / tilt (hold)"], ["zoom", "Zoom (hold)"], ["zoom_reset", "Zoom reset"],
    ["focus", "Focus (hold)"], ["preset", "Preset"], ["af_set", "Auto focus"],
    ["ae_set", "Auto exposure"], ["speed", "P/T speed"],
  ],
  "system": [["pattern", "Test pattern"], ["tone", "Test tone"], ["hdcp_set", "HDCP"]],
};

function shortAction() {
  return (actionInfo.action || "").replace(PREFIX, "");
}

function addOption(select, value, label) {
  const opt = document.createElement("option");
  opt.value = value;
  opt.textContent = label != null ? label : value;
  select.appendChild(opt);
}

function fillSelect(select, values, labels) {
  if (!select) return;
  const current = select.value;
  select.innerHTML = "";
  values.forEach((value, index) => addOption(select, value, labels ? labels[index] : value));
  if (values.includes(current)) select.value = current;
}

function fillOptions() {
  const action = shortAction();
  const op = document.getElementById("op");
  if (op && OP_OPTIONS[action]) {
    const current = op.value;
    op.innerHTML = "";
    OP_OPTIONS[action].forEach(([value, label]) => addOption(op, value, label));
    if (OP_OPTIONS[action].some(([value]) => value === current)) op.value = current;
  }

  const source = document.getElementById("source");
  if (source) fillSelect(source, SOURCE_TOKENS);

  if (action === "input.assign") {
    fillSelect(
      document.getElementById("input"),
      ["INPUT1", "INPUT2", "INPUT3", "INPUT4", "INPUT5", "INPUT6", "INPUT7", "INPUT8"],
    );
    fillSelect(document.getElementById("assign"), INPUT_ASSIGNS);
  } else if (action === "audio.input") {
    fillSelect(document.getElementById("input"), AUDIO_INPUTS);
  }

  if (action === "output.assign") {
    fillSelect(document.getElementById("output"), OUTPUT_PORTS, ["HDMI OUT 3", "HDMI OUT 4"]);
    fillSelect(
      document.getElementById("assign"),
      ["PGM", "PVW", ...["INPUT1", "INPUT2", "INPUT3", "INPUT4", "INPUT5", "INPUT6", "INPUT7", "INPUT8"]],
    );
  } else if (action === "audio.output") {
    fillSelect(document.getElementById("output"), AUDIO_PORTS);
    fillSelect(document.getElementById("assign"), BUS_ASSIGNS);
    fillSelect(document.getElementById("bus"), BUSES);
  }

  const camera = document.getElementById("camera");
  if (camera) {
    fillSelect(camera, ["CAMERA1", "CAMERA2", "CAMERA3", "CAMERA4", "CAMERA5"]);
  }

  const slot = document.getElementById("slot");
  if (slot) {
    fillSelect(slot, ["1", "2", "3", "4", "5", "6", "7", "8"]);
  }
}

function applyActionVisibility() {
  const action = shortAction();
  document.querySelectorAll("[data-actions]").forEach((el) => {
    const allowed = el.getAttribute("data-actions").split(/\s+/);
    const show = allowed.includes("*") || allowed.includes(action);
    el.style.display = show ? "" : "none";
  });
}

function testConnection() {
  const status = document.getElementById("connectionStatus");
  if (status) status.textContent = "Testing…";
  sendPayloadToPlugin({
    command: "test_connection",
    host: (document.getElementById("host") || {}).value || "",
    port: parseInt((document.getElementById("port") || {}).value, 10) || 8023,
    password: (document.getElementById("password") || {}).value || "",
  });
}

function attachPiMessages() {
  if (!websocket) return;
  const original = websocket.onmessage;
  websocket.onmessage = function (event) {
    const message = JSON.parse(event.data);
    if (message.event === "sendToPropertyInspector" && message.payload) {
      if (message.payload.status) {
        const status = document.getElementById("connectionStatus");
        if (status) status.textContent = message.payload.status;
      }
      return;
    }
    if (original) original(event);
  };
}

document.addEventListener("websocketCreate", () => {
  fillOptions();
  applyActionVisibility();
  attachPiMessages();
});
