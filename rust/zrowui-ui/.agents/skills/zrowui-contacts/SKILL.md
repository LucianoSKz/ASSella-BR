---
name: zrowui-contacts
description: The address book of a phone in a zrowui app in Blood. Covers picking a person on the screen of the system without a permission (PickContact), searching by name, number or e-mail (FindContacts), adding a person (AddContact), hearing of changes, the use "contacts" in zrowui.pack.json, and how iOS and Android differ. Use when an app on iOS or Android has to know, find or keep a person. For permissions in general and other parts of the device see zrowui-abilities, for the calendar zrowui-calendar.
---

# The address book

Name it in `mobile.uses` of `zrowui.pack.json`, with the reason the person reads. All three asks need the key, `FindContacts` alone needs the permission, too:

```json
"uses": { "contacts": "Finds the person an agent should write to." }
```

## Which ask

| The app wants | Ask | Permission |
| --- | --- | --- |
| one person, now and then | `PickContact { many: false }` | none |
| several at once | `PickContact { many: true }` | none |
| suggestions while somebody types | `FindContacts { text, limit }` | `Contacts`: the first one brings up the question |
| to give a person to the address book | `AddContact { contact }` | none |

Start with `PickContact`. A search is worth its question only where the person types a name.

```blood
@derive(Copy, Eq, Show)
enum Msg { Pick, Type, Keep }
struct State { text: str, people: Vec<zrowui_host.Contact>, blocked: bool, search: u64 }

fn update(mut s: State, move m: Msg, ev: zrowui_ui.UiEvent, mut desk: zrowui_host.Desk) {
    match move m {
        .Pick => { let _ = desk.ask(.PickContact { many: false }) },
        .Type => { s.text = ev.value.clone(); s.search = desk.ask(.FindContacts { text: s.text.clone(), limit: 20u32 }) },
        .Keep => {
            let c = zrowui_host.Contact.new("Vera", "Example")
            c.phones = [zrowui_host.Labeled { label: "mobile", value: "+1 555 010 0199" }]
            let _ = desk.ask(.AddContact { contact: move c })
        },
    }
}

fn system(mut s: State, move e: zrowui_host.SystemEvent, mut desk: zrowui_host.Desk) {
    match move e {
        .Answer { id, reply: .Contacts { contacts } } => if id >= s.search { s.people = contacts },      // an answer to an earlier letter is old
        .Answer { id: _, reply: .Denied } => { s.blocked = true; let _ = desk.ask(.ReadPermission { of: .Contacts }) },
        .Permission { of: .Contacts, state } => s.blocked = !state.allows(),                             // changed in the settings
        .ContactsChanged => s.search = desk.ask(.FindContacts { text: s.text.clone(), limit: 20u32 }),
        _ => {},
    }
}
```

A change of the permission is only told of one that was read: hence `ReadPermission` after a no. Offer `OpenSettings` then, and keep `PickContact`, which goes on working.

## What a `Contact` has

`id`, `name` as the system writes it, `given`, `family`, `company`, `phones` and `emails` (`Labeled`, the label in the language of the device), `picture`.

- `picture` is the path of a small picture in the cache. It stays for a day after it was last given out; copy it to keep it.
- What is empty may only be unknown. Check `phones.is_empty()` before you write to somebody.

| `PickContact` | It gives |
| --- | --- |
| iOS | everything, one person or many |
| Android 17 and later | everything, one or many (100 at most) |
| Android before, without the permission | `name` and the one number that was tapped; only people with a number are shown; `many` picks one |
| Android before, with the permission | everything of one person |

## Search

- Parts of the name in any order, without regard to capitals and accents; a part of an e-mail address; a number written in any way, with or without the code of the country. An empty `text` finds all, in the order of the address book.
- It runs beside the interface, one search after the other, so ask with each letter. The first one reads everybody, which can take seconds for ten thousand people; the next ones are quick until somebody changes the address book.
- Give a `limit` as large as the list you show: each person beyond it costs time, too.
- `Limited` (iOS 18 and later): the person shares only some people, and only those are found. `AskPermission` does not ask again; `OpenSettings` leads to where more are chosen.
- `ContactsChanged` comes after the first `FindContacts`, half a second after the last of many changes (a long sync that pauses gives several), also for a person that `AddContact` added.

## Add somebody

`AddContact` opens the editor of the system with your fields and `picture` filled in; the person may change all of it. `Done` says that it was saved, `Cancelled` that it was left. Neither system asks for a permission, and it works after a no, too. iOS shows one screen of the address book at a time: a second ask gets `Failed`.

- `given` and `family` win over `name`. An empty label becomes a plain one of the system.
- What was saved is not told: look for it with `FindContacts`. With `Limited` a person added this way is among those you see.

## Try it

- iOS: the simulator has a few people. `xcrun simctl privacy <udid> grant|revoke|reset contacts <app id>`; `grant contacts-limited` gives `Limited`.
- Android: the emulator starts empty. `adb shell content insert --uri content://com.android.contacts/raw_contacts --bind account_type:n: --bind account_name:n:`, then a row in `content://com.android.contacts/data` for each part, or `AddContact`.
- `PretendHost`: `phone.person_says(.Contacts, .Blocked)`, `phone.will(.Contacts, .Contacts { contacts: [..] })`, `phone.tell(.ContactsChanged)`.

`app/phone_demo/contacts.blood` has all of it.
