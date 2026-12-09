//! Touch gestures for phones and tablets: one finger pans the map (or scrolls the
//! panel it started on), two fingers pinch-zoom, and a short tap selects like a click.
//! With no touchscreen nothing changes: every value stays at rest.

use bevy::input::touch::Touches;
use bevy::picking::hover::HoverMap;
use bevy::prelude::*;

/// A finger must travel this far (logical px) before a touch counts as a drag;
/// below it, lifting the finger is a tap.
const DRAG_THRESHOLD_PX: f32 = 14.0;
/// Pinch is ignored while the two fingers are almost on top of each other.
const MIN_PINCH_SPAN_PX: f32 = 12.0;

/// This frame's gesture result, read by the camera, map picking and panel scroll.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct TouchGestures {
    /// Map drag in logical window pixels (screen direction, y down).
    pub pan_px: Vec2,
    /// Multiplier for the camera scale: below 1 zooms in (fingers spread).
    pub pinch: f32,
    /// A finished tap on the map, in logical window coordinates.
    pub tap: Option<Vec2>,
    /// Finger drag on a HUD panel, in logical pixels (y down).
    pub ui_scroll_px: f32,
    /// True while a gesture on the map is in progress.
    pub map_gesture: bool,
}

impl Default for TouchGestures {
    fn default() -> Self {
        Self {
            pan_px: Vec2::ZERO,
            pinch: 1.0,
            tap: None,
            ui_scroll_px: 0.0,
            map_gesture: false,
        }
    }
}

/// One pressed finger: current, previous-frame and starting position.
#[derive(Debug, Clone, Copy)]
pub struct Finger {
    pub position: Vec2,
    pub previous: Vec2,
    pub start: Vec2,
}

/// Remembers what the current gesture is, from the first finger down to the last up.
#[derive(Debug, Default)]
pub struct GestureTracker {
    active: bool,
    over_ui: bool,
    dragging: bool,
    multi_touch: bool,
}

impl GestureTracker {
    /// `fingers`: fingers still pressed; `released`: positions lifted this frame;
    /// `started_over_ui`: whether a new first finger landed on a HUD panel.
    pub fn update(
        &mut self,
        fingers: &[Finger],
        released: &[Vec2],
        started_over_ui: bool,
    ) -> TouchGestures {
        let mut out = TouchGestures::default();
        if !self.active && !fingers.is_empty() {
            *self = Self {
                active: true,
                over_ui: started_over_ui,
                ..Self::default()
            };
        }
        if !self.active {
            return out;
        }
        if fingers.len() >= 2 {
            self.multi_touch = true;
        }

        match fingers {
            [one] if self.over_ui => out.ui_scroll_px = one.position.y - one.previous.y,
            [one] => {
                if one.position.distance(one.start) > DRAG_THRESHOLD_PX {
                    self.dragging = true;
                }
                if self.dragging {
                    out.pan_px = one.position - one.previous;
                }
            }
            [a, b, ..] if !self.over_ui => {
                let span_now = a.position.distance(b.position);
                let span_before = a.previous.distance(b.previous);
                if span_now > MIN_PINCH_SPAN_PX && span_before > MIN_PINCH_SPAN_PX {
                    out.pinch = span_before / span_now;
                }
                out.pan_px = (a.position + b.position) * 0.5 - (a.previous + b.previous) * 0.5;
            }
            _ => {}
        }
        out.map_gesture = !self.over_ui && (self.dragging || self.multi_touch);

        if fingers.is_empty() {
            if let [last] = released {
                if !self.over_ui && !self.dragging && !self.multi_touch {
                    out.tap = Some(*last);
                }
            }
            self.active = false;
        }
        out
    }
}

