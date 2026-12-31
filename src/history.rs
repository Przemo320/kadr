use crate::project::*;
// Source pixels and compressed data are already shared via Arc.
#[derive(Clone)]
pub(crate) struct Revision {
    pub(crate) doc: Project,
    pub(crate) idx: usize,
    pub(crate) watch_idx: usize,
    pub(crate) version: u64,
}

pub(crate) fn same_content(a: &Project, b: &Project) -> bool {
    let id = |s: &Option<Source>| s.as_ref().map(|x| x.id);
    a.style == b.style
        && id(&a.icon) == id(&b.icon)
        && a.shots.len() == b.shots.len()
        && a.shots.iter().zip(&b.shots).all(|(x, y)| {
            x.src.id == y.src.id
                && x.text == y.text
                && id(&x.tablet) == id(&y.tablet)
                && id(&x.laptop) == id(&y.laptop)
        })
        && a.watch_shots
            .iter()
            .map(|x| x.id)
            .eq(b.watch_shots.iter().map(|x| x.id))
}

#[derive(Default)]
pub(crate) struct History {
    pub(crate) undo: Vec<Revision>,
    pub(crate) redo: Vec<Revision>,
    pub(crate) serial: u64,
    pub(crate) current: u64,
    pub(crate) saved: u64,
    pub(crate) dragging: bool,
}

impl History {
    pub(crate) fn trim(&mut self, current: &Project) {
        let mut ids: std::collections::HashSet<_> = current.all_sources().map(|x| x.id).collect();
        let mut bytes = 0u64;
        // Keep the nearest changes first and bound memory for discarded images.
        for stack in [&mut self.undo, &mut self.redo] {
            let count = stack
                .iter()
                .rev()
                .take(32)
                .take_while(|r| {
                    for src in r.doc.all_sources() {
                        if ids.insert(src.id) {
                            bytes += src.pixels() * 4 + src.raw.len() as u64;
                        }
                    }
                    bytes <= 256 * 1024 * 1024
                })
                .count();
            stack.drain(..stack.len() - count);
        }
    }
}
