---
name: zrowui-nfc
description: Read and write NFC tags from a zrowui app in Blood on iOS and Android. Covers NfcRead, NfcWrite and NfcStop, records of text, links, MIME types and your own types, NFC that is switched off, locked, small and blank tags, the entitlement and signing of a real iPhone, and a made-up tag for the simulator and the emulator. Use when an app should read or write a tag, a sticker or a card held to the phone. For permissions and the other parts of a phone see zrowui-abilities, for devices that talk by radio over a distance zrowui-bluetooth.
---

# NFC tags

An ask waits until somebody holds a tag to the phone, once. There is no permission. The app names the part in `mobile.uses`:

```json
"uses": { "nfc": "Reads the tag on a door to open its page." }
```

## Read and write

```blood
.Read => s.waits = .Some(desk.ask(.NfcRead { hint: "Hold the phone to the tag", done: "Read" })),
.Write => s.waits = .Some(desk.ask(.NfcWrite { hint: "Hold the phone to the tag", done: "Written", records: [
    .Uri { uri: "https://example.com/door/7" },
    .Text { text: "Door 7", language: "en" },
    .Mime { mime: "application/json", bytes: std.bytes.of_str("{\"door\":7}") },
    .Other { kind: "example.com:door", bytes: [7u8] },            // your own type: domain, colon, name
] })),
.Cancel => { let _ = desk.ask(.NfcStop) },                        // the one that waits is answered `Cancelled`

fn system(mut s: State, move e: zrowui_host.SystemEvent, mut desk: zrowui_host.Desk) {
    let .Answer { id, reply } = e else { return }
    if s.waits != .Some(id) { return }
    s.waits = .None
    match move reply {
        .Nfc { tag } => for r in tag.records { if r is .Uri { uri } { s.open(uri) } },
        .Denied => s.note = "NFC is switched off",
        .Failed { why } => s.note = why,
        _ => {},                                                  // `Cancelled`
    }
}
```

| Answer | When |
| --- | --- |
| `Nfc { tag }` | `id` (hexadecimal), `writable`, `room` in bytes, `records`. After a write they are the new ones |
| `Cancelled` | the person closed the sheet, the app left the screen, `NfcStop`, a second ask, or a minute without a tag |
| `Denied` | Android: NFC is switched off, and still was after the system had offered the switch. The ask brings that up by itself |
| `Failed` | the tag is locked, too small or cannot hold records, or it was taken away and did not come back |
| `Unavailable` | no radio (every iPad, many Android tablets), or no `nfc` in `mobile.uses`. Ask `desk.can(.Nfc)` and show no button |

- Show "hold the phone to the tag" and a way to cancel while an ask waits. iOS lays its sheet with `hint` over the app; Android shows nothing at all.
- A tag that is taken away too soon does not end the ask: it goes on when the tag is back. After a `Failed` write the tag may hold half of it: write again.
- `records: []` empties a tag. A write replaces everything; to add a record, read first.
- Nothing on a tag is a secret or a proof: anybody reads, copies and rewrites it, `id` too, and some cards have another `id` each time. Check a link before you open it.
- A broken record arrives as `Other` with its bytes and never spoils the others. A smart poster is `Other { kind: "Sp" }`.
- Usual stickers have 137 (NTAG213), 492 (NTAG215) or 868 (NTAG216) bytes of `room`. A record costs some 4 to 8 bytes beside its contents.

## The two systems

| | iOS | Android |
| --- | --- | --- |
| A blank tag that was never prepared | cannot be written: `Failed`. Stickers sold as NDEF are prepared | is prepared by the write; `room` is 0 until it is read again |
| FeliCa (type 3) | not found | read and written |
| Several tags at once | waits until one is left | takes the one the radio picks |
| Why it failed | in the sheet too, in English | only in the answer |

A tag does not start the app and tells it nothing while no ask waits: it is then the system's, which may offer the link on it.

## A real iPhone

The bundle has to be signed with the entitlement below, and a profile whose identifier has "NFC Tag Reading" switched on in the developer account. Without them every ask is `Failed`, "Missing required entitlement". `NDEF` in this list is refused by the App Store.

```xml
<key>com.apple.developer.nfc.readersession.formats</key>
<array><string>TAG</string></array>
```

`zrowui pack ios` writes what belongs into the `Info.plist`: the reason, and the application of the NFC Forum for tags that are small computers.

## Without a tag

A made-up tag of 137 bytes lies in the simulator and the emulator, and keeps what is written until the app ends:

- iOS: `SIMCTL_CHILD_ZROWUI_TEST_NFC=1 xcrun simctl launch <udid> <app>`. There is no sheet.
- Android, a build of `zrowui run` (one of `pack` takes nothing from outside): `adb shell am start -n <app>/dev.zrowui.host.HostActivity --es args "--test-nfc=1"`.
- Instead of `1`: `locked`, `lost` (taken away the first time), `none`, and on Android `off` (the switch).

In a test `phone.will(.Nfc, .Nfc { tag: tag })` on a `PretendHost` answers both asks; without it they are `Cancelled`.

`app/phone_demo/nfc.blood` has a whole page.