pub(crate) fn read_touch_gestures(
    touches: Res<Touches>,
    hover_map: Res<HoverMap>,
    q_nodes: Query<(), With<Node>>,
    mut tracker: Local<GestureTracker>,
    mut gestures: ResMut<TouchGestures>,
) {
    let fingers: Vec<Finger> = touches
        .iter()
        .map(|t| Finger {
            position: t.position(),
            previous: t.previous_position(),
            start: t.start_position(),
        })
        .collect();
    let released: Vec<Vec2> = touches.iter_just_released().map(|t| t.position()).collect();
    let started_over_ui = touches.any_just_pressed()
        && hover_map.iter().any(|(pointer, hits)| {
            pointer.is_touch() && hits.keys().any(|&entity| q_nodes.contains(entity))
        });
    let result = tracker.update(&fingers, &released, started_over_ui);
    if *gestures != result {
        *gestures = result;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finger(start: (f32, f32), previous: (f32, f32), position: (f32, f32)) -> Finger {
        Finger {
            start: Vec2::new(start.0, start.1),
            previous: Vec2::new(previous.0, previous.1),
            position: Vec2::new(position.0, position.1),
        }
    }

    #[test]
    fn short_touch_is_a_tap() {
        let mut t = GestureTracker::default();
        let down = t.update(
            &[finger((100., 100.), (100., 100.), (100., 100.))],
            &[],
            false,
        );
        assert_eq!(down.tap, None);
        assert_eq!(down.pan_px, Vec2::ZERO);
        let jitter = t.update(
            &[finger((100., 100.), (100., 100.), (104., 103.))],
            &[],
            false,
        );
        assert_eq!(
            jitter.pan_px,
            Vec2::ZERO,
            "small jitter must not move the map"
        );
        let up = t.update(&[], &[Vec2::new(104., 103.)], false);
        assert_eq!(up.tap, Some(Vec2::new(104., 103.)));
    }

    #[test]
    fn drag_pans_and_is_not_a_tap() {
        let mut t = GestureTracker::default();
        t.update(
            &[finger((100., 100.), (100., 100.), (100., 100.))],
            &[],
            false,
        );
        let drag = t.update(
            &[finger((100., 100.), (100., 100.), (130., 90.))],
            &[],
            false,
        );
        assert_eq!(drag.pan_px, Vec2::new(30., -10.));
        assert!(drag.map_gesture);
        let up = t.update(&[], &[Vec2::new(130., 90.)], false);
        assert_eq!(up.tap, None);
    }

    #[test]
    fn spreading_two_fingers_zooms_in() {
        let mut t = GestureTracker::default();
        let pinch = t.update(
            &[
                finger((100., 100.), (100., 100.), (90., 100.)),
                finger((200., 100.), (200., 100.), (210., 100.)),
            ],
            &[],
            false,
        );
        assert!((pinch.pinch - 100. / 120.).abs() < 1e-5);
        assert_eq!(pinch.pan_px, Vec2::ZERO, "midpoint did not move");
        // Lifting the fingers one by one never produces a tap.
        let one_left = t.update(
            &[finger((200., 100.), (210., 100.), (210., 100.))],
            &[Vec2::new(90., 100.)],
            false,
        );
        assert_eq!(one_left.tap, None);
        let up = t.update(&[], &[Vec2::new(210., 100.)], false);
        assert_eq!(up.tap, None);
    }

    #[test]
    fn touch_on_a_panel_scrolls_it_instead_of_the_map() {
        let mut t = GestureTracker::default();
        t.update(&[finger((50., 300.), (50., 300.), (50., 300.))], &[], true);
        let drag = t.update(&[finger((50., 300.), (50., 300.), (50., 260.))], &[], false);
        assert_eq!(drag.pan_px, Vec2::ZERO);
        assert_eq!(drag.ui_scroll_px, -40.);
        assert!(!drag.map_gesture);
        let up = t.update(&[], &[Vec2::new(50., 260.)], false);
        assert_eq!(up.tap, None, "panel buttons handle their own taps");
    }

    #[test]
    fn no_touch_leaves_everything_at_rest() {
        let mut t = GestureTracker::default();
        assert_eq!(t.update(&[], &[], false), TouchGestures::default());
    }
}
