//! Diagnostics for the pop watch (`VICTORY_POP_WATCH`): what happened to the
//! title's texture slots and to host copies of textures, frame by frame, by
//! texture (title address, format, size). The pop watch prints the frames
//! around one whose picture had blips, and every 25th frame without (to
//! compare): which textures' slots were made, kept on what they showed, given
//! the neutral texture or made null meanwhile, and which textures were given a
//! host copy or an upload.
//!
//! For the player character's skin read as black for one to four frames in
//! ~18 % of frames (pop watch, 2026-12-01).

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use crate::descriptor::View;

/// What happened to a slot showing a texture, or to a texture.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub(crate) enum Cause {
    /// The record is no view of ours (any more): null.
    Unknown,
    /// Written outside a draw and left for later: the neutral texture.
    LaterNeutral,
    /// The same, a null view.
    LaterNull,
    /// The same, what it showed kept meanwhile: the same texture.
    LaterKept,
    /// The same, another texture kept meanwhile (`VICTORY_KEEP_SHOWN`): one of
    /// the same description elsewhere.
    KeptMoved,
    /// ... one of the same format and shape in another size.
    KeptSized,
    /// ... any other of the same dimension.
    KeptOther,
    /// The texture such a slot went on showing (the old one).
    KeptOld,
    /// Made at once.
    Made,
    /// Made at once, which failed: the neutral texture.
    MadeNeutral,
    /// The same, a null view.
    MadeNull,
    /// Of a texture made while submissions begun before may run
    /// (`VICTORY_SHOW_NEW_LATER`): the neutral texture meanwhile.
    NewNeutral,
    /// The same, a null view.
    NewNull,
    /// The same, what it showed kept meanwhile.
    NewKept,
    /// Shown after its texture's upload (`VICTORY_SHOW_AFTER`): the neutral
    /// texture meanwhile.
    AfterNeutral,
    /// The same, a null view.
    AfterNull,
    /// A slot held back is made now.
    Flipped,
    /// A slot held back is given up (written again, or its memory went).
    FlipDropped,
    /// A slot held back could not be made: it goes on showing what it did.
    FlipFailed,
    /// Made null or neutral again (its texture gone, evicted, or stale).
    Unmade,
    /// A texture given its host copy.
    CopyMade,
    /// A texture's upload recorded into a list.
    Upload,
}

impl Cause {
    fn short(self) -> &'static str {
        match self {
            Cause::Unknown => "unk",
            Cause::LaterNeutral => "LN",
            Cause::LaterNull => "L0",
            Cause::LaterKept => "LK",
            Cause::KeptMoved => "KM",
            Cause::KeptSized => "KS",
            Cause::KeptOther => "KX",
            Cause::KeptOld => "KO",
            Cause::Made => "M",
            Cause::MadeNeutral => "MN",
            Cause::MadeNull => "M0",
            Cause::NewNeutral => "NN",
            Cause::NewNull => "N0",
            Cause::NewKept => "NK",
            Cause::AfterNeutral => "AN",
            Cause::AfterNull => "A0",
            Cause::Flipped => "F",
            Cause::FlipDropped => "FD",
            Cause::FlipFailed => "FF",
            Cause::Unmade => "U",
            Cause::CopyMade => "C",
            Cause::Upload => "UP",
        }
    }

    /// Whether a slot shows something other than its texture after it.
    fn bad(self) -> bool {
        !matches!(self, Cause::Made | Cause::Flipped | Cause::CopyMade | Cause::Upload)
    }
}

/// A texture: title address (or the object's, with the top bit set),
/// format, width, height.
type Texture = (u64, u32, u32, u32);

/// Frames kept, the newest last: by cause and texture, how often.
static FRAMES: Mutex<VecDeque<(u64, HashMap<(Cause, Texture), u32>)>> = Mutex::new(VecDeque::new());
const KEPT_FRAMES: usize = 40;

fn of_resource(resource: usize) -> Texture {
    match crate::resource::texture_memory(resource as crate::object::This) {
        Some((at, desc)) if !at.is_null() => {
            // SAFETY: 56 bytes in the description's layout.
            let w = unsafe { std::ptr::from_ref(&desc).cast::<[u32; 14]>().read_unaligned() };
            (at as u64, w[8], w[4], w[6])
        }
        _ => (resource as u64 | 1 << 63, 0, 0, 0),
    }
}

