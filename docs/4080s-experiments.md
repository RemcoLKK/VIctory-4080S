# Experiments on the 4080S fork, 2026-11-30

Machine: Ryzen 7 5800X3D (8 cores, 16 threads), RTX 4080 SUPER 16 GB, 64 GB RAM,
Windows 11, driver 621.01. Series S image at 960x540, DLSS Performance (preset M),
DLSS frame generation 6x, still view on the balcony of the user's save.

Method: an in-run A/B (`VICTORY_AB=10,<switch>`, diagnostics build): the switch flips
every 10 s and each phase's frames are compared with its neighbours'. Runs are not
compared with each other: the game's time of day and traffic change between runs,
and a run's frame time can differ by 15% from the next one in the same view.

## Outcome

Three changes on branch `experiments`, none on `main`:

1. **The long stalls' tail is gone.** After the title stands still for a few seconds,
   DLSS frame generation's pacing held our queue for about 25 s of shrinking 4-0.2 s
   frames. Frame generation is now switched off for two presents after any present
   more than 250 ms late (`hitch_held`, `streamline.rs`). A 5 s stand made on purpose
   left one 5 s frame and nothing after it.
2. **The title's faulting stores go in beside the guards** (`VICTORY_STORE_BESIDE=1`,
   upstream's, now a play default): +3.3% frames.
3. **The card meter times one list in eight**: +1.4% frames.

Together +5.1% frames (median -2.8 ms) in a still view: about 17 frames a second, not
25. The title's own stands (5-27 s with no submission at all) remain; their cause is
not known.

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
| Card meter off (no timestamps and resolve on the ~257 lists a frame) | +1.0% frames (±0.5% standard error), 10 of 14 phase pairs |
| Card meter timing one list in eight (`VICTORY_CARD_METER_EVERY`, on `experiments`) against every list | +1.4% frames (±0.35%), better in 14 of 14 phase pairs |
| Landing on 8 threads instead of 4 (`VICTORY_LAND_THREADS`) | Neutral (-0.3% ±0.6%); the merge's wall time hardly changes (4.2 vs 4.6 ms) |
| Texture read-backs not landed at all (upper bound for landing them faster) | Neutral (-0.6% ±0.3%): the relay's ~15 ms a frame of landing (4-5 ms of it the ocean's texture read-backs, ~20 a frame) is not on the frame's critical path |
| Sending on a thread of its own (`VICTORY_SUBMIT_SPLIT=1`, with `VICTORY_RELAY_COPY=1`) | Neutral (+0.1% ±0.3%); preparing -1.7 ms a frame |
| **The title's faulting stores done beside the guards (`VICTORY_STORE_BESIDE=1`)** | **+3.3% frames (±0.55%), better in 13 of 14 phase pairs; median -1.8 ms, p90 -2.1 ms; preparing 33.0 to 26.4 ms a frame.** On by default on `experiments` (`play.rs`) |
| Its `memcpy`/`memmove`/`memset` beside the guards too (`VICTORY_COPY_BESIDE=1`, stores beside on) | Neutral to worse (-0.8% ±0.5%) |
| A block opened after 16 faulting stores of what it held already in a frame (stores beside on; ~1,650 such faults a frame, most from three places in the title) | Neutral (-0.3% ±0.55%) |
| `VICTORY_RYZEN_PREP` flipped by the A/B (stores beside on) | No result: the device was lost 17 s into the world, in a phase with it on, after the submitting thread had prepared one submission for 14.7 s. Its buffer-view pass asks each worker for its part (`buffer_slots_of`) on its own, so a flip during a pass can leave slots in no part; whether the switch itself is at fault is not known. Not pursued |
| Frame generation's "block no client queues" mode | Neutral (earlier) |
| Two presents in the line (`VICTORY_SUBMIT_FRAMES=2`) | Same frames, worse pacing (earlier) |
| Helpers at the submitting thread's priority | Preparing -7%, frame -0.7%; on `main` (ca9a16de) |

Soak runs with stores beside the guards and the frame generation fix: 4, 8, 8 and 8
minutes of camera turning in the world (one of the 8-minute runs the plain release build
of `experiments`, the others the diagnostics build), no frame over 150 ms after the load
but one of 196 ms, no device loss, no error (16.1-19.3 frames a second). Last, the plain
release build of the branch as committed, the user's command line, 6 minutes turning: 20.5
frames a second, no frame over 100 ms in the world, no error.

