---
name: zrowui-bluetooth
description: Bluetooth Low Energy in a zrowui app in Blood on iOS and Android, with the phone as the one that looks for devices. Covers looking for them, connecting, listing services and values (characteristics), reading, writing, watching, a lost connection, Bluetooth that is off or not allowed, and trying it without a device. Use when an app talks to a sensor, a lamp, a lock or another device near the phone. For permissions in general see zrowui-abilities, for tags held to the phone zrowui-nfc.
---

# Bluetooth Low Energy

Say what it is for in `zrowui.pack.json`; without the key every ask is `Unavailable`:

```json
"mobile": { "uses": { "bluetooth": "Finds the lamps in this room." } }
```

`desk.can(.Bluetooth)` says whether the phone has it. The first `BleScan` or `BleConnect` brings up the question. The phone cannot be the device that others find, and classic Bluetooth (headsets, keyboards, serial ports) is not here.

## From the scan to a value

```blood
let _ = desk.ask(.BleScan { services: ["180f"] })             // `Done`; an empty list finds every device
.BleFound { peer } => ..,                                     // `id`, `name`, `rssi`, `services`: the same `id` again when something changed, at most once a second
let _ = desk.ask(.BleStopScan)                                // before connecting: a phone that looks connects badly
let _ = desk.ask(.BleConnect { peer: peer.id.clone() })       // `Done`, or `Failed` after 10 seconds
let _ = desk.ask(.BleServices { peer: peer.id.clone() })      // `BleServices { services, quiet_max }`

let at = zrowui_host.BleAt { peer: peer.id.clone(), service: "180f", value: "2a19" }
let _ = desk.ask(.BleRead { at: at.clone() })                 // `Bytes`
let _ = desk.ask(.BleWatch { at: at.clone(), on: true })      // `Done`, then `SystemEvent.BleValue { at, bytes }`
let _ = desk.ask(.BleWrite { at: at, bytes: [1u8], quiet: false })   // `Done` when the device has it
.BleLost { peer, why } => ..,                                 // the end of every connection; `why` is empty after `BleDisconnect`
```

- Ask as much as you like at once: the asks of one device go to it one after the other. All of them are answered, also when the connection goes.
- Keep in the state what is connected and drop it at `BleLost`, not at the answer to `BleDisconnect`. What was watched has to be watched again after a new connection.
- `BleServices` is needed only to show what there is. An app that knows its UUIDs reads right after `BleConnect`.
- UUIDs come out in lower case, those of the standard as four digits (`"180f"`), and are taken in every form. Compare one that you did not get from here with `zrowui_host.ble_uuid(s)`.

## What an ask answers

| Reply | Means |
| --- | --- |
| `Denied` | the person said no: offer `OpenSettings`. Never said for Bluetooth that is off |
| `Failed` | Bluetooth is off (`SystemEvent.BleState { on: false }` came before it), the device did not answer, is not connected, or refused; `why` is for the log |
| `Missing` | the device has no such value; from `BleConnect`: iOS does not know this `id`, or it is not an address on Android, where one that is just not near is `Failed` |
| `Cancelled` | taken back by `BleDisconnect` or `BleStopScan`, or another scan took its place |

- `BleState` comes with the first scan or connection and with each change. Off ends the scan and the connections, and nothing goes on by itself: ask again at `on: true`.
- A device that does not answer for 30 seconds is let go: the rules of Bluetooth allow nothing after that.

## Writing much

A write has at most 512 bytes. With `quiet` the device does not confirm, which is several times faster, and one takes at most `quiet_max` bytes. Cut the data into such pieces and send the next one at `Done`, or some ten at once: `Done` comes when the phone has room again. The end of it needs a value that the device confirms, or that tells how much came. A write that is too long is `Failed` and nothing of it is sent.

## Limits

| | iOS | Android |
| --- | --- | --- |
| `peer.id` | a number of this phone; works after a restart without a scan | the address. After a restart scan first: the system has forgotten what kind of address it is |
| Allowed by | "Bluetooth" | "Nearby devices" from Android 12 on; before, the exact location, which must be switched on too |
| Off the screen | a scan rests. The app is stopped after some seconds, the connection stays and what came is told on return | a scan rests. The connection stays while the process lives |
| Scans | | after five in 30 seconds the next one is `Done` and finds nothing until the 30 seconds are over: do not stop and start one for each device |

Many devices change their address every quarter of an hour, so an `id` of a stranger is not for keeping. Pairing is a window of the system: it comes with the first ask that needs it.

## Try it without a device

- Tests: `PretendHost` with `phone.will(.Bluetooth, reply)`, `phone.tell(.BleFound { .. })`, `phone.person_says(.Bluetooth, .Blocked)`.
- The simulator of iOS has no Bluetooth and `can` says so. Started with `SIMCTL_CHILD_ZROWUI_TEST_BLUETOOTH=1 xcrun simctl launch <udid> <app>` it has three made-up devices, of which one never answers and the lamp goes away when `bye` is written to it. `=denied` is a person who says no, `=off` Bluetooth that comes on after 15 seconds.
- The emulator of Android has a virtual radio. `pip install bumble grpcio protobuf` in a venv, and a device written in Python is seen by the emulator: `open_transport("android-netsim")`, `Device.from_config_with_hci(..)`, `add_services`, `start_advertising`.
- What neither has: distance, other phones in the same band, pairing windows. Try those on a phone.

`app/phone_demo/bluetooth.blood` is a page with all of it.
