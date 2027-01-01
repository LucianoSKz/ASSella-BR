---
name: zrowui-abilities
description: What a zrowui app in Blood asks of a phone, and what the person allows. Covers permissions (read, ask, hear of a change), the live camera inside a view, recording sound, speech to text, the location, mobile.uses in zrowui.pack.json, HostAsk and SystemEvent, and PretendHost for tests in which the person says no. Use when an app on iOS or Android needs the camera, the microphone, a place, photos, notices or another part of the device. For motion, contacts, the calendar, Bluetooth and NFC see zrowui-sensors, zrowui-contacts, zrowui-calendar, zrowui-bluetooth and zrowui-nfc, for the tray and badges of a computer zrowui-tray.
---

# Abilities of a phone

An app asks with a `HostAsk` on the `desk` that `update` and `system` get. The answer comes later, as `SystemEvent.Answer` with the number that `ask` gave. The same code runs on iOS, Android, macOS, Windows and Linux; an ability that a platform does not support is answered `Unavailable`.

## Files, folders and reveal

- `PickFile { types, many }` opens the system file chooser on macOS, Windows, Linux (`org.freedesktop.portal.FileChooser`), iOS and Android. `types` accepts MIME types or `.ext` extensions.
- `PickFolder { start, can_create }` picks a directory on macOS, Windows, Linux and iOS (`Files` with one entry whose `mime` is `"inode/directory"`, or `Cancelled`). On Android it answers `Unavailable`.
- `SaveFile { name, start, types }` picks a destination path to write to on desktop (`Ability.SaveFile`); on mobile use `Share { files }` to export a file.
- `RevealFile { path }` highlights a file or folder in Finder, Explorer or the Linux file manager (`Done`, or `Missing`; `Ability.RevealFile`).
- For recursive directory watching on desktop use Blood's `watch` package (`blood pkg add watch`) on a `Lane` worker rather than `HostAsk`.

## Say what it is for

Each part of the device that belongs to the person is named in `mobile.uses` of `zrowui.pack.json`, with the reason the person reads:

```json
"uses": { "camera": "Reads the code that pairs this phone.", "exact_location": "Shows an agent where you are." }
```

| Key | Allows |
| --- | --- |
| `camera`, `microphone` | the camera, the microphone |
| `speech` | speech to text; needs `microphone` beside it |
| `location`, `exact_location` | about where the device is; the exact place |
| `photos`, `photo_library` | saving into the library; reading it. `PickPhoto` needs neither |
| `notifications`, `push`, `face_id`, `local_network` | notices, messages from a server, the owner of the device, the local network |
| `motion`, `contacts`, `calendar`, `bluetooth`, `nfc` | each has a skill of its own: `zrowui-sensors`, `zrowui-contacts`, `zrowui-calendar`, `zrowui-bluetooth`, `zrowui-nfc` |

Without its key an ask is answered `Unavailable` and the log names the key; it never ends the app. `zrowui run` and `pack` warn about an ask in the code whose key is missing.

## Permissions

Every ask that needs a permission brings up the question by itself and answers `Denied` when the person says no. To know before, or to ask at a better moment:

```blood
let _ = desk.ask(.ReadPermission { of: .Camera })     // no question
let _ = desk.ask(.AskPermission { of: .Camera })      // the question, when there is one

fn system(mut s: State, move e: zrowui_host.SystemEvent, mut desk: zrowui_host.Desk) {
    match e {
        .Answer { id: _, reply: .Permission { of, state } } | .Permission { of, state } => s.know(of, state),   // the answer, or a change made in the settings
        _ => {},
    }
}
```

| `PermissionState` | What to do |
| --- | --- |
| `Unasked`, `Denied` | `state.can_ask()`: say why, then ask. `Denied` is only on Android, which asks a second time |
| `Allowed`, `Limited` | `state.allows()`: go on. `Limited`: some photos or people, about where the device is, quiet notices, a calendar that only takes new events |
| `Blocked` | only the settings change it: offer `OpenSettings` |
| `Forbidden` | the device allows nobody (a parent, its owner, location switched off): do without |
| `Unavailable` | not here, or not in `mobile.uses`: do not show the feature |

- Hide what cannot be: `desk.can(.ScanCode)`, `screen.caps.can(..)` in a view.
- A permission that is taken away in the settings ends the process on both systems. Read what matters at the start and do not keep it.
- Android cannot tell "never asked" from "the question was dismissed": both are `Unasked`.

## A photo or a video

`TakePhoto` and `TakeVideo { max_s: 10.0 }` open the camera screen of the system. The answer is `Files` with one file, as from `PickPhoto`: `path`, `name`, `mime`. It lies in the cache of the app; move it away if it has to stay. `SavePhoto { path }` puts a copy into the photo library (use `photos`), a picture or a video by the ending of its name. `Cancelled` when the person went back.

