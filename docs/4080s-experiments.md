# Experiments on the 4080S fork, 2026-11-30

Machine: Ryzen 7 5800X3D (8 cores, 16 threads), RTX 4080 SUPER 16 GB, 64 GB RAM,
Windows 11, driver 621.01. Series S image at 960x540, DLSS Performance (preset M),
DLSS frame generation 6x, still view on the balcony of the user's save.

Method: an in-run A/B (`VICTORY_AB=10,<switch>`, diagnostics build): the switch flips
every 10 s and each phase's frames are compared with its neighbours'. Runs are not
compared with each other: the game's time of day and traffic change between runs,
and a run's frame time can differ by 15% from the next one in the same view.

## What limits the frame

- The card: busy 40-58 ms of a 57-70 ms frame, at full clock and about 100 W. The time
  is spread over about 1,300 pipeline bindings a frame. The largest items are the vehicle
  G-buffer mesh passes (about 5.6 ms), instance culling (about 2.8 ms) and foliage.
- The title's own threads: in timelines of still frames, three of them were 23-34 ms
  of a 40 ms critical chain.
- The submitting thread: busy about 55 ms a frame. While it blocks in Present, the
  card is busy 95-98% of the time, so Present waits for the card. The card's idle time
  (9-14 ms a frame) falls while the thread prepares the next submissions.
- No one-sided change moved the frame more than about 1.5%.

## Measured in this run of experiments

| Change | Result |
|---|---|
| `VICTORY_WINDOWS_BAR_MB`, `VICTORY_WC_BAR` (copies in BAR memory) | Not available: resizable BAR is off on this PC (BAR1 256 MiB, no GPU upload heap) |
| `VICTORY_SEND_FREE_FIRST=1` | Neutral (139 vs 139 frames a phase) |
| `VICTORY_FLUSH_SIFT=1` + `VICTORY_FRONT_SIFT=1` | +1.3% frames, preparing -0.9 ms (weak) |
| `VICTORY_JOIN_PARTS` 8 vs 1 | Same frame time; 8 saves 5 ms of preparing that turns into waits for the card |
| Our floating threads kept off the title's time-critical core | -3% |
| `VICTORY_CARD_STEPS` stage 2 vs 1 | Neutral (+0.5%) |
| `VICTORY_GUARD_HOT` (hot pages left unguarded) | -3.6% |
| Keyboard scan reused for 2 ms | Neutral; the scan costs about 1% of one core |
| `VICTORY_LATE_FILLS=1`, `VICTORY_CUT_WAITING=1` | Neutral |
| `VICTORY_INDIRECT_BATCH` 3 vs 2 | Neutral frames, card time -0.9 ms |
| Submitting thread's core shared instead of its own | Neutral |
| 6 of the 8 list translators taking work | Neutral (135.9 vs 135.9 frames a phase) |
| Helpers kept awake 300 µs while a submission is prepared (`VICTORY_PASSES_HOT=300`, default 0) | Neutral (151.9 vs 151.9 frames a phase) |
| Frame generation's "block no client queues" mode | Neutral (earlier) |
| Two presents in the line (`VICTORY_SUBMIT_FRAMES=2`) | Same frames, worse pacing (earlier) |
| Helpers at the submitting thread's priority | Preparing -7%, frame -0.7%; on `main` (ca9a16de) |

Settings, measured the same way: frame generation 6x vs 2x costs 2.3% of the rendered
frames, 6x vs off 4.5%; DLSS preset M costs nothing against E on this card.

## Leads not taken here

- Mesh shaders declare their maximum outputs (128 vertices, 128 primitives, about 26 KB a
  group) and cull every primitive first: the console's counts come from one lane's
  allocation request (`emit::lower`, `mesh_prologue`). Passing the real counts needs a
  barrier at a uniform point before the first output.
- The title's compute queue work could run beside the rest on a second host queue
  (`host::two_queues` plans it): at most 5.7 ms a frame in a still view.
- Write guards: about 300 covers a frame re-protect another view of a page the title
  writes every frame (console CPU and GPU mappings of the same memory), about 260
  `VirtualProtect` calls under the guards' lock; only 14% of them are adjacent.
- Rare stalls of 1-1.5 s about a minute into the world (2 of 7 runs): the card idle with
  our work queued, after the first binds of pedestrian and skinned pipelines. Not
  reproduced on demand.
- Resizable BAR: turning it on in the BIOS lets upstream's BAR options run (upstream
  measured 36 to 32 ms a frame in a captured frame).
