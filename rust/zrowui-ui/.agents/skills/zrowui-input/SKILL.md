---
name: zrowui-input
description: Input and movement by hand in a zrowui interface in Blood. Covers scroll areas (wheel, keeping a node in view, edges, offsets), pointer, key and focus events and who gets them first, drag and drop, menus and popovers that close by themselves, tooltips, arrow keys in a group, and pan and zoom. Use when a view has to scroll, listen to keys or the pointer, carry something, also from one window to another, move the window, or open a layer. For how things move see zrowui-motion, for long lists zrowui-lists.
---

# Scrolling, pointer, keys, layers

An event is a message bound to a node. The details come beside it with `run_events`: `update(mut state, move msg, move ev: UiEvent) -> bool`, where `true` means "taken, go no further" (`run` hears the message alone). `ev.target_id`, `ev.x`/`ev.y` in the window, `ev.local_x` in the node, `ev.box_*`, `ev.key`, `ev.shift`/`ctrl`/`alt`/`meta`, `ev.value`.

## Let the engine scroll

`scroll_area(style, kids)`, `scroll_area_x`, `scroll_area_xy`: the engine moves them, with glide, momentum, bars, the hover that rests while rows pass, and no new build of the view. Give it a size, or `flex_grow(1.0f32).flex_basis(0.0f32).min_height(0.0f32)`, and its children `flex_shrink(0.0f32)`.

Do not keep an offset in the state and shift the children by it. `scroll_view(style, offset, kids)` is for an offset that the app has to own. What usually leads there has a name:

| Need | Ask |
| --- | --- |
| A mouse wheel moves a strip sideways | `.wheel_sideways()` on the `scroll_area_x`; not inside a page that scrolls, it would stop the page |
| The chosen tab or row is in sight | `.keep_in_view(chosen)` on every child: glides to a new one, follows a size that changes, leaves a reader alone who scrolled away |
| It scrolls while the app carries something to its edge | `.scroll_at_edges(carrying)`; a `draggable` needs nothing |
| It stays at the end while text comes | `.follow_end()` |
| It opens at a place | `.with_scroll_offset(x, y)`: applied when it changes, not in every frame |
| Go there now | `sess.run(.ScrollTo { id, x, y })`, `.ScrollToEnd { id }` |
| Know where it is | `.on_scroll(msg)`: `ev.scroll_x`, `ev.max_x`, `ev.view_w`; `.on_scroll_edge(msg)`: `ev.at_start`, `ev.at_end` |
| More is hidden behind an edge | `Style.edge_fade(EdgeFade.x(24.0f32))`: follows the scroll by itself |
| Another bar, or none | `Style.scrollbar(ScrollbarLook { .. })` |

```blood
let tabs = [tab(s, i).with_key(s.tabs[i].id).keep_in_view(i == s.on) for i in 0u64..s.tabs.len()]
zrowui_ui.scroll_area_x<Msg>(zrowui_ui.Style.new().height(32.0f32).edge_fade(zrowui_core_tree.EdgeFade.x(24.0f32)), move tabs)
    .wheel_sideways()
    .scroll_at_edges(s.carried.is_some())
```

A place that depends on the offset (where a carried tab lands) is computed from the last `on_scroll`. Draw what is in the hand outside the area, in window points: then it cannot shake.

## Pointer

`on_click`, `on_double_click`, `on_context_menu`, `on_press_down`/`on_press_up`, `on_hover`/`on_hover_end`. For drawing and own drags: `on_pointer_down` (`ev.button`), `on_pointer_move` (also outside while pressed), `on_pointer_up` (`ev.cancelled`). A look under the pointer needs no message: `Style.hover_bg`, `.when(.Hovered, style)`, and `.group("row")` with `.when_group("row", .Hovered, style)` for a part of a row.

`on_hover_end` of one row may come after `on_hover` of the next: clear only your own id.

## Keys and focus

