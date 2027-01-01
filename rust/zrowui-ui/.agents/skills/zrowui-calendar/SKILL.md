---
name: zrowui-calendar
description: The calendar of a phone from a zrowui app in Blood. Covers putting an event into it through the editor of the system without a permission (AddEvent), reading, saving, moving and deleting events (ReadEvents, SaveEvent, DeleteEvent), events that repeat, whole days and time zones, and CalendarChanged. Use when an app on iOS or Android plans, shows or changes appointments. For permissions as such see zrowui-abilities, for a notice at a time without the calendar too.
---

# The calendar

`mobile.uses` in `zrowui.pack.json` names it, with the reason the person reads. Without it every ask here is `Unavailable`.

```json
"uses": { "calendar": "Puts the time of a release into your calendar." }
```

| To | Ask | Answer |
| --- | --- | --- |
| let the person add one | `AddEvent { event }` | `Done`, `Cancelled`; no permission |
| show them | `ReadEvents { from_ms, until_ms }` | `Events { events }`, the earliest first |
| add or change one | `SaveEvent { event }` | `Text` with its id, `Missing` |
| delete one | `DeleteEvent { id }` | `Done`, `Missing` |

Take `AddEvent` when it is enough: the person sees what is added, chooses the calendar, and is not asked for all of their events.

```blood
fn plan(now: i64, mut desk: zrowui_host.Desk) {
    let e = zrowui_host.CalendarEvent { place: "Room 4", remind_min: .Some(10u32), ..zrowui_host.CalendarEvent.new("Review", now + 3_600_000i64, now + 7_200_000i64) }
    let _ = desk.ask(.AddEvent { event: move e })
}

fn week(mut desk: zrowui_host.Desk) { let _ = desk.ask(.ReadEvents { from_ms: desk.unix_ms, until_ms: desk.unix_ms + 604_800_000i64 }) }

fn hour_later(e: zrowui_host.CalendarEvent, mut desk: zrowui_host.Desk) {
    let _ = desk.ask(.SaveEvent { event: zrowui_host.CalendarEvent { begin_ms: e.begin_ms + 3_600_000i64, end_ms: e.end_ms + 3_600_000i64, ..e.clone() } })
}

// system
.Answer { id: _, reply: .Events { events } } => s.events = events,
.CalendarChanged => week(mut desk),      // what was read last is not true any more: read it again
```

## Times

- `begin_ms` and `end_ms` are moments since 1970. The engine has no time zone for an app: `(begin_ms / 60_000 + ahead_min)` is the minute on the clock of the device, 1440 to a day.
- `all_day`: from the begin of the first day to the begin of the day after the last, in the time zone of the device. That may be 23 or 25 hours: never count days by dividing. To save tomorrow as a whole, give any time of tomorrow as begin and end.
- `ReadEvents` takes 1460 days at most, else `Failed`.

## Events that repeat

- `ReadEvents` has one entry for each time, each with its own id. `SaveEvent` and `DeleteEvent` with it change this time alone. `SaveEvent` answers with a new id for it, which then is an event of its own: `series()` is `None`.
- `e.series()` is the id of all the times. `DeleteEvent` takes all of them away (on Android a time that was changed on its own before may stay); `SaveEvent` changes title, place, notes and reminder and leaves the times. Ask the person which of the two they mean.
- An app cannot make one that repeats, except through `AddEvent`, where the person chooses it.
- Keep no id for long: a sync may give an event another one. `Missing` then: read again.

## What differs

| | iOS | Android |
| --- | --- | --- |
| `AddEvent` | `Done` when it was saved | the same once the app may read the calendar; before that `Done` only says that the editor is closed |
| In it | all fields but `calendar` | no `remind_min`, no `calendar` |
| `Limited` | the person allows only adding: `SaveEvent` of a new one works, the rest is `Denied`, after a second question that iOS brings up once | does not come |
| No calendar | hardly ever | a device without an account: `SaveEvent` of a new one is `Missing`. Say that a calendar has to be added |

- `Failed` when a calendar can only be read (birthdays, one that is subscribed to), or when the end is before the begin.
- `remind_min` is the first reminder. Changing it replaces all of them; saving it unchanged keeps the others. `None` also stands for one that comes after the begin, such as at nine on a whole day.
- `calendar` is a name to show. It counts only for a new event; `Missing` when there is none with it.
- `CalendarChanged` comes after a `ReadEvents`, when its answer would be another one now. Not for what the app itself saved: change your own list with the answer, or read again.
- `min_ios` below 17: `AddEvent` asks for the permission too.

## Try it

- Simulator of iOS: it has a calendar and birthdays. `xcrun simctl privacy <udid> grant|revoke|reset calendar <app id>`; "Add Events Only" is in the settings under Privacy & Security, Calendars.
- Emulator of Android without an account has none. Make one:

```sh
adb shell "content insert --uri 'content://com.android.calendar/calendars?caller_is_syncadapter=true&account_name=local&account_type=LOCAL' --bind account_name:s:local --bind account_type:s:LOCAL --bind name:s:Work --bind calendar_displayName:s:Work --bind calendar_color:i:255 --bind calendar_access_level:i:700 --bind ownerAccount:s:local --bind sync_events:i:1 --bind visible:i:1"
```

- In a test `phone.will(.Calendar, .Events { events: [..] })` answers every ask of the calendar that is allowed, `phone.person_says(.Calendar, .Blocked)` is a no, `phone.tell(.CalendarChanged)` a change.

`app/phone_demo/calendar.blood` has all of it.
