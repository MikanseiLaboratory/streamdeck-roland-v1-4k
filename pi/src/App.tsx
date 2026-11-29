import { useEffect, useState } from "react";
import {
  usePluginMessage,
  useSendToPlugin,
  useSettings,
  useStreamDeck
} from "@mikanseilaboratory/streamdeck-pi-client";
import type { ActionSettings, PiOut } from "./generated/contracts";
import { fieldsFor, type Field } from "./fields";

const defaults: ActionSettings = {
  host: "",
  port: 8023,
  password: "",
  tallyCheck: "",
  op: "",
  source: "INPUT1",
  state: true,
  target: "MIX",
  time: "10",
  level: "",
  gain: "",
  input: "XLR1",
  assign: "",
  output: "HDMI3",
  bus: "MAIN",
  roi: "ROI1",
  camera: "CAMERA1",
  preset: "1",
  pan: "STOP",
  tilt: "STOP",
  zoom: "STOP",
  focus: "STOP",
  speed: "12",
  pattern: "OFF",
  tone: "OFF",
  scan: "NORMAL",
  slot: "1",
  stillSource: "HDMI1",
  stillTarget: "STILL1",
  custom: "",
  delay: ""
};

function slugOf(action: string | undefined) {
  return (action ?? "").split(".").pop() ?? "";
}

export function App() {
  const deck = useStreamDeck();
  const slug = slugOf(deck.actionInfo?.action);
  const { settings, setSettings } = useSettings<ActionSettings>(defaults);
  const send = useSendToPlugin();
  const [status, setStatus] = useState("Not connected");

  usePluginMessage<PiOut>((payload) => setStatus(payload.status));

  useEffect(() => {
    send({ propertyInspector: "propertyInspectorConnected" });
  }, [send]);
  const update = (key: keyof ActionSettings, value: unknown) => {
    setSettings({ ...settings, [key]: value } as ActionSettings);
  };

  const testConnection = () => {
    setStatus("Testing…");
    send({
      command: "test_connection",
      host: settings.host,
      port: Number(settings.port) || 8023,
      password: settings.password
    });
  };

  return (
    <div className="sdpi-wrapper">
      <div className="sdpi-heading">Roland V-1-4K</div>

      <div className="sdpi-item">
        <div className="sdpi-item-label">Status</div>
        <div className="sdpi-item-value">{status}</div>
      </div>
      <div className="sdpi-item">
        <div className="sdpi-item-label">Host</div>
        <input
          className="sdpi-item-value"
          value={settings.host}
          placeholder="192.168.0.10"
          onChange={(event) => update("host", event.target.value)}
        />
      </div>
      <div className="sdpi-item">
        <div className="sdpi-item-label">Port</div>
        <input
          className="sdpi-item-value"
          type="number"
          min={1}
          max={65535}
          value={settings.port}
          onChange={(event) => update("port", Number(event.target.value) || 8023)}
        />
      </div>
      <div className="sdpi-item">
        <div className="sdpi-item-label">Password</div>
        <input
          className="sdpi-item-value"
          value={settings.password}
          maxLength={8}
          placeholder="8 characters"
          onChange={(event) => update("password", event.target.value)}
        />
      </div>
      <div className="sdpi-item">
        <div className="sdpi-item-label"></div>
        <button className="sdpi-item-value" onClick={testConnection}>
          Test connection
        </button>
      </div>

      {fieldsFor(slug).map((field) => (
        <FieldRow
          key={field.key}
          field={field}
          value={settings[field.key]}
          onChange={(value) => update(field.key, value)}
        />
      ))}
    </div>
  );
}

function FieldRow({
  field,
  value,
  onChange
}: {
  field: Field;
  value: unknown;
  onChange: (value: unknown) => void;
}) {
  return (
    <div className="sdpi-item">
      <div className="sdpi-item-label">{field.label}</div>
      {field.kind === "select" ? (
        <select
          className="sdpi-item-value"
          value={String(value ?? "")}
          onChange={(event) => onChange(event.target.value)}
        >
          {(field.options ?? []).map(([optionValue, label]) => (
            <option key={optionValue} value={optionValue}>
              {label}
            </option>
          ))}
        </select>
      ) : field.kind === "checkbox" ? (
        <input
          className="sdpi-item-value"
          type="checkbox"
          checked={Boolean(value)}
          onChange={(event) => onChange(event.target.checked)}
        />
      ) : (
        <input
          className="sdpi-item-value"
          type={field.kind === "number" ? "number" : "text"}
          value={String(value ?? "")}
          placeholder={field.placeholder}
          onChange={(event) =>
            onChange(
              field.kind === "number" ? Number(event.target.value) : event.target.value
            )
          }
        />
      )}
    </div>
  );
}
