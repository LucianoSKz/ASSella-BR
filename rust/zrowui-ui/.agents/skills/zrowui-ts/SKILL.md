---
name: zrowui-ts
description: Drive libzrowui.dylib (4.5 MB, 112 @export symbols, ABI_HASH 0x9dd9a725) from TypeScript / Bun / Solid via bun:ffi using bindings generated from Blood by zrowui codegen & ext-codegen, zero-copy 256 KiB EventRing, Worker thread hooks, and trap firewall.
---

# zrowui-ts (TypeScript / Bun / Solid C ABI Host)

Blood (`pkg/abi` + `pkg/vulkan_gen`) is the **Single Source of Truth**. The temporary reverse TS->Blood generators have been removed; always generate TypeScript, C11, and GPU shader layouts forward from Blood.

## 1. Generate Bindings from Blood

```sh
zrowui codegen --out-dir ./generated
```

Emits 8 files:
- `abi.gen.ts` — `ABI_HASH` (`0x9dd9a725`), `ABI_DOMAIN_COUNT` (`18`), `ABI_DOMAINS`, `LAYOUT`, `NATIVE_SYMBOLS`, `TEST_SYMBOLS`, `INSPECT_SYMBOLS`, `MAIN_THREAD_SYMBOLS`, `STATUS`
- `key-codes.gen.ts` — `KEY_CODE_COUNT` (`165`), `KEY_CODE`, `KEY_CODE_NAMES`, union types
- `style-values.gen.ts` — `STYLE_CONSTS` and `ANIMATABLE_PROPS`
- `ext-abi.gen.ts` — Extension ABI `1.5` (`EXT_ABI_HASH = 0x0f18d535`), `EXT_CONSTS`, `EXT_STATUS`, `EXT_MODULE_LAYOUT` (`152`B), `EXT_HOST_API_LAYOUT` (`496`B)
- `zrowui_ext.h` — C11 Extension ABI 1.5 header with `_Static_assert` checks
- `inst.gen.glsl`, `shader_layout.metal`, `shader_layout.wgsl` — 64B `Instance`, 16B `RenderPush`, 40B `Fx6aArgs`, 48B `EffectBuiltins`, 32B `EffectPush`

Never edit `*.gen.ts`, `zrowui_ext.h`, or shader layout headers by hand.

## 2. Load `libzrowui.dylib` via `bun:ffi`

`libzrowui.dylib` (`112` `@export` C ABI functions incl. `zrowui_platform_request/cancel/poll/take`, `zrowui_window_*`, `zrowui_gpu_backend_set`, real macOS shims `servicesBuilt = 0x3ea9f`, `--rt-prefix zrowui_brt`) is a drop-in replacement for the native runtime:

```ts
import { dlopen, FFIType, ptr, toArrayBuffer } from "bun:ffi";

const ABI_HASH = 0x9dd9a725;
const EVENT_RING_BYTES = 262144; // 256 KiB

const lib = dlopen(process.env.ZROWUI_DYLIB ?? "target/libzrowui.dylib", {
  zrowui_brt_last_trap_code: { args: [], returns: FFIType.i32 },
  zrowui_abi_hash: { args: [], returns: FFIType.u32 },
  zrowui_abi_domain_count: { args: [], returns: FFIType.u32 },
  zrowui_context_create: { args: [], returns: FFIType.ptr },
  zrowui_context_destroy: { args: [FFIType.ptr], returns: FFIType.i32 },
  zrowui_events_open: { args: [FFIType.ptr, FFIType.ptr], returns: FFIType.i32 },
  zrowui_events_consumed: { args: [FFIType.ptr, FFIType.u32, FFIType.ptr], returns: FFIType.i32 },
  zrowui_events_get_stats: { args: [FFIType.ptr, FFIType.ptr], returns: FFIType.i32 },
  zrowui_queue_drain: { args: [FFIType.ptr, FFIType.u32, FFIType.ptr], returns: FFIType.i32 },
  zrowui_queue_poll_acks: { args: [FFIType.ptr, FFIType.ptr, FFIType.u32, FFIType.ptr], returns: FFIType.i32 },
  zrowui_compute_layout: { args: [FFIType.ptr, FFIType.u32, FFIType.u32, FFIType.f32, FFIType.f32], returns: FFIType.i32 },
  zrowui_render_rgba: {
    args: [FFIType.ptr, FFIType.u32, FFIType.u32, FFIType.u32, FFIType.u32, FFIType.u32, FFIType.ptr, FFIType.u32],
    returns: FFIType.i32,
  },
});

const s = lib.symbols;
if (s.zrowui_abi_hash() !== ABI_HASH) throw new Error("ABI hash mismatch");
if (s.zrowui_abi_domain_count() !== 18) throw new Error("Domain count mismatch");
const ctx = s.zrowui_context_create();
```

## 3. Zero-Copy 256 KiB `EventRing` + Doorbell

Open the shared ring once per context and map it directly with `toArrayBuffer` (zero copy across FFI):

```ts
const ringInfo = new Uint8Array(16); // { u64 addr, u32 bytes, i32 fd }
if (s.zrowui_events_open(ctx, ptr(ringInfo)) !== 0) throw new Error("events_open failed");
const dv = new DataView(ringInfo.buffer);
const addr = Number(dv.getBigUint64(0, true));
const bytes = dv.getUint32(8, true); // 262144 (256 KiB)
const fd = dv.getInt32(12, true);
const ringView = new Uint8Array(toArrayBuffer(addr as any, 0, bytes));
// After reading N bytes from the ring, acknowledge with zrowui_events_consumed(ctx, N, outPtr).
```

