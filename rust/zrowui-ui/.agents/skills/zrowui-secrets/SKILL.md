---
name: zrowui-secrets
description: Keep a password, token or API key of a zrowui app in the store of the system with pkg/secrets, one API for the Keychain of macOS and iOS, the Credential Manager of Windows, the Secret Service of Linux and the Keystore of Android. Covers get, set and delete, the errors and what to do with each, the worker it needs, sharing entries with HostAsk.SecretSet, limits, and tests without a real store. Use when an app should remember a login or a key, or when secrets are gone, denied or unavailable. For secrets behind Face ID or a fingerprint see zrowui-abilities.
---

# Secrets

```blood
provide { zrowui_secrets.SecretsC, zrowui_secrets.Secrets.System("com.example.mail") } {
    zrowui_secrets.Secrets.set("token", "Mail: sign-in", std.bytes.of_str(token))?   // name, label for the person, bytes
    let found = zrowui_secrets.Secrets.get("token")?                                 // Option<Vec<u8>>; .None: nothing there
    let there = zrowui_secrets.Secrets.delete("token")?                              // false: there was none
}
```

`package.blood`: `Dep { name: "zrowui_secrets", allow_ffi: true }`.

## Always from a worker

A call may wait for the person for minutes. Make it a request of a `zrowui_lane.Lane` and provide `Secrets.System` in the worker, as in `app/guide_examples/secrets.blood`. On the thread of a window a debug build answers `Failed` and says so on stderr; on Android a release does too.

## Ask when the secret is needed, not at the start

On Linux `get` of a name that does not exist asks the person to unlock a locked keyring (as after an automatic login), because only then is "nothing there" true. An app that looks for a token at its start shows that question to people who never kept one. Ask when they do what needs the token, or note in your settings that there is one and look only then.

## Errors

| Error | Means | Do |
| --- | --- | --- |
| `.None` (no error) | nothing there; on Android also when the key of the Keystore is gone, as after a move to another phone | ask for the secret |
| `Denied` | it is there, and locked, refused, of another program, or kept with `guarded` | say so; never take it for "nothing there", never write a new one in its place |
| `Unavailable` | no store: Linux without a Secret Service, Android before the first unlock | say so; ask again next time, or take `Secrets.Memory` and tell the person |
| `TooLarge` | over 32,768 bytes | keep a key here and the data, sealed with it, in a file |
| `BadName` | app over 256 bytes, name or label over 1,024, one of the first two empty, a control character, or a `/` in the app | fix the code |
| `Failed { why }` | anything else; `why` is the code of the system | log it, it holds nothing private |

The package never falls back to a file or to memory by itself.

## Rules

- The app is the id from `zrowui.pack.json`. With it `Secrets.get` finds on iOS and Android what `HostAsk.SecretSet` kept without `guarded`, and `HostAsk.SecretGet` what is kept here.
- Never put a secret into a log, an error or an argument. `zrowui_secrets.wipe(mut bytes)` after use.
- `available()` asks nobody and promises nothing: handle the error of the call itself.
- There is no list of entries, no cache and no sync. Keep the names in your settings.
- Tests: `Secrets.Memory(.None)`; `Secrets.Memory(.Some(.Denied))` makes every call fail. Never test against your own keyring. The real stores are tried by `pkg/secrets/keychain_tests.blood` (a keychain file of its own), `tools/linux/secrets_check.sh` (a bus and keyring of its own) and `zrowuicheck://secrets/round` of `app/phone_check`.
- macOS may ask the person: to unlock a locked keychain, and whether the app may use an entry that a program with another signature made. The call waits for the answer; a refusal is `Denied`. Sign the app the same way each time and the second question does not come.
