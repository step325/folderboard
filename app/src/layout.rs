use crate::config::Bounds;

/// Top left corner for a new widget: the leftmost, then highest, place on the screen that
/// covers no other widget. On a full screen, places step diagonally from the top left.
pub fn free_spot(screen: Bounds, size: (u32, u32), gap: u32, others: &[Bounds]) -> (i32, i32) {
    let after = |start: i32, length: u32| start.saturating_add_unsigned(length.saturating_add(gap));
    let first = (after(screen.x, 0), after(screen.y, 0));
    // The corner of a free place always lines up with the screen edge or with another widget.
    let mut xs: Vec<i32> = others.iter().map(|o| after(o.x, o.width)).chain([first.0]).collect();
    let mut ys: Vec<i32> = others.iter().map(|o| after(o.y, o.height)).chain([first.1]).collect();
    xs.sort_unstable();
    ys.sort_unstable();
    let fits = |spot: Bounds| {
        spot.x >= first.0
            && spot.y >= first.1
            && spot.x.saturating_add_unsigned(spot.width) <= screen.x.saturating_add_unsigned(screen.width)
            && spot.y.saturating_add_unsigned(spot.height) <= screen.y.saturating_add_unsigned(screen.height)
    };
    let spots = xs.iter().flat_map(|x| ys.iter().map(|y| Bounds { x: *x, y: *y, width: size.0, height: size.1 }));
    let free = spots.into_iter().find(|s| fits(*s) && !others.iter().any(|o| overlap(*s, *o)));
    free.map_or_else(|| cascade(first, gap, others), |s| (s.x, s.y))
}

/// The first diagonal step where no widget starts, so that a new one is always noticed.
fn cascade(first: (i32, i32), gap: u32, others: &[Bounds]) -> (i32, i32) {
    let step = |n: u32| {
        let offset = gap.saturating_mul(n);
        (first.0.saturating_add_unsigned(offset), first.1.saturating_add_unsigned(offset))
    };
    let taken = |spot: &(i32, i32)| others.iter().any(|o| (o.x, o.y) == *spot);
    (0..10).map(step).find(|spot| !taken(spot)).unwrap_or(first)
}

fn overlap(a: Bounds, b: Bounds) -> bool {
    let crosses = |a: i32, a_len: u32, b: i32, b_len: u32| {
        a < b.saturating_add_unsigned(b_len) && b < a.saturating_add_unsigned(a_len)
    };
    crosses(a.x, a.width, b.x, b.width) && crosses(a.y, a.height, b.y, b.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Bounds = Bounds { x: 1920, y: 0, width: 1920, height: 1080 };

    #[test]
    fn new_widgets_never_cover_others_until_the_screen_is_full() {
        let size = (340, 480);
        let mut placed: Vec<Bounds> = Vec::new();
        for _ in 0..10 {
            let (x, y) = free_spot(SCREEN, size, 40, &placed);
            let new = Bounds { x, y, width: size.0, height: size.1 };
            assert!(placed.iter().all(|o| !overlap(new, *o)));
            assert!(x >= 1920 && x + 340 <= 3840 && y + 480 <= 1080, "{x},{y}");
            placed.push(new);
        }
        assert_eq!(free_spot(SCREEN, size, 40, &placed), (2000, 80), "full: next to the first");
    }

    #[test]
    fn a_moved_widget_does_not_hide_the_space_around_it() {
        // In the way of every place of a fixed grid, yet there is room on its right.
        let moved = Bounds { x: 2100, y: 200, width: 1000, height: 700 };
        assert_eq!(free_spot(SCREEN, (340, 480), 40, &[moved]), (3140, 40));
        let elsewhere = Bounds { x: 100, ..moved };
        assert_eq!(free_spot(SCREEN, (340, 480), 40, &[elsewhere]), (1960, 40), "another monitor");
    }

    #[test]
    fn a_screen_smaller_than_the_widget_still_gives_a_place() {
        let tiny = Bounds { x: 0, y: 0, width: 200, height: 100 };
        assert_eq!(free_spot(tiny, (340, 480), 40, &[]), (40, 40));
    }
}
