---
name: zrowui-film-graphics
description: Titles, captions, transitions, backgrounds and custom Metal shaders of a video made with pkg/film. Use to pick or write a transition (tiles, iris, dissolve, ripple), write a film_shader, animate text, or fix words that cannot be read over a background.
---

# Graphics of a film

## Transitions

`Enter.cut()`, `.fade(s)`, `.zoom(s)`, `.ripple(s)`, `.slide(s, x, y)`, `.dissolve(s, edge)`, `.iris(s, x, y, edge)`, `.tiles(s, x, y, light)`, and `Enter.own(name, s)` for a shader of the film.
0.5 to 0.9 seconds. One kind through the film; the same one in and out ties it together.

## Text

- `title_view` for a shot of words, `rising_words` for one line, `caption_view` for the marks of the track.
- `TextLook { size, weight, color, tracking }`, `.times(k)` for another canvas. On 1920 wide: titles about 100, captions 40, notes not under 23.
- A caption stands for at least 1.2 seconds. One idea at a time.
- Over a busy ground text is not read: `shade_view` under it, or a calmer ground.

## Motion

`part(t, from, over)` gives 0 to 1. Shape it with `ease_out` for what arrives, `ease_in` for what leaves, `ease_both` for what goes across, or use `spring(t, from, over, bounce)`.

## A shader

Write only the body. `film_shader(helpers, body)` puts the interface around it:

```blood
film.shaders.push(FilmShader { name: "curtain", msl: film_shader("", "return uv.x < progress ? TO(uv) : FROM(uv);") })
```

- `FROM(uv)`, `TO(uv)`: the two pictures. `progress`: 0 to 1. `uv`, `size`, `time`, and the numbers and colours of `ShaderLook`: names are in `pkg/film/shaders.blood`.
- As a transition it must give the old picture at 0 and the new one at 1, exactly.
- As a ground: `ground_view(f, "curtain", look)`.
- Measure in parts of `size`, not in pixels, so that a draft and the final look the same.
- Join sources with an explicit newline: a Blood `"""` string has none at its end.
- One that does not compile stops the film with the compiler's words. Look at it with `--still` in the middle of the transition.
- A shader drawn as a `LiveEffect` over the whole canvas is left out, without a word, above 4096 pixels a side or 4,194,304 pixels in all (`FX6A_TEXTURE_PIXELS`): choose `--scale` so that width times height stays under it.
