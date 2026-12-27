//! Roving tab stop from plasma/keyboard.blood. The GPUI host owns native Tab order.
use super::focus::FocusTarget;
use gpui::Axis;

#[derive(Clone, Copy)]
pub struct KeyGroup {
    pub axis: Axis,
    pub rtl: bool,
    pub wrap: bool,
    pub activate_on_focus: bool,
}

impl Default for KeyGroup {
    fn default() -> Self {
        Self {
            axis: Axis::Horizontal,
            rtl: false,
            wrap: true,
            activate_on_focus: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Movement<T> {
    pub target: T,
    pub activate: bool,
}

pub struct RovingFocus<T> {
    cursor: Option<T>,
}

impl<T> Default for RovingFocus<T> {
    fn default() -> Self {
        Self { cursor: None }
    }
}
impl<T: Copy + Eq> RovingFocus<T> {
    pub fn stop(&self, order: &[FocusTarget<T>]) -> Option<T> {
        order
            .iter()
            .find(|item| !item.disabled && Some(item.id) == self.cursor)
            .or_else(|| order.iter().find(|item| !item.disabled))
            .map(|item| item.id)
    }
    pub fn activate(&mut self, order: &[FocusTarget<T>], from: T) -> Option<Movement<T>> {
        if !order.iter().any(|item| item.id == from && !item.disabled) {
            return None;
        }
        self.cursor = Some(from);
        Some(Movement {
            target: from,
            activate: true,
        })
    }
    pub fn navigate(
        &mut self,
        group: KeyGroup,
        order: &[FocusTarget<T>],
        from: T,
        key: &str,
    ) -> Option<Movement<T>> {
        let mut pos = order
            .iter()
            .position(|item| item.id == from && !item.disabled)?;
        let n = order.len();
        let forward = match (group.axis, key) {
            (_, "home") | (Axis::Vertical, "down") => true,
            (_, "end") | (Axis::Vertical, "up") => false,
            (Axis::Horizontal, "right") => !group.rtl,
            (Axis::Horizontal, "left") => group.rtl,
            _ => return None,
        };
        for step in 0..n {
            pos = match (step, key) {
                (0, "home") => 0,
                (0, "end") => n - 1,
                _ if forward && pos + 1 < n => pos + 1,
                _ if !forward && pos > 0 => pos - 1,
                _ if group.wrap => {
                    if forward {
                        0
                    } else {
                        n - 1
                    }
                }
                _ => return None,
            };
            if order[pos].disabled {
                continue;
            }
            let target = order[pos].id;
            if target == from {
                return None;
            }
            self.cursor = Some(target);
            return Some(Movement {
                target,
                activate: group.activate_on_focus,
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_disabled_and_keeps_manual_selection_separate() {
        let mut f = RovingFocus::default();
        let list = [0, 1, 2].map(|id| FocusTarget {
            id,
            disabled: id == 1,
        });
        let group = KeyGroup::default();
        assert_eq!(
            f.navigate(group, &list, 0, "right"),
            Some(Movement {
                target: 2,
                activate: false
            })
        );
        assert_eq!(f.stop(&list), Some(2));
        assert_eq!(f.navigate(group, &list, 1, "home"), None);
        assert_eq!(f.activate(&list, 1), None);
        assert_eq!(f.stop(&list[..2]), Some(0));
        assert_eq!(f.stop(&[]), None);
        assert_eq!(f.navigate(group, &list, 2, "right").unwrap().target, 0);
    }
    #[test]
    fn rtl_vertical_and_clamping() {
        let mut f = RovingFocus::default();
        let list = [0, 1, 2].map(|id| FocusTarget {
            id,
            disabled: false,
        });
        let mut group = KeyGroup {
            rtl: true,
            wrap: false,
            activate_on_focus: true,
            ..Default::default()
        };
        assert_eq!(f.navigate(group, &list, 0, "right"), None);
        assert_eq!(
            f.navigate(group, &list, 0, "left"),
            Some(Movement {
                target: 1,
                activate: true
            })
        );
        group.axis = Axis::Vertical;
        assert_eq!(f.navigate(group, &list, 1, "down").unwrap().target, 2);
        assert_eq!(f.navigate(group, &list, 2, "home").unwrap().target, 0);
        assert_eq!(f.navigate(group, &list, 0, "end").unwrap().target, 2);
    }
}