Together (two-switch A/B over 6 minutes, `experiments` as committed against `main`'s
behaviour): **+5.1% frames (±0.34%), better in 9 of 9 phase pairs, median -2.8 ms, p90
-2.9 ms.** In this view that is about 16.5 to 17.3 frames a second, not 25.

Settings, measured the same way: frame generation 6x vs 2x costs 2.3% of the rendered
frames, 6x vs off 4.5%; DLSS preset M costs nothing against E on this card.

## The long stalls: a hitch, then frame generation's tail

The rare runs of 1-1.5 s frames a minute into the world (2 of 7 runs before, two
more in today's diagnostics runs) have two parts:

1. The title stands still: no submission at all for 5.3 s in one run and 26.6 s in
   another (the card 0% busy, "nothing of ours queued"). Cause not found yet.
2. After a stand of a few seconds, with frame generation on, every fourth frame waits
   for a while that shrinks by about 0.8 each time: 5.3 s, then 3.6, 2.9, 2.3, 1.9, 1.5,
   1.2, 0.95, 0.75, 0.56, 0.31 s, about 25 s in all. The card is idle (nvidia-smi 0-1%)
   with our work queued, and the submitting thread waits in settles for "lists in the
   air".

Made on purpose (the game's process suspended for 5 s once the world ran, same
build, same view):

| Run | After the 5 s stand |
|---|---|
| Frame generation 6x | 4.2, 3.4, 2.9, 2.4, 1.9, 1.6, 1.3, 1.0, 0.8, 0.6, 0.4, 0.2 s frames, one in four, for 25 s |
| Frame generation off (`VICTORY_FRAMEGEN=0`) | Nothing: the next frame over 100 ms came 11 s later |

So the tail is frame generation's pacing after a long interval, not the title or the
layer.

**Fix (branch `experiments`, `hitch_held` in `streamline.rs`):** at a present more than
250 ms after the one before, frame generation is switched off for two presents and on
again (resources retained), so its pacing starts afresh. Same test, frame generation 6x
with the fix: one frame of 5.04 s, then normal frames (the next one over 90 ms came 21 s
later, at 95 ms). `VICTORY_FG_HITCH_MS=0` turns it off; `VICTORY_FG_HITCH_PRESENTS` sets
how many presents it holds (2).

A 1.5 s stand the same way: with the fix off (`VICTORY_FG_HITCH_MS=0`), 1.55, 1.25,
1.01, 0.80, 0.60, 0.40, 0.20 s frames over 7 s; with it on, the one 1.54 s frame and
nothing after it.

Seen once in ten runs with the fix (the last soak): during the load into the world,
Streamline logged "Failed to find global tag" for depth and motion vectors five times
in 7 s, while frame generation stayed on over frames the title drew without its
upscaling. The fix only ever holds frame generation off; the other nine runs had none.

## Upstream 84bd61e2 merged (evening)

On the user's call, upstream's main as of 84bd61e2 (519 commits after 41adb551) went
into `experiments` (bf975588), and `main` was moved to it. Four files conflicted:

- The helpers' priority (`cores.rs`): a number in `VICTORY_HELPER_PRIORITY` comes first
  (upstream's), else the submitting thread's priority (`VICTORY_HELPERS_AT_SUBMIT`), else
  above normal.
- Retired objects: upstream gave them a thread of its own as well (`victory-bury`). Ours
  (`victory-graveyard`: off the frame's cores, `VICTORY_GRAVEYARD=0` turns it off) is kept
  and upstream's is taken out of `bury`.
- `VICTORY_FLUSH_SIFT` and `VICTORY_FRONT_SIFT`: upstream's versions, now on by default.
- `list.rs`, `watch.rs`: upstream's, with our vectors' sizes and the diagnostics timer.

Tests: 1,224 pass; two fail as they do on upstream (`bindings_record_no_work`,
`every_switch_of_the_translator_is_in_the_key`).

What upstream changes for play here:

- New play defaults from upstream's 1440p route bench (15.7 to 17.4-18.4 frames a second
  there): `VICTORY_CARD_ALL`, `UAV_FOLD`, `WAIT_SHARE`, `QUIET_WAITS`,
  `TEXTURE_SOFT_MB=3000`, `LAZY_COMPARE_MB=64`, `LAZY_NARROW`, `TABLE_SAME`,
  `CARD_CPU_FILE`.
- Every draw waits for its pipeline (`VICTORY_PIPELINE_WAIT_ALL`, on): a hitch the first
  time a pipeline is needed, instead of things missing from the picture.
- The shader cache (`shaders` and `pipelines`) is deleted at the first start of a build
  whose translator differs (`VICTORY_KEEP_OLD_SHADERS=1` keeps it). The preload makes the
  shaders again (about a minute here), but the driver makes each pipeline when a scene
  first needs it. The first run after the merge held one frame for 35 s right after the
  load (175 pipelines being made), then had frames of 0.5-5 s for about two minutes. The
  second run, in daylight, had 29 frames over 100 ms (up to 0.96 s), each at a pipeline
  made for the first time. Frame generation's hitch hold (above) fired 17 and 16 times,
  with no tail after any of them. The driver keeps pipelines by program path: another copy
  of `victory.exe` makes its own.

Measured with plain release builds, the user's command line and 6 minutes of camera
turning at the balcony. These are separate runs, not an A/B, and the game's clock carries
on from run to run (night, then dawn, then day):

| Run | Scene | Frames a second (median) | Frame | Card idle, nothing of ours queued | Title's lists on the card |
|---|---|---|---|---|---|
| `experiments` before the merge (f39767f8) | night | 20.6 | 48.5 ms | 10.5 ms | 32.1 ms |
| Merged, first run (pipelines being made for the first 3 minutes) | night | 24.8 | 40.4 ms | 4.2 ms | 30.0 ms |
| Merged, second run | day | 15.8 | 63.2 ms | 2.7 ms | 56.1 ms |

In the night view the card's own work is about the same, and it waits for us 6 ms less a
frame: once the pipelines were made, 24-25 frames a second a minute (the panel showed
26.4 at the end). In daylight the frame is the card's (96% busy). The two daylight soaks
before the merge (diagnostics builds) had 42.6 and 50.4 ms of the title's lists on the
card, against 56.1 ms here, with more people and traffic in this run (8,526 draws a frame
against 8,128-8,184). That cannot be told apart from the scene without an in-run A/B,
which two builds cannot have. No errors and no device loss in either run.

The user's own `target\release\victory.exe`, rebuilt from the merged `main`, then had its
first start: the preload took 2.7 minutes, then the driver made the pipelines for that
program's path as the scene needed them. Over 3 minutes of turning in daylight: 16.7
frames a second, 20 frames over 100 ms (up to 1.0 s, at pipelines made for the first
time), 16 hitch holds with frame generation back on 6x after each, no error.

The particles' light from local lights is still left out on 32-lane hosts (ce277018,
`VICTORY_PARTICLE_LIGHT=1` runs it). Upstream now runs those programs as local waves
(38c1d10a: indoors 4-8 to 26-31 frames a second on an RTX 5070), which may make leaving
them out unnecessary; not measured here.

## With `VICTORY_PORT_CONSTANTS` off, the submitting thread is the limit (2026-12-01)

The user's F1 setting `VICTORY_PORT_CONSTANTS=1` left the card reading the title's 185 MB
graphics heap over the bus and slowed every pass that writes large targets: starts came out
fast (24.4 frames a second) or slow (20.7) at random. With it off, 26.2-27.2 in the same
view at every start. The user's next session, 88 minutes in the world: 25.5 frames a second
(18.4 in the 39 minutes before, with it on), no errors, no device loss.

In that session the submitting thread works nearly the whole frame, so it sets the pace, and
the card waits for it:

| Frame (median of a second) | Seconds | Submitting thread works | Refreshes of host copies | Card busy |
|---|---|---|---|---|
| under 30 ms | 1090 | 25.9 ms | 7.9 ms | 78% |
| 36-42 ms | 947 | 37.6 ms | 11.3 ms | 76% |
| 50-60 ms | 839 | 50.2 ms | 18.5 ms | 70% |
| over 60 ms | 578 | 58.8 ms | 24.1 ms | 64% |

The refreshes grow most: 6,500 to 9,400 a frame, 5,700 to 8,200 of them known to copy nothing.
A diagnostics run in the same house adds, for all threads: 16.4 ms a frame changing
protections (416 blocks made read-only, about 39 us each) and 6.2 ms waiting for the guards.

In-run A/Bs, still view in the house, diagnostics build, the user's command line:

| Change | Result |
|---|---|
| `VICTORY_SUBMIT_SPLIT=1` with `VICTORY_OFF_LINE=1` (Biskwit's split, now a play default) | +3.0% frames (10 of 14 pairs); again +6.5% and +6.4% (7 and 6 of 10); preparing 4-6 ms a frame shorter; no errors |
| `VICTORY_HEAP_LOOK_QUIET=1` | +1.8% / +2.2% (6 and 4 of 10): within noise, not taken |

Every A/B of 2026-11-29 and -30 ran with `VICTORY_PORT_CONSTANTS=1` and the card the
limit: what shortened only the submitting thread could not show then, so those results
(`SUBMIT_SPLIT` measured neutral among them) may be worth measuring again.

## The flashing skin, and pages sent up whole (2026-12-01, morning)

The user's "flickering textures": the player character's skin went black, and his tank top
white, for one to four frames, about one frame in five in the balcony scene. The pop watch
(`VICTORY_POP_WATCH`, diagnostics) counts such blips; a slot trace (`crate::slottrace`, also
diagnostics) logs per frame what each texture's slots showed (made, kept, the neutral texture,
null, flips, host copies made, uploads), around blips and in calm frames.

What did not change the flashes (in-run A/Bs, house and balcony, 5-20 minutes each):
`VICTORY_KEEP_SHOWN`, `VICTORY_STORE_BESIDE`, `VICTORY_SHOW_AFTER`, `VICTORY_SHOW_NEW_LATER`,
the heaps' round asked at the preparing again (`HEAP_SYNC_AT_SUBMIT` and `HEAP_SYNC_FIRST`
off), `VICTORY_UAV_FOLD`, `VICTORY_TABLE_SAME`, two ways of showing resident textures at once
instead of the neutral one, and in whole runs `VICTORY_PORT_CONSTANTS=1` and
`VICTORY_TEXTURE_SOFT_MB=0`. A caution for such A/Bs: the large blips come in clusters, so
counting frames with them is noisy. One 20-minute run showed none with `UAV_FOLD` and
`TABLE_SAME` both off, and its repeat showed the most there.

