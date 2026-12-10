# Release notes

## 0.4.0.0

- Marketplace compliance: the action list is now 30 entries (the guideline ceiling); hidden entries stay registered and keep their UUIDs.
- The property inspector title uses the current product name.


## 0.3.0.0

- Action list: the inspector exposes 30 actions, the guideline's ceiling. The remaining actions stay registered, keep their UUIDs and keep working in existing profiles; they are hidden from the list because a general action covers them.
- Fix: the manifest lost `PropertyInspectorPath` when the Marketplace metadata was rewritten, so the property inspector never opened. Restored on the plugin and on all 31 actions.

## 0.2.0.0

- First Marketplace release: named **V-1-4K Remote**, DRM protection enabled (`SDKVersion: 3`),
  requires Stream Deck 7.1 or later and macOS 13 on Mac.
- New icon set: 256/512 plugin icon, 28/56 monochrome category icon, 20/40 monochrome icon for
  every action, and 144 px SVG key faces.
- Behaviour, settings and action IDs are unchanged.
