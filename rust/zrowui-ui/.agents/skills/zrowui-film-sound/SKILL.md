---
name: zrowui-film-sound
description: Sound of a video made with pkg/film. Use to hear the interface sounds of the filmed app, put in a sound effect or a music file, compose synthesized music from notes (Tune), and mix, preview and measure the soundtrack.
---

# Sound of a film

Everything is mixed in Blood into one stereo track, by calculation. Files are read by ffmpeg.

```blood
film.clip_volume = 5.0f32                                                     // the app's own sounds, 0 is silence
film.sounds.push(SoundAt.cue("needs-input", 14.2f32, 1.5f32))                  // a sound of zrowui_feel
film.sounds.push(SoundAt.file("music.mp3", 0.0f32, 0.5f32).fading(0.2f32, 1.5f32))
film.sounds.push(SoundAt.music(tune, 0.0f32, 0.5f32))
```

`.lasting(s)` cuts a sound, `.from_side(-1..1)` places it. Names of the cues: `zrowui_feel.cue_names()`.

## The app's sounds

They come from rows `sound` of the track. The runner of the app writes them as the window would play them:
`sess.set_feel(true)`, then after each frame `Mixer.select(sess.take_cues(), now_ms)`, `Mixer.recording`, `Mixer.gain` and `sess.cue_side()`.
In the window they are very quiet (-25 to -40 dB): beside music use a `clip_volume` of 4 to 8.

## Music from notes

```blood
let t = Tune.new(126.0f32)                                        // beats in a minute
t.chord(.Pad, 0.0f32, 4.0f32, "A2 E3 A3 C4", 0.45f32)              // at beat, for beats
t.line(.Pluck, 1.0f32, 0.5f32, "A4 C5 E5 - G5 _", 0.35f32)         // one every half beat: - rests, _ holds
t.line(.Kick, 4.0f32, 1.0f32, "x x x x", 0.8f32)                   // drums: x
```

Instruments: `.Keys` (soft electric piano), `.Air` (slow breath), `.Pad .Pluck .Bell .Bass .Kick .Hat .Clap .Riser`. The kick makes room for itself.

- Fit the tempo to the cut: `bpm = beats * 60 / seconds` puts the first strong beat on the first transition.
- For a film about a tool take `.Keys` over `.Air` without drums, at a gain of 0.2 (about -28 LUFS): it does not tire on the tenth clip.
- With a groove, three parts are enough: something that rises, a groove, one last chord on the closing title. Stop the drums there.
- Keep it under the work: gain about 0.5, no busy melody over captions.
- Use files only with a licence for it. A `Tune` needs none.

## Listen and measure

`--out film.wav` writes the sound alone, without drawing a frame. A model cannot hear it, so measure and say that a person has to listen:

```sh
ffmpeg -i film.mp4 -af ebur128=peak=true -f null -          # -16 to -14 LUFS for networks, true peak under -1 dB
ffmpeg -i film.wav -lavfi showspectrumpic=s=1600x600 spectrum.png   # beats, gaps, and whether a sound is where it should be
```

The film works without sound too: networks start it muted.