## The camera inside a view

```blood
// view: a node like a picture. Its style clips and rounds it, and what comes after it in the layout can lie over it.
zrowui_ui.camera_view<Msg>(zrowui_host.Camera { torch: s.light, zoom: s.zoom, codes: true, ..zrowui_host.Camera.back() },
    Style.new().height(320.0f32).border_radius(24.0f32)).with_key("camera").on_click(.Sharpen)

// update
.Sharpen => { let _ = desk.ask(ev.camera_focus()) },         // the tapped point; `Unavailable` for a camera that cannot
.Shoot => { let _ = desk.ask(.CameraPhoto) },                // `Files` with one JPEG

// system
.Camera { state: .Running { w, h, zoom_max, torch } } => ..,  // show only the buttons that do something
.Camera { state: .Stopped { why } } => ..,                    // `Gone`, `Denied`, `Unavailable`, `Interrupted`, `Failed`
.Code { text } => ..,                                         // a QR code, once
```

- It runs while the node is mounted and the app is on the screen, asks for the permission by itself, and goes on by itself after a call or once the settings allow it. Take the node out to stop it.
- It fills its box, cut at the sides, upright in every orientation, the front side as in a mirror. One camera at a time: of two views both show the same.
- The pictures stay on the GPU. An app that reads them sets `frames` to the longer side of the copies it wants, and calls `zrowui_host.next_camera_frame(after, timeout_ms)` in a worker (`zrowui-lane`), never in `update`: it waits. Copies are only made while somebody waits.
- A photo may say in its EXIF which way up it stands, as those of every phone.
- `screen.caps.can(.LiveCamera)`: the simulator of iOS has none. Started with `SIMCTL_CHILD_ZROWUI_TEST_CAMERA=1 xcrun simctl launch <udid> <app>` it shows a test picture. The emulator of Android has a room to look at.

## The microphone

```blood
let _ = desk.ask(.RecordSound { max_s: 60.0 })                                   // `Files` with one .m4a when it ends
let _ = desk.ask(.Listen { language: "", device_only: false, max_s: 60.0 })      // `Text` when the person stops speaking; empty when nobody spoke
let _ = desk.ask(.StopSound { keep: true })                                      // ends either; `keep: false` answers it with `Cancelled`

.Sound { state: .Level { level, seconds } } => ..,       // 0 to 1, for a meter
.Sound { state: .Interrupted } => ..,                    // a call has the microphone; `.Resumed` when it is back
.Heard { text } => ..,                                   // all the words so far; the last ones may still change
```

- One at a time. Leaving the app ends it and keeps what there is.
- During a call the file waits on iOS and has silence on Android. `Listen` ends with the words it has.
- **`device_only: false` may send the voice over the network, and nothing tells the person or the app.** The device is tried first. If it has no speech to text, or not in this language, the sound goes to Apple, or on Android to the speech service of the phone (often Google). `device_only: true` answers `Unavailable` instead: use it unless the app says beforehand where the voice goes.
- Which one it was stands in the log on Android (`zrowui run android <package> --logs`): `speech to text: on the device`. iOS ends what goes to Apple after a minute.
- Not every service of Android says how loud it is while it listens.
- The simulator of iOS takes the microphone of the computer. Started with `SIMCTL_CHILD_ZROWUI_TEST_SPEECH=<sound file>` it hears that file.

## Where the device is

`Locate { exact: false }` answers `Location { at }` once: `latitude`, `longitude`, `within_m`, `at_ms`. `WatchLocation { exact: true }` sends `SystemEvent.Location` as the device moves while the app is on the screen, until `StopLocation`.

- `exact: true` needs the use `exact_location`, and the person may still allow only about where it is (`Limited`, `within_m` of some kilometres). Nothing exact is given to an app that has only `location`, and Android then tells of a new place every ten minutes at most.
- `Failed` when nobody knows, as in a cellar, after some 20 seconds at most.

## Test it without a phone

`PretendHost` answers as a system would (`PretendHost.phone()` for mobile, `PretendHost.desktop()` for desktop file dialogs and reveal):

```blood
let phone = zrowui_host.PretendHost.phone()
let desk = phone.desk()
phone.person_says(.Camera, .Blocked)                              // what the person answers; `.Allowed` if nothing is said
phone.will(.ScanCode, .Text { text: "pair-7" })                   // what an ask gets once it is allowed
update(mut s, .Scan, ev, mut desk)
for e in phone.turn(mut desk) { system(mut s, e.clone(), mut desk) }
phone.set(.Camera, .Allowed)                                      // changed in the settings: the next turn tells
```

`phone.uses = zrowui_host.uses_of([.Camera])` tries it with less in `mobile.uses`, `phone.caps` with a smaller device, `phone.tell(event)` says what the system says by itself, `phone.asked` is all that was asked.

`app/phone_demo` shows each of them on a real phone.