fn of_view(view: &View) -> Option<Texture> {
    match view {
        View::Placed(_, resource, desc) => {
            Some((u64::from(desc[10]) | u64::from(desc[11]) << 32, resource[8], resource[4], resource[6]))
        }
        View::Shader(r, _) | View::Unordered(r, _, _) => Some(of_resource(*r)),
        _ => None,
    }
}

/// A slot showing (or written with) `view` met `cause`.
pub(crate) fn view(cause: Cause, view: &View) {
    if crate::popwatch::on()
        && let Some(texture) = of_view(view)
    {
        note(cause, texture);
    }
}

/// The title texture object `resource` met `cause`.
pub(crate) fn resource(cause: Cause, resource: usize) {
    if crate::popwatch::on() {
        note(cause, of_resource(resource));
    }
}

/// A slot whose view is not known any more met `cause`.
pub(crate) fn unknown(cause: Cause) {
    if crate::popwatch::on() {
        note(cause, (0, 0, 0, 0));
    }
}

fn note(cause: Cause, texture: Texture) {
    let frame = crate::frame::current();
    let mut frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let at = match frames.iter().rposition(|(f, _)| *f == frame) {
        Some(at) => at,
        None => {
            frames.push_back((frame, HashMap::new()));
            while frames.len() > KEPT_FRAMES {
                frames.pop_front();
            }
            frames.len() - 1
        }
    };
    *frames[at].1.entry((cause, texture)).or_default() += 1;
}

/// The frame number this trace keys by, now.
pub(crate) fn now() -> u64 {
    crate::frame::current()
}

/// What happened in frames `from..=to`: the slots that showed something other
/// than their texture (at most `most`, the most frequent first), then the
/// textures made, uploaded and shown (at most `most` again). Each entry is
/// `cause:format:width x height@address*count`.
pub(crate) fn told(from: u64, to: u64, most: usize) -> String {
    let mut sum: HashMap<(Cause, Texture), u32> = HashMap::new();
    let mut frames_seen = 0;
    {
        let frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
        for (_, map) in frames.iter().filter(|(f, _)| (from..=to).contains(f)) {
            frames_seen += 1;
            for (k, n) in map {
                *sum.entry(*k).or_default() += n;
            }
        }
    }
    let (mut bad, mut good): (Vec<_>, Vec<_>) = sum.into_iter().partition(|((c, _), _)| c.bad());
    let order = |v: &mut Vec<((Cause, Texture), u32)>| v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    // Of textures a material would use (256 texels or more on a side): every
    // slot not shown its texture, whatever its count (the ring's thousands of
    // small and null ones crowd them out of a list by count).
    let mut large: Vec<_> = bad
        .iter()
        .chain(good.iter())
        .filter(|((c, (at, _, w, h)), _)| {
            *c != Cause::Unknown && *at >> 63 == 0 && (*w).max(*h) >= 256
        })
        .cloned()
        .collect();
    order(&mut large);
    order(&mut bad);
    order(&mut good);
    let show = |v: &[((Cause, Texture), u32)]| {
        v.iter()
            .take(most)
            .map(|((c, (at, format, w, h)), n)| format!("{}:{format}:{w}x{h}@{at:x}*{n}", c.short()))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let show_all = |v: &[((Cause, Texture), u32)]| {
        v.iter()
            .take(400)
            .map(|((c, (at, format, w, h)), n)| format!("{}:{format}:{w}x{h}@{at:x}*{n}", c.short()))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let totals = |v: &[((Cause, Texture), u32)]| {
        let mut by: std::collections::BTreeMap<&'static str, u32> = std::collections::BTreeMap::new();
        for ((c, _), n) in v {
            *by.entry(c.short()).or_default() += n;
        }
        format!("{by:?}")
    };
    format!(
        "{frames_seen} frames; not their texture {} [{}]; made {} [{}]; large not shown [{}]",
        totals(&bad),
        show(&bad),
        totals(&good),
        show(&good),
        show_all(&large)
    )
}
