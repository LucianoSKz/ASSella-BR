# zrowui-ui

A native app in Blood on zrowui. The code is in `app/`.

- `blood run app` opens the window, `blood check` checks the types, `blood test` runs the tests.
- State goes through messages: `view` says how the state looks, `update` changes it.
- The guides are in `.agents/skills`. Start with `zrowui`, and load the one for the task before you begin. `llms.txt` is a short map.
- Look at what you made. A test presses the buttons without a window and saves `.shots/app.png`, see `zrowui-ui-testing`.
- Nothing on the main thread may wait. Files, network and processes go to a lane, see `zrowui-lane`.
- `zrowui install-skills --llms` brings the guides up to date after an update of zrowui.
