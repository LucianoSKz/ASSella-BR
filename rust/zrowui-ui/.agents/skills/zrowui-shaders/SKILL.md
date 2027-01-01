---
name: zrowui-shaders
description: Fragment shaders of your own in a zrowui interface in Blood. Covers writing the body once in GLSL, compiling it ahead for macOS, iOS, Linux, Android and Windows with `zrowui shaders`, registering it, driving it with numbers, pictures and the pointer, live editing, and why a first start is slower. Use when an app draws with its own shader, or a shader is missing or late on one system. For the shaders of a video see zrowui-film-graphics, for ready effects and glass zrowui-style.
---

# Shaders of an application

One `.glsl` file per shader, compiled once by you, drawn by a node of the view.

## Steps

1. Write `shaders/<name>.glsl` in the package: `vec4 effect(vec2 p)` and the functions it needs, no `#version`, no uniforms, no `main`.
2. `zrowui shaders <package>` writes `<package>/shaders.gen.blood`. Commit both files. Run it again after each change of a `.glsl` file.
3. Add `zrowui_render` to the deps of the package, from where `zrowui_ui` comes: `Dep { name: "zrowui_render", allow_ffi: true, caps: [.Fs] }`. Remove its `Grant`, if there is one: a direct dep cannot have both.
4. `sess.register_built_shader(<name>_shader())` before the first frame that draws it (`-` in the file name is `_` in the function).
5. `.with_live_effect(zrowui_ui.LiveEffect.new("<name>", words))` on a node.
6. After that frame read `sess.shader_error()`. It is empty when all is well.
7. In CI run `zrowui shaders <package> --check`. It needs no compilers and fails when a `.glsl` file has changed since.

```glsl
// shaders/tint.glsl
vec4 effect(vec2 p) {
    vec4 ink = zr_word(0);
    return vec4(mix(zr_backdrop(p).rgb, ink.rgb, ink.a), 1.0);
}
```

```blood
// Once, with the session: `App.settle` returns true after it, because the view was built before the shader was there.
sess.register_built_shader(tint_shader())

let words: Vec<u32> = []
for w in [0.2f32, 0.4f32, 1.0f32, 0.3f32] { words.push(std.f32.to_bits(w)) }
let tinted = zrowui_ui.box_view<Msg>(style, []).with_live_effect(
    zrowui_ui.LiveEffect.new("tint", move words).eased(3u32, 200.0f32),
)
```

A whole one with its test: `app/guide_examples/shader.blood`, `app/guide_examples/shaders/lens.glsl`.

## What a body reads

| Name | Meaning |
| --- | --- |
| `p` | the point of the node, in points from its top left corner |
| `zr_size`, `zr_scale`, `zr_time` | the node in points, pixels per point, seconds of the clock (`.clocked(..)`) |
| `zr_word(i)` | four numbers of `words`, `i` counts fours from 0 to 15. What you did not give is 0 |
| `zr_backdrop(p)` | what is drawn under point `p` |
| `zr_image0(uv)`, `zr_image1(uv)` | the pictures of `.with_images(a, b)`, `uv` from 0 to 1 |

The answer is a premultiplied color that replaces what was there. Mix a translucent one yourself: `c + zr_backdrop(p) * (1.0 - c.a)`.

`LiveEffect` changes numbers inside the frame, without a new view: `.eased(word, ms)`, `.following(word, rate)`, `.running(word)` (a speed that may change), `.with_pointer(word, rate)`, `.revealed(..)`. `.without_backdrop()` is for a node that the shader covers with opaque colors.

## What each system takes

| System | From `BuiltShader` | Compiled on the machine of the user |
| --- | --- | --- |
| Linux, Android | SPIR-V | machine code, by the driver |
| macOS, iOS | a `.metallib` for each. The body when the library is missing or not of this text | machine code, by the driver |
| iOS simulator | the body | everything |
| Web | the body | everything, by the browser |
| Windows | HLSL | bytecode by `d3dcompiler_47.dll`, then machine code by the driver |

- `zrowui shaders` needs `glslang` and `spirv-cross`; it prints how to get them. `--tools DIR` names their folder. The two Metal libraries need `xcrun metal`, so make them on a Mac. Elsewhere the command keeps a library that still fits the body, else it leaves it out and says so.
- A `--release` program carries only the bytes for its own system (for Apple those of macOS and iOS). A `--dev` one carries all.
- The driver compiles a shader when it is first drawn. On macOS, iOS and Windows that frame waits. In a window on Linux and Android a thread does it: the first frame waits for it for at most 0.25 s, and in a later one the node is plain until the shader is there. The rest is drawn, and the layout does not change. A frame without a window (`shot`, a test, a film) waits everywhere. The driver keeps the result on disk until it is updated or the card changes. Nobody can ship this machine code ahead.
- To measure a first start on Linux, run the app with `XDG_CACHE_HOME=$(mktemp -d)`. That empties the cache of the driver (NVIDIA or Mesa) and the one zrowui keeps itself, `zrowui-pipelines`.

## Which way to register

| You have | Call |
| --- | --- |
| A shader you ship | `register_built_shader(name_shader())`, every system |
| A text that changes while the program runs | `register_shader_body(name, body)`, Metal and web only |
| A text of your own for each language | `register_shader_sources(name, zrowui_render.ShaderSources { msl: .., hlsl: .., glsl: .. })`, not on Vulkan |

`app/showcase/shader_lab.blood` edits a shader live and turns its constants into sliders.

## Traps

- **A new text for each value.** Every text is compiled. Put what changes into `words`.
- **Nothing is drawn.** Read `shader_error()`. A shader that is not compiled for this system leaves its node plain, and the rest of the frame is drawn. One that the compiler of Metal, of Windows or of the browser refuses leaves a hole, and a headless `step_frame` then fails with `FrameFailed`.
- **`run zrowui shaders` on Linux or Windows only.** The shader was registered with `register_shader_body`.
- **An old picture after registering again.** A new text under an old name is drawn when the view changes: change a word with it.
- **Buttons under the effect are dead.** Its node takes the pointer: `Style.pointer_events(.None)`.
- **Some shaders are missing.** Read `shader_error()` after the frame for the size and reason. Live effects and glass share eight passes and 64 MiB of temporary textures per frame. A large backdrop uses one pass per tile. A shader that also requests a blurred backdrop uses a continuous half-resolution copy instead. Use `without_backdrop()` only if the shader does not sample the background.
- **A body that works in the browser and not here.** On Metal the body is the inside of a struct and is read as Metal: no `out` or `inout` parameters, no uniforms, and no lists like `uint[9](..)`. Write a function that answers for each index.
- `with_images` leaves the backdrop out. For both set `e.inputs = e.inputs | zrowui_core_anim.FX_INPUT_BACKDROP` after it.
