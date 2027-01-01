---
name: zrowui-style
description: How a zrowui interface in Blood looks, with the fluent Style (flex layout, sizes, colors, type, hover and focus states), layout by the room there is instead of width thresholds, Theme tokens and the ready-made components. Use when writing or changing the look or the layout of a view. For motion see zrowui-motion, for scrolling and events zrowui-input, for the app around it zrowui.
---

# Style, layout and themes

## Fluent `Style` API (React-Native Canonical)

Create with `zrowui_ui.Style.new()` and chain `move` builders:

- **Layout & Flex**: `.flex_col()`, `.flex_row()`, `.row_reverse()`, `.col_reverse()`, `.flex_wrap(w: FlexWrap)`, `.flex_grow(v: f32)`, `.flex_shrink(v: f32)`, `.flex_basis(v: f32)`, `.align_items(v: Align)`, `.align_self(v: Align)`, `.align_content(v: Align)`, `.justify_content(v: Justify)`, `.gap(v: f32)`, `.row_gap(v: f32)`, `.col_gap(v: f32)`, `.position(p: Position)`, `.top(v: f32)`, `.right(v: f32)`, `.bottom(v: f32)`, `.left(v: f32)`, `.z_index(z: i32)`, `.aspect_ratio(v: f32)`
- **By the room there is** (`@container` / `@media`): `v.below(480.0f32, Style.new().flex_col())`, `v.from(900.0f32, …)`, `v.between(a, b, …)`, `v.hide_below(w)`, `v.hide_from(w)`. They ask the width of the nearest `.container()` around the view, else the window's. The layout answers in the same pass: no width to hand down, no state, no second mount. Only properties of place and size (direction, gap, padding, size, wrap, `grid_cols`, `hidden`…).
- **No width thresholds**: a text with a control at its side is `beside(style, main_min, main, side)`: the side goes to the next line as soon as `main` would have less than `main_min`. The layout decides from the real widths. Do not write `if width < 520`: it is wrong as soon as a label, a language or the font size changes.
- **Cut texts**: a name that may end in an ellipsis gets `.tooltip_when_cut(…)`. `sess.text_is_cut(test_id)` and `sess.cut_texts()` tell a test what does not fit at a width.
- **Sizing & Spacing**: `.width(v: f32)`, `.height(v: f32)`, `.size(w: f32, h: f32)`, `.min_width(v: f32)`, `.max_width(v: f32)`, `.min_height(v: f32)`, `.max_height(v: f32)`, `.padding(v: f32)`, `.padding_xy(x: f32, y: f32)`, `.padding_tblr(t, r, b, l)`, `.margin(v: f32)`, `.margin_xy(x: f32, y: f32)`, `.margin_tblr(t, r, b, l)`
- **Visuals**: `.background_color(c: Color)`, `.border(width: f32, c: Color)`, `.border_width(w: f32)`, `.border_color(c: Color)`, `.border_style(st: BorderStyle)`, `.border_radius(r: f32)`, `.opacity(op: f32)`, `.shadow(dx, dy, blur, spread, c)`, `.overflow(ov: Overflow)`, `.clip(on: bool)`, `.hidden(on: bool)`, `.cursor(k: CursorKind)`
- **Typography**: `.color(c: Color)`, `.font_size(px: f32)`, `.font_weight(w: u16)`, `.font_style(fs: FontStyle)`, `.bold()`, `.italic()`, `.mono()`, `.line_height(lh: f32)`, `.letter_spacing(ls: f32)`, `.text_align(a: TextAlign)`, `.no_wrap()`, `.ellipsis()`, `.max_lines(n: u32)`
- **Interactive state overrides**: `.hover(ov: StateOverride)`, `.pressed(ov: StateOverride)`, `.focused(ov: StateOverride)`, `.disabled_style(ov: StateOverride)`, `.hover_bg(c)`, `.press_bg(c)`, `.focus_border(c)`. Focus recolors an existing border. On a borderless control only visible focus (keyboard) paints an outline; it never adds to layout. Use `.when(.FocusVisible, Style.new().outline(width, offset, c))` for a custom ring.
- **Merging**: `Style.merge(base, over)`
- **Used twice**: a `Style` moves into the view that gets it. Give every view but the last a `look.clone()`.
- **Reading**: the fields are packed and not public. `look.get_width()`, `.get_text_color()`, `.get_font_size()` and their like answer `Option`, `.has_states()` says whether hover, press, focus or disabled looks are set. Less common properties (padding, margin, borders, max sizes, position) are fields of `look.get_rare()`, for example `look.get_rare().padding`.
- **Color helpers**: `rgb(r, g, b)`, `rgba(r, g, b, a)`, `hex(0xRRGGBBu32)`, `hex_rgba(0xRRGGBBAAu32)`, `transparent()`, `with_alpha(c, a)`, `mix_color(a, b, t)`, `lighten(c, amt)`, `darken(c, amt)`
- **StateOverride helpers**: `StateOverride.empty()`, `.bg(c)`, `.text(c)`, `.border(c)`, `.width(w)`, `.corner(r)`, `.alpha(op)`
- **Enums**:
  - `FlexDir`: `.Column`, `.Row`, `.RowReverse`, `.ColumnReverse`
  - `Align`: `.Stretch`, `.Start`, `.Center`, `.End`, `.Baseline`, `.Auto`
  - `Justify`: `.Start`, `.Center`, `.End`, `.SpaceBetween`, `.SpaceAround`, `.SpaceEvenly`
  - `FlexWrap`: `.NoWrap`, `.Wrap`, `.WrapReverse`
  - `Position`: `.Static`, `.Absolute`, `.Sticky`
  - `BorderStyle`: `.Solid`, `.Dashed`, `.Dotted`
  - `TextAlign`: `.Left`, `.Center`, `.Right`