What did: `VICTORY_SEND_CHANGED=1` (upstream b8bf6d51, opt-in until now, a play default from
here). A page of a title buffer taken again goes up to the card only where its dwords differ
from what the card was last sent; sent up whole, a page also went over what shaders had
written on the card and the title never touched. In-run A/B, 20 minutes, house scene:

| | `SEND_CHANGED` off | on |
|---|---|---|
| sent up a frame (`VICTORY_SEND_OWN`) | 31.1 MB (median 33.1) | 2.8 MB (median 1.2) |
| over the bus a frame | 27.1 MB | 12.2 MB |
| pop-watch frames with blips | 11.8% (346 of 2,936) | 1.2% (38 of 3,236) |
| frames with lone blocks | 595 | 50 |
| frames | | +1.1% +-1.1 (35 of 62 pairs), median -0.6 ms |

The preparing grows 2.4 ms a frame for the compare. On six cores (affinity 0xFFF, frame
generation off, a stand-in for a smaller PC; 10.6 of 12 hardware threads busy) the compare
costs: -1.9% +-0.9 frames (8 of 32 pairs better). It stays on for the pictures. Most of the bytes were one 174 MB title
buffer (0xb10000) the title writes again every frame with the same values (27.7 MB a frame).

Other in-run A/Bs of the morning (frames, paired phases):

