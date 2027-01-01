---
name: zrowui-lists
description: Long lists, streaming transcripts and other views of zrowui that must not be built again in every frame. Covers virtual_list_of, virtual_list_kept, kept(), mount_kept, what a signature has to hold, and ViewBuilder for a view that is new in every frame. Use when a list has more than about a hundred rows, when a part of the window changes many times a second, or when zrowui-diagnose reports needless, stale or idle-build.
---

# Long lists and kept views

`view(state)` runs whenever something changed. The reconciler patches only what differs, but building and comparing costs, for every node. Two ways to save it:

| | Use |
| --- | --- |
| Rows nobody sees | `virtual_list_of`: only the rows in sight are built |
| Parts that are as they were | `kept(key)`: the child with this key stays as the last mount left it, with focus, scroll and motion |
| Both, row by row | `virtual_list_kept` with a version for each row |
| Nothing can be left out: hundreds of nodes differ in every frame | `ViewBuilder`: the same view tree, written into nodes that are used again |

## A virtual list

```blood
// state
rows: zrowui_ui.VirtualListState          // .fixed(n, 32.0f32), or .variable(n, guess) when rows differ in height
// view
zrowui_ui.virtual_list_of<Msg>("rows", style, s.rows, { i => s.items[i].id.clone() }, { i, _key => row(s, i) })
// after every layout, before the frame is drawn: true means that other rows are needed, so mount and lay out again
if sess.virtual_sync(mut s.rows, "rows", "rows-row-") { ... }
```

- Give the list a size: `flex_grow(1.0f32).flex_basis(0.0f32).min_height(0.0f32)`, or a height.
- Keys are ids of the data, never the index.
- After rows came or went: `s.rows.sync_keys(keys)`. It keeps the place of what is read.
- While a wheel or the scroll bar moves a list, nothing in it is hovered; the row under the pointer lights up when it rests. An app that moves a list on the wheel itself (`virtual_set_scroll` instead of `feed`) calls `sess.note_wheel()` with every such event.
- `virtual_list_kept` takes a third closure, the version of a row, and keeps a row while its version is the same. `invalidate_row(key)` builds one anew. Chain `.with_underlay(view)` to paint a content-space hover or selection bar underneath rows in scroll lockstep.

## Kept parts

```blood
state.parts.begin(full)                                      // each time the box around the parts is built
col(style, [
    state.parts.part("head", Sig.new().text(s.title), || head(s)),
    state.parts.part("rows", Sig.new().num(s.rows_ver).flag(s.open), || rows(s)),
])
```

- `KeptParts` lives beside the state, one for each box whose parts change apart from each other. `Sig` takes `num`, `text`, `real` and `flag`. A part that needs `mut` state is asked with `parts.keeps(key, sig)` and is then `kept(key)`.
- Mount with `sess.mount_kept(state, build)`: it builds once more with `full` when a kept child was not there. `full` must build everything.
- A box that moves in every frame is built, with its inside as a part: then a slide costs one box.
- Rows: use `Sig` of what the row shows as its version. One counter for all rows builds all of them when one changes.

What belongs in a signature:

| The view shows | Put in | Not |
| --- | --- | --- |
| data of a list | a version that `update` raises, or the fields shown | its length only |
| "5m ago" | the number of minutes, for each row | the clock: that builds it in every frame |
| a clock that runs | whole seconds | milliseconds |
| a kept parent of `virtual_list_kept` | `rows.last_range`: `first`, `end`, `top_spacer`, `bottom_spacer` | `axis.range(offset, viewport)` or the scroll offset |
| a spinner, a caret, a glide | nothing: the engine animates it | the time |
| colors, type size, window size | the theme and the size, if the view reads them | |

`virtual_list_kept` reuses the mounted rows while they cover the viewport. `axis.range()` can change before the list needs new rows. Leave `last_range` to the list. If `virtual_sync` requests another pass, let the list build again even inside a kept parent.

`update` that is told what it already knows must not raise the version.

## A view that is new in every frame

```blood
let b: zrowui_ui.ViewBuilder<Msg> = zrowui_ui.ViewBuilder.new<Msg>()     // one, kept beside the state
b.reset()
let _ = b.begin_row(wrap)                                                // begin_col, begin_box, begin_scroll
for i in 0u64..s.cells.len() {
    let c = b.begin_row(if s.cells[i].up { green } else { red })         // styles made once, before the loop
    b.set_key_id(c, i)                                                   // zero-alloc u64 key (0u64 allowed; use set_key_move for str)
    let _ = b.text("${s.cells[i].value}", label)
    b.end()
}
b.end()
sess.mount_builder(mut b)                                                // a window: run_watched_builder
```

- Take `View` first and measure (`zrowui-measure`). The builder saves the allocations of building, not layout or paint. Rows nobody sees and parts that stay still belong to the lists and kept parts above.
- Every `begin_*` has its `end`. The number it returns names the node for `set_key_id`, `set_key_move`, `set_translate`, `set_opacity`, `set_bg`, `on_click` and the other setters until the next `reset`.
- Use `b.set_key_id(n, id)` (`u64`, with `KEY_ID_NONE` = `std.u64.MAX` as unset) instead of formatting `"card-$i"` strings for sibling keys; `b.kept(key)` / `b.kept_id(id)` emit `keep = true` placeholders directly inside the builder with zero `View` wrapper allocation.
- `b.push_view(view)` puts a ready `View` inside: a button, a virtual list, any component.
- A setter that is missing: put it into the `Style`, or build that part as a `View` and `push_view` it.

## Check it

Do not trust a signature: run `zrowui-diagnose` (`--only kept`). It builds everything beside the kept window and names what is out of date and what was built for nothing.
