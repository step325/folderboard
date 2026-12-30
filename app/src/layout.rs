use crate::config::Bounds;

/// Top left corner for a new widget: the first place, column by column, that covers no other
/// widget. On a full screen it goes back to the first one.
pub fn free_spot(screen: Bounds, size: (u32, u32), gap: u32, others: &[Bounds]) -> (i32, i32) {
    let at = |origin: i32, offset: u32| origin.saturating_add_unsigned(offset);
    let offsets = |length: u32, size: u32| {
        let last = length.saturating_sub(size + gap).max(gap);
        (gap..=last).step_by((size + gap) as usize)
    };
    for dx in offsets(screen.width, size.0) {
        for dy in offsets(screen.height, size.1) {
            let spot = Bounds { x: at(screen.x, dx), y: at(screen.y, dy), width: size.0, height: size.1 };
            if !others.iter().any(|o| overlap(spot, *o)) {
                return (spot.x, spot.y);
            }
        }
    }
    (at(screen.x, gap), at(screen.y, gap))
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
        for _ in 0..8 {
            let (x, y) = free_spot(SCREEN, size, 40, &placed);
            let new = Bounds { x, y, width: size.0, height: size.1 };
            assert!(placed.iter().all(|o| !overlap(new, *o)));
            assert!(x >= 1920 && x + 340 <= 3840 && y + 480 <= 1080, "{x},{y}");
            placed.push(new);
        }
        assert_eq!(free_spot(SCREEN, size, 40, &placed), (1960, 40), "full");
    }

    #[test]
    fn a_screen_smaller_than_the_widget_still_gives_a_place() {
        let tiny = Bounds { x: 0, y: 0, width: 200, height: 100 };
        assert_eq!(free_spot(tiny, (340, 480), 40, &[]), (40, 40));
    }
}
