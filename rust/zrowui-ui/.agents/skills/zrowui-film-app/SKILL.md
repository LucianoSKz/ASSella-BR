---
name: zrowui-film-app
description: Film a zrowui application for a video made with pkg/film. Use for the scripted scenario, the track of what happens in it, mock data, how the pointer looks and what a press, drag or trail shows, key caps, and the camera that zooms into the filmed window.
---

# Filming the application

The app needs two headless modes on the same scenario:

1. **Frames**: raw RGBA to stdout, every frame, nothing else on stdout. Without a pointer: the film draws it.
2. **Track**: rows `frame<TAB>kind<TAB>text<TAB>note` to stdout, no frames.

| kind | text | note |
|---|---|---|
| `size` | `1440 810`, points | frames a second |
| `pointer` | `x y` | `down` while pressed |
| `caption` | a mark: `drag` | |
| `key` | `cmd+z`, `cmd+click` | |
| `sound` | a cue: `press` | `recording gain side` |
| `box` | id of an element | `x y w h` |
| `end` | | |

```blood
let track = read_track(program, ["--film", "demo.json", "--track"])?
track.say("drag", "Drag it in", "Hold over a folder and it opens")   // the film's words for the mark
film.clips = [Clip.of_program("app", program, ["--film", "demo.json", "--clip", "2"], 2.0f32, move track)]
```

`Clip.of_video` takes a file instead of a program.

## Scenario

- Moves by hand's speed: 25 to 35 frames across a list, 10 to 25 frames of rest after each result.
- Lift the fingers after a swipe (`WHEEL_PHASE_ENDED`) while they still move, or the app waits for them and the film shows a stop.
- Set the clock of every view, also of what is behind: a date of 1970 shows on film.
- Match the scenario `fps` to the film `--fps` so the app does not render dropped frames. Build both the app and the film runner with `--release` for final 2x renders.
- Something looks wrong on film? It mostly is wrong in the app. Step through the frames, fix the app, not the film.

## Pointer

```blood
let p = PointerLook.arrow(1.25f32)
p.press = .Spot            // .Ring (default), .Spot, .None
p.color = rgb(255u8, 214u8, 180u8)
p.hold = 15.0f32           // a disc under it during a drag, 0 none
p.trail = 0.16f32          // seconds of its way it leaves behind, 0 none
p.idle = 1.2f32            // goes away when it rests so long, 0 stays
```

`reach` and `seconds` are of the press, `pressed` is its size while down. For another pointer put a picture into `film.pictures` and set `picture`, `box` and `tip`.

## A phone

An app of `PhoneStage` goes on `phone_view(screen, f.picture, PhoneLook.graphite())` with `finger_view(screen, f, track, FingerLook.soft())`
over it; `screen = Window.phone(cw, ch, w, h, 55.0f32)`. Leave `chrome.finger` off in the stage: one mark, the film's. Island, status bar and
keyboard are in the clip already. Keep the screen 1:1 with the clip (`Film.new(540, 960)` at scale 2, `--scale 2` for the stage) and do not
move the camera closer than the whole phone.

## Camera

`CameraMove { at, over, to: Camera { zoom, x, y } }`: `x`, `y` is the point of the app that comes to the middle. `Camera.wide()` goes back.
Take `at` from `track.time_of("mark", "drag")`, never a number: a longer scenario then moves the camera with it.
Zoom 1.3 to 1.6, moves of about a second, at most one for a caption. The thing that moves stays in the picture.

`keys_view(f, track, x, y, size)` shows the keys as they are pressed.