| Change | Result |
|---|---|
| `VICTORY_TABLE_SAME` off vs on (play default) | on +7.1% and +7.6% (21 of 31 pairs, two runs): keep |
| `VICTORY_UAV_FOLD` with `TABLE_SAME` on | -1.1% and -1.4% (+-2%), p90 3 ms worse; left on, upstream measured it at 1440p where the card is the limit |
| `VICTORY_SUBMIT_FRAMES=2` (a present more in the line) | median 1.3-2.9 ms shorter, p90 worse, a frame more latency: not taken |
| `VICTORY_PLACED_READS`, `VICTORY_CUT_WAITING` | within noise; no submission was refused in the house, so `PLACED_READS` never acts there |
| `VICTORY_SHARED_TABLES` (with `PARK_TABLES`, `SAME_TABLES`) | within noise |
| `VICTORY_GUARD_HOT` with `SEND_CHANGED` on | -1.6% +-1.6; preparing +5 ms, blocks made read-only only 10% fewer |

Where the time goes now (release, house): the list threads take about 200 ms of CPU a frame
(4.8 cores), two thirds of it in descriptor tables (`State::tables`; 10,500 tables a frame made
afresh at 11 us, a quarter of the threads' time in the driver making views). The submitting
thread: `GetWriteWatch` 13%, copies 11%, the preludes 13%. All threads: about 20 ms a frame
changing protections for about 400 blocks made read-only again.

### Later that morning: hitches, residency, DLSS modes

- Hitches (20-minute soak, defaults): 55 frames over 100 ms (44 of 1,244 seconds in the
  world), the worst 265 ms at the world's first pipeline binds; the rest 130-180 ms near
  first binds of other pipelines, depth textures given their unordered-access twin, decoration
  bakes and waits for new card memory. No freeze of the title in the 20 minutes.
- `VICTORY_RESIDENT_LATER=1` (new memory paged in with `EnqueueMakeResident`, the wait moved
  to its first use): residency waits 42.9 -> 11.9 s in 20 minutes (longest 62.5 -> 19.4 ms),
  no device loss, but frames -0.2% +-1.1 in an in-run A/B (47 pairs): those waits are not
  where the frame waits. Off as before; diagnostics builds can A/B it now.
- `VICTORY_BAKE_SETTLE` (flights settled before a decoration bake reads title memory): one
  soak showed 20 of 79 bakes followed by a long frame (6 expected by chance), but an in-run
  A/B showed none either way (29 vs 35 frames over 100 ms in 10 minutes each, frames +0.05%,
  no colour noise with it off). Left on.
- Six-core stand-in (affinity 0xFFF, no frame generation), further in-run A/Bs:
  `VICTORY_CBV_ONCE` -16% (0 of 16 pairs), `VICTORY_ROOT_SAME`, `VICTORY_ROOT_TAILS`,
  `VICTORY_TEXBACK_SAME` within noise. Full CPU: `VICTORY_SNAP_BESIDE`, `VICTORY_SEND_BESIDE`,
  `VICTORY_DUE_INDEX`, `VICTORY_SETTLE_UNLOCKED` within noise; `VICTORY_GUARD_HOT=1000`
  halves the write faults (275 -> 150 a frame, protections 20 -> 5.5 ms) but the preparing
  goes 36 -> 87 ms (resting blocks count as written at every asking): -55%.
- DLSS Performance against Ultra Performance (release, bracketed runs, house): 24.8 / 25.3 /
  24.7 frames a second. The card is not the limit here, so the sharper mode costs about 2%.
- A palm tree's trunk that pops in and out for a frame near the character is a separate
  artifact (seen with `SEND_CHANGED` off as well), likely the vegetation culling.

## Leads not taken here

- Views of descriptor tables made per recording: 26,000-36,000 a frame at 2.9 us on the
  list threads (77-104 ms of CPU a frame, the largest single item there), against 0.7 us
  for one copied. About half had been made by some thread the frame before (24% by the same
  one); within one frame the lists share few (keeping a thread's views for the frame made
  15% fewer). A list of views kept from frame to frame and shared by the threads, checked
  against host copies made anew, is the CPU lever for smaller PCs (diagnostics: the
  `tnew.*` call-stats stages).
- Mesh shaders declare their maximum outputs (128 vertices, 128 primitives, about 26 KB a
  group) and cull every primitive first: the console's counts come from one lane's
  allocation request (`emit::lower`, `mesh_prologue`). Passing the real counts needs a
  barrier at a uniform point before the first output.
- The title's compute queue work could run beside the rest on a second host queue
  (`host::two_queues` plans it): at most 5.7 ms a frame in a still view.
- Write guards: about 300 covers a frame re-protect another view of a page the title
  writes every frame (console CPU and GPU mappings of the same memory), about 260
  `VirtualProtect` calls under the guards' lock; only 14% of them are adjacent.
- The title's own stands of 5-27 s (above): where its threads wait is not known yet.
  Sampling every thread of the game while frames stop would show it.
- Resizable BAR: turning it on in the BIOS lets upstream's BAR options run (upstream
  measured 36 to 32 ms a frame in a captured frame).
