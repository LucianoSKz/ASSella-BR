---
name: zrowui-lane
description: Keep a zrowui interface from freezing. Use when a Blood app built with zrowui_ui has to read files, run a process, talk to the network, wait for a socket, ask the Keychain or compute for longer than a few milliseconds, or when it stutters or prints a stall. Covers pkg/lane (Lane, serve, serve_each, ears), run_jobs and the guard of the main thread. For the interface itself see zrowui.
---

# zrowui-lane (slow work beside the main thread)

The main thread draws and takes input. A frame is 8 to 16 ms, so nothing on that thread may wait or compute for long. Slow work is a **request** to a `zrowui_lane.Lane`; a worker thread does it, and the result comes back to `update` as a message.

`update` and `view` are `fn` values without `needs`: calling `std.sys.Fs`, a process or a socket there does not compile. Do not look for a way around that. Send a request.

## Steps

1. Add `Dep { name: "zrowui_lane" }` to `package.blood`.
2. List the work as `enum Job`. Give `Msg` a variant for each result, and one for a failure.
3. Write the slow functions as ordinary functions with their `needs`. They know nothing of threads.
4. Write `beside`, the worker: one line for each `Job`.
5. In `update` send the request and show that it is on its way. The answer is a later call of `update`.
6. Start the app with `run_jobs` (or the 1-line `run_with_worker`) instead of `run`.

```blood
pub enum Job { Load(str), Primes(u64) }
pub enum Msg { Open(str), Loaded(str), Count, Counted(u64), Failed(str) }
pub struct State { pub text: str, pub line: str }

pub fn update(mut s: State, move m: Msg, jobs: zrowui_lane.LaneDesk<Job, Msg>) {
    match move m {
        .Open(path) => { s.line = "Reading…"; let _ = jobs.send(.Load(path)) }
        .Count => { s.line = "Counting…"; let _ = jobs.send(.Primes(1_000_000u64)) }
        .Loaded(text) => { s.line = ""; s.text = text }
        .Counted(n) => s.line = "$n primes"
        .Failed(why) => s.line = why
    }
}

pub fn do_it(move job: Job) -> Msg needs { std.sys.Fs } {
    match move job {
        .Load(path) => .Loaded(std.sys.Fs.read_text(path) catch { _ => return .Failed("$path cannot be read.") })
        .Primes(below) => .Counted(count_primes(below))
    }
}

fn beside(port: std.sync.Channel<zrowui_lane.LaneWorker<Job, Msg>>) needs { std.sys.Fs, zrowui_lane.LoopWake } {
    zrowui_lane.serve(port) { move job => do_it(move job) }
}

// In main, inside `provide { zrowui_ui.Native, zrowui_host.HostWakeC, zrowui_host.HostWake, std.sys.Host, std.tasks.PoolTasks }`:
let jobs: zrowui_lane.Lane<Job, Msg> = zrowui_lane.Lane.new()
let port = jobs.port
scope {
    let worker = fork { beside(port) }
    let _ = zrowui_ui.run_jobs<State, Msg, Job>(zrowui_ui.AppConfig.default_with("Name", 480u32, 420u32), State { text: "", line: "" }, view, update, jobs)
    worker.join_ok()
}
jobs.close()
```

The whole program with its `provide` list and `package.blood` is `app/jobs_demo`.

## Which worker

| Need | Take |
| --- | --- |
| Order matters (saves of a file, a database) | `Lane.new()` with `serve`: one thread, requests one after another |
| One slow request must not hold up the next | `Lane.wide(n)` and `n` forks of the same `beside` |
| A bounded pool of threads per request (default cap 64) | `Lane.new()` with `serve_each` (or `serve_each_max(port, cap, work)`); add `std.tasks.Tasks` to `needs` |
| A connection that lives long (agent, language server) | a thread that owns it: `LaneWorker.at(port)`, then `ears` below |
| Two kinds of work that must not wait for each other | two lanes |

A closure cannot be sent to a thread: Blood closures do not leave their function. So a new kind of work is one variant of `Job` and one line in `do_it`.

## A thread that holds a connection

`ears` waits for a request of the interface and for bytes on a descriptor in one place, without polling:

```blood
let .Some(l) = zrowui_lane.LaneWorker.at(port) else { return }
let ears = l.ears(fd.borrow()) catch { _ => { l.close(); return } }
loop {
    match ears.hear(l, .None) {              // .Some(ns) to wake up without a reason
        .Ask(a) => write_to(fd, a)
        .Readable => if !read_from(fd, l) { break }   // answers with l.answer(…); read until nothing is there
        .Quiet => ()                         // the time ran out
        .Stopped => break                    // the interface went, and all it asked for was heard
    }
}
ears.close()
l.close()
```

Several questions that belong together (create, upload, then send) are **one** request, done by the thread as a whole. Do not chain them through `update`: anything may happen between two messages.

## With several windows

`run_windows_jobs<State, Win, Msg, Job>(state, asks, jobs)` is `run_windows` with the lane; the threads and the end are as above. `update` of `Windows` has no lane, so the state keeps what it wants done: `asks: fn(mut State) -> Vec<Job>` takes it out once in each turn (`std.mem.replace(mut s.jobs, [])`). An answer comes to `Windows.update` with `from: .None` and an empty event. A descriptor or a process to wait for needs no worker: `run_windows_with`, see the skill `zrowui`.

## With a loop of your own

An app that does not use `run_jobs` keeps the `LaneDesk` and asks it once a turn: `for a in move desk.poll() { apply(mut state, move a) }` (or `desk.poll_up_to(cap)` to bound work per frame). `desk.send_urgent(ask)` jumps ahead of queued normal asks. An answer wakes the loop (`LoopWake`). `desk.busy()` is true while something is on its way.

## Traps

- **State moves on while the work runs.** Put into the request what the answer has to be checked against (path, id, a counter) and drop an answer that is for something else by now.
- **Say it at once.** Set "Reading…" or disable the button in the same `update` that sends the request.
- **A text counts as unsaved until the answer says it is written.** Do not close the document when the save was only asked for.
- **`Lane.close` drops what still waits.** `stop` first, then join the workers, then `close`: `stop` lets them finish what was asked for. `run_jobs` stops by itself.
- **The side that must finish owns the `Lane`.** A thread that has to do everything it was asked, also after the interface is gone, keeps the `Lane`; the interface gets only `lane.desk()`. A `Lane` can be sent to its thread through a channel.
- **A request that is itself `linear`**: send it with `desk.offer`, which gives it back when the lane was stopped, and end the lane with `close_with`.
- **`.Readable` is not a count.** Read until nothing is there, and take 0 bytes for the end of the connection.
- **Quiet background polling.** `l.next()` and `l.next_within()` call `LoopWake.wake()` on settle even when no answer was sent. Workers doing periodic idle polling use `l.next_quiet()`, `l.next_within_quiet(ns)`, `ears.hear_quiet(l, timeout)`, or `l.settle_quiet()` so idle polls settle `desk.busy()` without waking the UI loop (`l.answer(...)` still wakes).
- **Not everything is allowed beside.** AppKit, `MacosC` and the window belong to the main thread. A worker gets files, processes, the network and services declared `shareable`.

## Find what holds the main thread

The compiler does not see a long computation. `run` and `run_jobs` do: they name every stall over 250 ms on stderr with the functions it was in, innermost first. Build with `blood build --dev` to read their names. An app with a loop of its own starts `zrowui_platform_macos.MainGuard.start(threshold_ms, true)` after `loop_pump_begin`; `take()` gives the last `Stall { ms, frames }`, for a log.

## Test it

No thread is needed. `update` sends, the test is the worker:

```blood
test "a file is read beside the interface" {
    provide { std.sys.Host, zrowui_lane.LoopWakeQuiet } {
        let jobs: zrowui_lane.Lane<Job, Msg> = zrowui_lane.Lane.new()
        let desk = jobs.desk()
        let s = State { text: "", line: "" }
        update(mut s, .Open("/no/such/file"), desk)
        assert s.line == "Reading…" && desk.busy()
        jobs.stop()
        beside(jobs.port)                                   // does all that was asked for and returns
        assert zrowui_ui.take_answers(mut s, update, desk)  // what the loop does with the answers
        assert s.line == "/no/such/file cannot be read."
        desk.close()
        jobs.close()
    }
}
```
