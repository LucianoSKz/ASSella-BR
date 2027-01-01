---
name: zrowui-film
description: Make a video in pure Blood with pkg/film, either a plain UI capture (window and pointer only, for showing how an interface looks or works) or a promo/release clip (with titles, captions, transitions, shaders and sound). Covers both modes, shots and timing, previewing, rendering, and which file (mp4, webm, webp, gif) goes where. Load zrowui-film-app, zrowui-film-graphics or zrowui-film-sound only for the part you work on.
---

# Making a film

The app plays its own scenario headless on made-up data. Its frames are a picture in a scene written in Blood.
No window, no real time: the same input gives the same frames. Needs Metal and `ffmpeg` in `PATH`.

Choose the mode first:

- **UI capture (default when asked to show how something looks or works):** window and pointer only (`window_view` + `pointer_view`), no title cards, no captions, no shaders, no music. If the app already writes a raw movie from its behaviour runner (for example `--behaviour <file> --film` or `--movie`), use that instead of adding a new promo scene.
- **Promo / release clip (only when explicitly asked for a promo, trailer, release clip, or social video):** title cards, captions, transitions, background shader, and sound.

| Working on | Load |
|---|---|
| The filmed app: scenario, track, pointer, keys, camera | `zrowui-film-app` |
| Titles, captions, transitions, grounds, shaders (promo only) | `zrowui-film-graphics` |
| Interface sounds, music, mixing (promo only) | `zrowui-film-sound` |
| Checking the interface itself | `zrowui-ui-testing` |

## Steps

1. **Pick the mode.** For a UI capture, skip titles, captions and music. For a promo clip, write one line for the idea and at most eight captions of up to five words (the first two seconds say why to look, 15 to 30 seconds in all).
2. **Film the app** and get its track.
3. **Write the scene** from the smallest film below (drop `title`, `ground_view`, `caption_view`, transitions and music for a UI capture). Time everything by marks of the track.
4. **Look at pictures**: `--sheet 16 --draft --out sheet.png`, then `--still 3.5 --out still.png` for every kind of shot.
5. **Render.** Use `--draft` for review or chat previews. It renders 1920x1080 at 30 fps (`h264_videotoolbox` on macOS, `libx264` `veryfast` elsewhere). For final 2x renders, build both the filmed app and the film runner with `--release`. Match the scenario `fps` to `--fps` so the app does not render dropped frames.
6. **Check the file**: `ffprobe` for size, frame rate, length and the audio stream, and a contact sheet of the file itself.

## Smallest film

```blood
fn scene(e: Look, film: Film, f: Frame) -> View<FilmMsg> {
    if f.name == "title" { return title_view(f, "Too many agents?", e.big, "", e.small, 0.1f32) }
    let track = film.clips[f.clip ?? 0u64].track
    let seen = Window.centred(f.w, 60.0f32, 1440.0f32, 810.0f32, 13.0f32).seen(track, camera_at(e.camera, f.clip_t))
    box_view<FilmMsg>(Style.new().size(f.w, f.h), [
        ground_view(f, "film-silk", e.ground),
        window_view(seen, f.picture, 1.0f32),
        pointer_view(seen, f, track, PointerLook.arrow(1.25f32)),
        caption_view(f, track, 910.0f32, e.line, e.note),
    ])
}

let film = Film.new(1920u32, 1080u32)
film.shots = [
    Shot.new("title", 1.9f32, Enter.cut()),
    Shot.new("window", track.seconds() + 0.7f32, Enter.tiles(0.9f32, 0.5f32, 0.45f32, warm)).showing("app", 0.7f32),
]
film.clips = [Clip.of_program("app", program, args, o.scale, move track)]
let report = roll<Look>(film, look, scene, FilmOptions.parse(std.os.args().view_of())?)?
```

`Frame`: `name` of the shot, `t` its second, `film_t` the second of the film, `clip_t` that of the app, `picture` its current frame.

## Which file

| For | Options |
|---|---|
| Review or chat preview | `--draft --out preview.mp4`: 1920x1080, 30 fps (`h264_videotoolbox` on macOS, `veryfast` elsewhere) |
| X and other networks | `--social --out film.mp4`: H.264 High and AAC, at most 1920 wide |
| A web page | `--out film.webm`: VP9 and Opus |
| A short loop, no sound | `--scale 0.5 --fps 30 --out loop.webp`: a long webp gets larger than the mp4 |
| A chat, no sound | `--out film.gif`: a few seconds, 256 colours |
| Listening only | `--out film.wav`: no frame is drawn, takes a second |

`--out` may be given several times: one pass writes all. `--from S --to S` renders a part.
A square or tall canvas is another `Film.new(w, h)`: look at its stills, captions and keys move.

## Traps

- `roll` needs `std.tasks.Tasks` for its writer thread; provide `std.tasks.PoolTasks` in `main`.
- A view is a function of the second. No timers, no state kept between frames.
- A transition overlaps the end of the shot before it: leave that shot time to be read.
- Made-up data only: no real names, paths, keys or sessions.
- Publish nothing without being asked. Say where the file is.