- `on_key("Meta+K", msg)`: one chord, taken. `on_key_down(msg)`: every key; goes from the focus to the parents until an update returns `true`. A key that was taken types no text.
- `key_scope()` on a panel keeps key presses and releases, Enter submission and arrow navigation from reaching parents. It does not consume the key: a field still gets text. Use `with_focus_trap(true)` separately for Tab.
- `autofocus()` takes focus on mount and gives it back on removal. In a nested menu put it on the field. A host that sets focus from state should leave it alone while `sess.focus_in_layer()` is true.
- `roving(axis)` on a group: one stop for Tab, arrows inside.
- Fields: `on_change`, `on_submit`, `multiline(max_height, enter)`; text of an input method comes by itself.

## Drag and drop

`draggable(kind, data)` on the source, `drop_target(kind)` on the target, `on_drag_start/move/end` near the source, `on_drag_over/leave` and `on_drop` on the target. A click stays a click until 4 points. The picture in the hand is yours, with `pointer_events(.None)`.

Files dragged into a desktop window from Finder, Explorer or Wayland arrive at `.drop_target(zrowui_ui.OS_FILES)` (and dragged images at `OS_PICTURE`) automatically in `run`, `run_app_jobs` and `run_windows`. Their newline-separated paths arrive in `ev.drag_data` on `on_drop`.

## Integrated title bar and window drag

On desktop hosts (`run`, `run_app_jobs`, `run_windows`), opt in with `AppConfig.default_with(...).with_integrated_titlebar(46.0f32)` (or `Window.with_integrated_titlebar(46.0f32)`):

- Leave room for native window controls using `screen.caption.left` (macOS traffic lights), `screen.caption.right` (Windows caption buttons) and `screen.caption.top` (bar band height). All three drop to `0` in full screen.
- Mark the bar container with `Style.window_drag(true)`. Interactive controls and children marked `.window_drag(false)` keep their clicks; drags on the bar background move the window and double-clicks zoom it automatically on macOS, Windows and Wayland.

## Out of the window, and the window itself

For an app with its own loop (`desktop_loop_pump_step`), on macOS; elsewhere `desktop_pointer` is `.None` and nothing is under it.

| Need | Ask |
| --- | --- |
| A press on ground of your own moves the window, two clicks zoom it | `desktop_win_drag_start(win_id)` at the `PointerDown`; unless it says `.None` do not feed that press to the session, its release never comes |
| Follow a drag outside of the window, or a window that the system moves | `desktop_pointer()` every turn: screen points, `pressed`, `alt`. The system tells no end: `pressed` turns false |
| What of the app lies there | `desktop_win_under(x, y, below)`; `below` is the window that is being moved |
| The picture in the hand over all windows | `CarryPanel.create(w, h, view)`, `open`, `move_to`, `show`, `draw` once per turn, `hide`. It is clear and the pointer goes through it; its views draw their own shadow |
| The real window gives way to that picture | `desktop_win_set_alpha(win_id, 0.01f32, 120u32)`, and back to 1 |

While something is carried the loop must not sleep longer than a frame.

## Layers

```blood
menu.anchored_to("model-button", zrowui_ui.AnchoredPlacement.below()).on_top().key_scope().on_dismiss(.CloseMenu)
```

- `on_top()`: drawn over the window, whatever clips around it. `z_index` orders siblings only.
- `on_dismiss(msg)`: a press outside or Escape, the topmost layer first; the button that opened it does not open it again.
- `follows_anchor()`: one card that goes from row to row.
- `tooltip(text, placement)`, `tooltip_when_cut(placement)`; the look once with `sess.set_tooltip_look(..)`.

## Pan and zoom

`pan_zoom(id, PanZoom.new(w, h), content)`: wheel, pinch, Space, double click and fit. `in_page()` when the page around it scrolls, `free()` for a canvas, `drag_with_space()` when a drag draws a marquee. `on_pan_zoom(msg)` tells `ev.zoom`.

## A host with its own loop

Give every event to `sess.feed(ev)` and read `sess.next_delivery()` after input **and after each frame**: hover, scroll and layout events come from frames too.

For a host that moves its own list, call `sess.take_wheel(list_id, ev)` before `feed`. If true, move the list and call `sess.note_wheel()` instead of `feed`. If false, feed the original event. This lets nested areas pass a trackpad gesture to their parent at either edge, even during momentum. Elsewhere the gesture stays with the area where it began.

A window inside something that scrolls itself (a canvas on a page) asks `sess.wheel_taken()` after `feed`: false means the page may scroll.
