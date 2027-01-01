---
name: zrowui-glance
description: What a zrowui app in Blood shows on a phone outside of its window. Covers live activities (lock screen and Dynamic Island of iOS, a notice that stays on Android), home and lock screen widgets, their buttons that work while the app is closed, mobile.live and mobile.widgets in zrowui.pack.json, and how to look at them in a simulator. Use when work that goes on, its progress or a question should be seen without opening the app. For plain notices and permissions see zrowui-abilities.
---

# Outside of the window

The app fills in a struct; the looks are templates of the engine (SwiftUI on iOS, `RemoteViews` on Android). No Swift and no XML is written, and `zrowui run` and `pack` build the extension.

## Say that it is there

```json
"mobile": {
  "live": true,
  "tint": "#3D6BFF",
  "widgets": [{ "id": "waiting", "title": "Waiting for you", "about": "The agents that ask for something.", "sizes": ["small", "medium", "large", "lock"] }]
}
```

The person picks a widget by `title` and `about`, and sees them in it until the app has filled it. Without its key the ask is answered `Unavailable`; ask `desk.can(.Live)`, `desk.can(.Widgets)`.

## Work that goes on

```blood
let l = zrowui_host.Live.new("run-7", "Move the parser", "Wants to run a command", .Asks)
l.detail = "git push origin spans"
l.since_ms = started_ms                      // since 1970; the clock runs by itself. Now is `desk.unix_ms`
l.place = "chat/7"
l.actions = [zrowui_host.LiveAction { destructive: true, ..zrowui_host.LiveAction.new("deny", "Deny") }, zrowui_host.LiveAction.new("allow", "Allow")]
l.alert = true                               // aloud: only when the person has to do something
let _ = desk.ask(.LiveShow { live: move l }) // the first shows it, each later one with this id changes it
let _ = desk.ask(.LiveEnd { id: "run-7", keep_s: 60.0f64 })
```

| `LiveState` | When |
| --- | --- |
| `Busy` | it works; give `progress` (0 to 1) if it is known |
| `Asks` | the person has to answer: up to two `actions` |
| `Done`, `Failed`, `Paused` | the clock stops; follow with `LiveEnd { keep_s }` |

- `Cancelled`: the person has put it away. Do not show it again under another id; `LiveEnd` frees the id.
- `Denied`: they want none from this app. iOS asks on the lock screen by itself, Android asks for notices.
- iOS starts one only while the app is on the screen, and nothing changes in it while the system has stopped the app. Set `stale_after_s` to show it faded then. A server cannot change it yet.
- iOS ends one after eight hours, and takes about 4 KB.
- Android 16 and later puts it into the status bar.

## A widget

```blood
let c = zrowui_host.WidgetCard.new("waiting", "Waiting for you")
c.value = "2"                                // the small sizes show it large
c.note = "Nobody waits for you."             // stands there without rows
c.rows.push(zrowui_host.WidgetRow { place: "chat/7", actions: answers(), ..zrowui_host.WidgetRow.new("run-7", "Move the parser", "git push origin spans", .Asks) })
let _ = desk.ask(.WidgetSet { card: move c })
```

It stays until the next `WidgetSet`, also while the app does not run. Send it when the data changes, not by a timer: iOS redraws a widget only so many times a day while the app is away. The first rows are shown, as many as fit. `Missing` means no `mobile.widgets` has this `id`.

## A tap and a button

```blood
.Live { id, action, place } => ..,           // `action` is empty for a tap, which has opened the app: go to `place`
.Widget { id, row, action, place } => ..,    // `row` is empty for the card itself
```

- A button does not open the app. When it did not run, the system has started it without a window a moment ago: take what is needed from the event and the disk, not from the state.
- There is about a second for the answer, and `BackgroundBegin` for more. Show the new state with `LiveShow` and `WidgetSet` right there: the person looks at it.
- `guarded: true` wants the device unlocked first. Set it for what cannot be undone. A widget on the home screen of Android ignores it.

## A build for a real iPhone

The app and `Widgets.appex` in `PlugIns` are signed one after the other, the inner one first. Both need the entitlement `com.apple.security.application-groups` with `group.<app id>`, which has to exist in the developer account, and a profile each: the second identifier is `<app id>.widgets`. Without the group `WidgetSet` answers `Failed` and says so.

## Look at it

- iOS: `axe button lock` twice shows the lock screen, `axe tap -x 201 -y 28 --hold 1.5` opens the island; `xcrun simctl io <udid> screenshot --mask=black` has it in the picture. Put a widget up by holding the icon of the app; the gallery of the iOS 26 simulator is empty.
- After an install the system reads the buttons of the app for some seconds. Until then a press does nothing: `There is no metadata for ZrowPress` in the log.
- Android: `adb shell cmd statusbar expand-notifications`; `adb shell am kill <app id>` before a press tries it with the app closed.
- `PretendHost.tell(.Live { .. })` in a test is a press.

`app/phone_demo/glance.blood` has both.