The OS doorbell (`ShmEventRing.ring_doorbell()`) returns `1` (rung/queued), `0` (closed peer), or `-1` (invalid handle).

## 4. Worker Threads (`zrowui_brt_thread_enter` / `leave`)

Every foreign OS thread (including Bun `Worker`) calling `@export` symbols MUST register with the Blood runtime once on entry and deregister in `finally`:

```ts
const lib = dlopen(dylibPath, {
  zrowui_brt_thread_enter: { args: [], returns: FFIType.void },
  zrowui_brt_thread_leave: { args: [], returns: FFIType.void },
  zrowui_brt_last_trap_code: { args: [], returns: FFIType.i32 },
  zrowui_worker_attach: { args: [FFIType.ptr], returns: FFIType.i32 },
  zrowui_worker_detach: { args: [], returns: FFIType.i32 },
  zrowui_worker_clean_exit: { args: [FFIType.ptr], returns: FFIType.i32 },
  zrowui_submit_async: {
    args: [FFIType.ptr, FFIType.ptr, FFIType.u32, FFIType.ptr, FFIType.u32, FFIType.ptr],
    returns: FFIType.i32,
  },
  zrowui_queue_get_stats: { args: [FFIType.ptr, FFIType.ptr], returns: FFIType.i32 },
});

lib.symbols.zrowui_brt_thread_enter();
try {
  lib.symbols.zrowui_worker_attach(ctxPtr as any);
  lib.symbols.zrowui_submit_async(ctxPtr as any, wordsBuf, wordsBuf.byteLength / 4, payloadBuf, payloadBuf.byteLength, seqBuf);
  lib.symbols.zrowui_worker_clean_exit(ctxPtr as any);
  lib.symbols.zrowui_worker_detach();
} finally {
  lib.symbols.zrowui_brt_thread_leave();
  lib.close();
}
```

Main-thread-only symbols (`MAIN_THREAD_SYMBOLS` in `abi.gen.ts`): `zrowui_context_create`, `zrowui_context_destroy`, `zrowui_loop_run` (`main_blocking`), `zrowui_app_finalize_termination`, `zrowui_app_finish_termination`.

## 5. Binary Wire Transactions

Transactions encode a `u32` word stream beginning with `[ABI_HASH, tx_id, ...]` plus an optional byte payload:
- Core ops: `OP_CREATE = 1`, `OP_INSERT_BEFORE = 2`, `OP_SET_PROP = 5`, `OP_TEXT_SPLICE = 6`
- Core node kinds: `NODE_KIND_VIEW = 1`, `NODE_KIND_TEXT_NODE = 3`, `NODE_KIND_WINDOW = 4`
- Main thread submits via `zrowui_submit`; workers submit lock-free via `zrowui_submit_async` into the context's `Shared` queue (separated from the creator-thread-pinned `EngineContext` in `pkg/root_abi/c/abi_handles.h`).
- Main thread drains with `zrowui_queue_drain` and reads completions via `zrowui_queue_poll_acks`.

## 6. Trap Firewall & Generational Handle Safety

- Every `@export` call is guarded by Blood's C ABI trap firewall; inspect `zrowui_brt_last_trap_code()` (`0` = clean, non-zero = trapped without crashing the host VM).
- Context and PDF handles are generational (`zr_abi_ctx_*`, `zr_abi_pdf_*`): stale or destroyed handles return `STALE_HANDLE` instead of use-after-free.

## 7. Native Blood Plugin Workflow (`zrow-editor` with `ext-init` & `ext-codegen`)

Scaffold a pure-Blood Extension ABI `1.5` (`0x0f18d535`) plugin and emit Bun + Solid + C11 bindings in two commands (modular `--target ts|c|all`):

```sh
zrowui ext-init --name zrow-editor --out-dir ./zrow-editor
zrowui ext-codegen --manifest ./zrow-editor --out-dir ./zrow-editor/gen --target all
```

Consume the generated `zrow_editor.gen.ts` directly from Bun / Solid:

```ts
import {
  CMD_OPCODES,
  createZrowEditorComponent,
  loadZrowEditor,
} from "./zrow-editor/gen/zrow_editor.gen.ts";

const plugin = loadZrowEditor("./target/libzrow_editor.dylib");
const editor = createZrowEditorComponent(host, plugin.modPtr, {
  text: "hello",
  font_size: 14,
  onChange: (ev) => console.log("rev", ev.revision, ev.text),
});

editor.send({ opcode: CMD_OPCODES.move_caret, type: "move_caret", line: 0, column: 5, extend: false });
editor.update({ read_only: true });
editor.dispose();
plugin.close();
```

`loadZrowEditor` verifies `zrowui_ext_entry()` and `zrow_editor_brt_last_trap_code() === 0` and exposes `withWorkerThread()` helpers wrapping `zrow_editor_brt_thread_enter/leave`.

## 8. Verify Live with Bun

```sh
ZROWUI_DYLIB=target/libzrowui.dylib bun tools/verify_dropin_bun.ts
ZROWUI_DYLIB=target/libzrowui.dylib bun tools/verify_solid_runtime.ts
```

Checks ABI handshake (`0x9dd9a725`, 18 domain slots), real macOS shims (`servicesBuilt = 0x3ea9f`), 256 KiB zero-copy `EventRing`, Worker `submit_async`, HarfBuzz font registration, Grid layout + Metal render, platform bus (`zrowui_platform_request/cancel/poll/take`), window metrics, inspect snapshot, stale-handle safety, and `zrowui_brt_last_trap_code() === 0`.
