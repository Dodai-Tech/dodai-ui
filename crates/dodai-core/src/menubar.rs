//! The shared rule of a menu bar that runs out of room: how many titles fit, and what the
//! hidden ones become. A toolkit measures its titles (or estimates them with [`title_width`]),
//! asks [`fit`], shows that many titles and puts the rest in one overflow menu built by
//! [`overflow_rows`].

use crate::menu::MenuRow;

/// How many titles (a prefix of `widths`) fit in `available` px when `gap` px lie between
/// them. When not all fit, room is kept for the `overflow` button that holds the rest, so the
/// answer can be 0. A bar that fits entirely needs no overflow button and gets `widths.len()`.
pub fn fit(widths: &[f32], gap: f32, available: f32, overflow: f32) -> usize {
    let total =
        |n: usize| -> f32 { widths[..n].iter().sum::<f32>() + gap * n.saturating_sub(1) as f32 };
    if total(widths.len()) <= available {
        return widths.len();
    }
    (0..widths.len())
        .rev()
        .find(|&n| {
            let used = total(n) + if n > 0 { gap } else { 0.0 } + overflow;
            used <= available
        })
        .unwrap_or(0)
}

/// A rough width of a title: for toolkits that cannot measure text before layout.
pub fn title_width(label: &str, text_size: f32, padding: f32) -> f32 {
    label.chars().count() as f32 * text_size * 0.8 + padding * 2.0
}

/// The rows of the overflow menu: each hidden menu is a disabled heading with its rows under
/// it, groups divided by a rule. `menus` is every menu of the bar; `from` is how many are
/// still shown as titles. Also returns, for each pickable row, `(menu index, row index)`.
pub fn overflow_rows(
    menus: &[(String, Vec<MenuRow>)],
    from: usize,
) -> (Vec<MenuRow>, Vec<Option<(usize, usize)>>) {
    let mut rows = Vec::new();
    let mut map = Vec::new();
    for (m, (label, items)) in menus.iter().enumerate().skip(from) {
        if !rows.is_empty() {
            rows.push(MenuRow::separator());
            map.push(None);
        }
        rows.push(MenuRow::new(label.clone()).disabled());
        map.push(None);
        for (i, r) in items.iter().enumerate() {
            rows.push(r.clone());
            map.push(if r.separator { None } else { Some((m, i)) });
        }
    }
    (rows, map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fits_with_no_overflow_button() {
        assert_eq!(fit(&[40.0, 40.0, 40.0], 4.0, 130.0, 30.0), 3);
    }

    #[test]
    fn titles_drop_from_the_end_keeping_room_for_the_overflow_button() {
        // 3 titles need 128; 2 need 84 + 4 + 30 = 118 > 100, so only 1 (40 + 4 + 30 = 74).
        assert_eq!(fit(&[40.0, 40.0, 40.0], 4.0, 100.0, 30.0), 1);
        assert_eq!(fit(&[40.0, 40.0, 40.0], 4.0, 120.0, 30.0), 2);
        assert_eq!(fit(&[40.0, 40.0], 4.0, 20.0, 30.0), 0);
        assert_eq!(fit(&[], 4.0, 0.0, 30.0), 0);
    }

    #[test]
    fn the_overflow_menu_lists_hidden_menus_under_disabled_headings() {
        let menus = vec![
            ("File".to_string(), vec![MenuRow::new("Open")]),
            (
                "Edit".to_string(),
                vec![
                    MenuRow::new("Undo"),
                    MenuRow::separator(),
                    MenuRow::new("Cut"),
                ],
            ),
            ("View".to_string(), vec![MenuRow::new("Zoom")]),
        ];
        let (rows, map) = overflow_rows(&menus, 1);
        let labels: Vec<_> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, ["Edit", "Undo", "", "Cut", "", "View", "Zoom"]);
        assert!(rows[0].disabled && rows[4].separator && rows[5].disabled);
        assert_eq!(map[1], Some((1, 0)));
        assert_eq!(map[3], Some((1, 2)));
        assert_eq!(map[6], Some((2, 0)));
        assert_eq!(map[2], None);
    }

    #[test]
    fn a_title_is_wider_with_more_letters_and_padding() {
        assert!(title_width("Edit", 14.0, 8.0) < title_width("Preferences", 14.0, 8.0));
        assert!(title_width("A", 14.0, 8.0) > title_width("", 14.0, 8.0));
    }
}