- **Sticky**: `.position(.Sticky).top(0.0f32)` keeps a node of a scroller in the view while its parent passes by. Give every section its own parent, `col([head, rows])`: the end of the section pushes its head out. It lies over what passes under it, so it needs a background. When its section closes while it is held, it stays put and the scroller follows; an `edge_fade` of the scroller spares it.
- **Opening and closing**: `.with_collapsible_motion(timing)` on what comes and goes, with `.clip(true)`. Everything around it follows, however deep it is. Slides, scales and turns on the way out are added with `.with_exit(ExitMotion.fade(t).collapsing().to_offset(..))`.
  - `FontStyle`: `.Normal`, `.Italic`, `.Oblique`
  - `Overflow`: `.Visible`, `.Hidden`, `.Scroll`, `.ScrollX`, `.ScrollY`
  - `CursorKind`: `.Default`, `.Pointer`, `.Text`, `.Move`, `.NotAllowed`, `.Crosshair`

## `Theme` & Styled Components

Use `zrowui_ui.Theme.dark()` or `zrowui_ui.Theme.light()` (tokens: `bg_canvas`, `bg_surface`, `bg_elevated`, `bg_input`, `border`, `border_focus`, `text_primary`, `text_secondary`, `text_muted`, `primary`/`_hover`/`_press`, `secondary`/`_hover`/`_press`, `danger`/`_hover`/`_press`, `success`, `warning`, `badge_bg`, `modal_backdrop`, `terminal_bg`, `terminal_fg`, `radius_sm`, `radius_md`, `radius_lg`):

- `card<Msg>(th, children)`, `elevated_card<Msg>(th, children)`
- `heading<Msg>(th, content)`, `card_title<Msg>(th, content)`, `body_text<Msg>(th, content)`, `muted_text<Msg>(th, content)`
- `primary_button<Msg>(th, label, msg)`, `secondary_button<Msg>(th, label, msg)`, `danger_button<Msg>(th, label, msg)`, `ghost_button<Msg>(th, label, msg)`
- `styled_badge<Msg>(th, label, accent)`, `styled_divider<Msg>(th)`
- `styled_input<Msg>(th, input_id, value, placeholder, width)`
- `scroll_list<Msg>(th, height, offset_y, items)`
- `virtual_list_view<Msg>(th, total_items, row_height, viewport_height, scroll_offset_y, label_prefix)`
- `modal_overlay<Msg>(th, open, title, body, close_label, on_close)`
- `TerminalPane.new(cols, rows, th)` -> `.feed_str(s)`, `.feed_bytes(data)`, `.resize(cols, rows)`, `.reset()`, `.visible_lines()`, `.plain_text()`, `.to_view<Msg>(width, height)`
