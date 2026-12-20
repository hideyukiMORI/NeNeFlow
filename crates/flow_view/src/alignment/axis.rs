use super::{Match, Point, RANGE};

type Ranked = ((f64, bool, f64), Match);

pub(super) struct Axis {
    prior: Option<f64>,
    scale: f64,
    best: Option<Ranked>,
    held: Option<Ranked>,
}

fn choose(slot: &mut Option<Ranked>, candidate: Ranked) {
    if slot.is_none_or(|old| candidate.0 < old.0) {
        *slot = Some(candidate);
    }
}

impl Axis {
    pub(super) fn new(prior: Option<f64>, scale: f64) -> Self {
        Self {
            prior,
            scale,
            best: None,
            held: None,
        }
    }
    pub(super) fn consider(
        &mut self,
        delta: f64,
        anchor: Point,
        (coordinate, gap, edge): (f64, f64, bool),
    ) {
        let distance = delta.abs() * self.scale;
        if distance > RANGE {
            return;
        }
        let candidate = ((distance, edge, gap.abs()), (delta, anchor));
        choose(&mut self.best, candidate);
        if Some(coordinate) == self.prior {
            choose(&mut self.held, candidate);
        }
    }
    pub(super) fn selected(self) -> Option<Match> {
        let ((distance, ..), best) = self.best?;
        if distance > 0.
            && let Some(((old, ..), held)) = self.held
            && old <= distance + 2.
        {
            return Some(held);
        }
        Some(best)
    }
}
#[test]
fn exact_match_wins_and_thresholds_use_screen_distance() {
    for scale in [0.5, 1., 2.] {
        let mut axis = Axis::new(Some(17.), scale);
        axis.consider(2. / scale, (17., 50.), (17., 1., false));
        axis.consider(0., (19., 50.), (19., 1., true));
        assert_eq!(axis.selected(), Some((0., (19., 50.))));
        let mut axis = Axis::new(Some(17.), scale);
        axis.consider(7. / scale, (17., 50.), (17., 1., false));
        assert_eq!(axis.selected(), None);
    }
}
