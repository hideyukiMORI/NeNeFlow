use crate::controls::Controls;

pub(super) struct ScrollBar {
    track: [i32; 4],
    thumb: [i32; 4],
    last: usize,
    page: usize,
}

impl ScrollBar {
    pub(super) fn for_state(s: &Controls) -> Self {
        let [_, y, _, height] = s.report_bounds();
        let h = (height - 66).max(32);
        let page = (height / Controls::LINE_HEIGHT).max(1) as usize;
        let count = s.lines.len();
        let last = count.saturating_sub(page);
        let size = (h as usize * page / count.max(1)).clamp(24, h as usize) as i32;
        let travel = (h - size) as usize;
        let offset = (s.top.min(last) * travel / last.max(1)) as i32;
        let x = s.width - 25;
        Self {
            track: [x - 2, y, 4, h],
            thumb: [x - 5, y + offset, 10, size],
            last,
            page,
        }
    }

    pub(super) fn page(&self) -> usize {
        self.page
    }
    pub(super) fn last(&self) -> usize {
        self.last
    }

    pub(super) fn shapes(&self) -> Option<[[i32; 4]; 2]> {
        (self.last > 0).then_some([self.track, self.thumb])
    }

    pub(super) fn grab(&self, x: i32, y: i32) -> Option<i32> {
        let [a, b, _, h] = self.track;
        if self.last == 0 || !(a - 14..a + 18).contains(&x) || !(b..b + h).contains(&y) {
            return None;
        }
        let offset = y - self.thumb[1];
        Some(if (0..self.thumb[3]).contains(&offset) {
            offset
        } else {
            self.thumb[3] / 2
        })
    }

    pub(super) fn position(&self, y: i32, grab: i32) -> usize {
        let travel = (self.track[3] - self.thumb[3]).max(1);
        let delta = (y - grab - self.track[1]).clamp(0, travel) as usize;
        (delta * self.last + travel as usize / 2) / travel as usize
    }
}

#[test]
fn empty_short_and_long_documents() {
    let mut state = Controls::initial();
    state.height = 680;
    state.width = 900;
    assert!(ScrollBar::for_state(&state).shapes().is_none());
    state.show(&"line\n".repeat(1000));
    let bar = ScrollBar::for_state(&state);
    assert_eq!(bar.position(-500, 8), 0);
    assert_eq!(bar.position(1000, 8), 1000 - bar.page());
    assert_eq!(bar.grab(875, state.report_bounds()[1] + 8), Some(8));
    assert_eq!(bar.grab(820, state.report_bounds()[1] + 8), None);
    state.scroll(isize::MAX);
    let end = ScrollBar::for_state(&state);
    assert_eq!(end.thumb[1] + end.thumb[3], end.track[1] + end.track[3]);
}

#[test]
fn page_moves_by_visible_rows_and_resize_clamps_the_end() {
    let mut state = Controls::initial();
    state.height = 680;
    state.show(&"x\n".repeat(40));
    let page = ScrollBar::for_state(&state).page();
    state.key(winsafe::co::VK::NEXT);
    assert_eq!(state.top, page.min(40 - page));
    state.show(&"x\n".repeat(page * 2 + 1));
    state.key(winsafe::co::VK::NEXT);
    assert_eq!(state.top, ScrollBar::for_state(&state).page());
    state.scroll(isize::MAX);
    state.height = 1500;
    state.scroll(0);
    assert_eq!(state.top, 0);
}
