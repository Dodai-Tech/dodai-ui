//! How one component follows its data and its pointer: its identity, animation, the selection and
//! the popup of the item under the pointer. The same names as gpui's `Follow` (`docs/NAMING.md`);
//! a chart or instrument reads the parts it needs.

use std::sync::Arc;

use dodai_core::NeedleResponse;
pub use dodai_core::PopupPlacement;

/// Told which item has the focus or was chosen (`None` when nothing has it any more).
pub type FocusFn = Arc<dyn Fn(Option<usize>) + Send + Sync>;

/// Text for item `i` of a chart (a popup's heading or body).
pub type ItemTextFn = Arc<dyn Fn(usize) -> String + Send + Sync>;

/// The popup's heading, body override, placement and whether the selected item's popup stays.
pub type PopupParts = (Option<ItemTextFn>, Option<ItemTextFn>, PopupPlacement, bool);

/// Animation identity and feel of one component.
#[derive(Clone)]
pub struct Follow {
    id: String,
    response: Option<NeedleResponse>,
    animated: bool,
    interactive: bool,
    on_focus: Option<FocusFn>,
    on_select: Option<FocusFn>,
    popup: bool,
    popup_title: Option<ItemTextFn>,
    popup_body: Option<ItemTextFn>,
    popup_placement: PopupPlacement,
    popup_pinned: bool,
    selected: Option<Option<usize>>,
    answers_input: bool,
    self_moving: bool,
}

impl std::fmt::Debug for Follow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Follow")
            .field("id", &self.id)
            .field("animated", &self.animated)
            .field("interactive", &self.interactive)
            .field("popup", &self.popup)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl Follow {
    fn with_id(id: String) -> Self {
        Self {
            id,
            response: None,
            animated: true,
            interactive: true,
            on_focus: None,
            on_select: None,
            popup: true,
            popup_title: None,
            popup_body: None,
            popup_placement: PopupPlacement::Beside,
            popup_pinned: true,
            selected: None,
            answers_input: false,
            self_moving: false,
        }
    }
    /// An id derived from the call site of the component's constructor.
    #[track_caller]
    pub fn here() -> Self {
        let l = std::panic::Location::caller();
        Self::with_id(format!("needle-{}:{}:{}", l.file(), l.line(), l.column()))
    }
    /// An id from a name, for components that already have one.
    pub fn named(id: &str) -> Self {
        Self::with_id(format!("follow-{id}"))
    }
    /// Turns following on or off for this component; off, it shows its value at once.
    #[must_use]
    pub fn animate(mut self, on: bool) -> Self {
        self.animated = on;
        self
    }
    /// Whether the component reacts to the pointer (hover readouts, click selection, tooltips).
    #[must_use]
    pub fn interactive(mut self, on: bool) -> Self {
        self.interactive = on;
        self
    }
    /// Marks this follow as the answer to input (a hover or selection easing) rather than ambient motion.
    #[must_use]
    pub fn answering_input(mut self) -> Self {
        self.answers_input = true;
        self
    }
    /// Marks the data as moving on its own (a feed, a simulation) rather than because of the user.
    #[must_use]
    pub fn self_moving(mut self, on: bool) -> Self {
        self.self_moving = on;
        self
    }
    /// Whether the component reacts to the pointer.
    pub fn is_interactive(&self) -> bool {
        self.interactive
    }
    /// Sets the callback told which item has the focus.
    #[must_use]
    pub fn focus(mut self, f: FocusFn) -> Self {
        self.on_focus = Some(f);
        self
    }
    /// Sets the callback told the new selection (`None` = cleared) on each click.
    #[must_use]
    pub fn select(mut self, f: FocusFn) -> Self {
        self.on_select = Some(f);
        self
    }
    /// The callback told the new selection, if one is set.
    pub fn select_fn(&self) -> Option<FocusFn> {
        self.on_select.clone()
    }
    /// Shows (default) or hides the popup of the hovered or selected item.
    #[must_use]
    pub fn with_popup(mut self, on: bool) -> Self {
        self.popup = on;
        self
    }
    /// Sets the popup's heading per item.
    #[must_use]
    pub fn with_popup_title(mut self, f: ItemTextFn) -> Self {
        self.popup_title = Some(f);
        self
    }
    /// Sets the popup's body per item, replacing the chart's own text.
    #[must_use]
    pub fn with_popup_body(mut self, f: ItemTextFn) -> Self {
        self.popup_body = Some(f);
        self
    }
    /// Sets where the popup sits.
    #[must_use]
    pub fn with_popup_placement(mut self, p: PopupPlacement) -> Self {
        self.popup_placement = p;
        self
    }
    /// Sets whether the selected item's popup stays open.
    #[must_use]
    pub fn with_popup_pinned(mut self, on: bool) -> Self {
        self.popup_pinned = on;
        self
    }
    /// The popup heading, body override, placement and pinning.
    pub fn popup_parts(&self) -> PopupParts {
        (
            self.popup_title.clone(),
            self.popup_body.clone(),
            self.popup_placement,
            self.popup_pinned,
        )
    }
    /// Whether the popup is shown.
    pub fn popup_on(&self) -> bool {
        self.popup
    }
    /// Takes the selection from the app (`None` = nothing selected).
    #[must_use]
    pub fn with_selected(mut self, i: Option<usize>) -> Self {
        self.selected = Some(i);
        self
    }
    /// The app's selection, if it owns it.
    pub fn selected_value(&self) -> Option<Option<usize>> {
        self.selected
    }
    /// The callback told which item has the focus, if one is set.
    pub fn focus_fn(&self) -> Option<FocusFn> {
        self.on_focus.clone()
    }
    /// A sibling identity for a second piece of state of the same component.
    pub fn sub(&self, name: &str) -> Self {
        Self {
            id: format!("{}/{name}", self.id),
            ..self.clone()
        }
    }
    /// The state key of this component: its id, plus the instance number when the id came from
    /// a call site (components built at the same spot in a loop).
    pub fn element_id(&self, instance: u32) -> String {
        if self.id.starts_with("needle-") {
            format!("{}#{instance}", self.id)
        } else {
            self.id.clone()
        }
    }
    /// Replaces the id.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
    /// Overrides the design's response.
    #[must_use]
    pub fn response(mut self, r: NeedleResponse) -> Self {
        self.response = Some(r);
        self
    }
    /// The response set with [`Follow::response`].
    pub fn response_value(&self) -> Option<NeedleResponse> {
        self.response
    }
    /// Whether this follow answers input.
    pub fn is_answering_input(&self) -> bool {
        self.answers_input
    }
    /// Whether the data moves on its own.
    pub fn is_self_moving(&self) -> bool {
        self.self_moving
    }
    /// Whether the component animates.
    pub fn is_animated(&self) -> bool {
        self.animated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_follow_keeps_what_it_is_given() {
        let f = Follow::named("cpu")
            .animate(false)
            .interactive(false)
            .with_popup(false)
            .with_popup_pinned(false)
            .with_popup_placement(PopupPlacement::Above)
            .with_selected(Some(2))
            .with_popup_title(Arc::new(|i| format!("item {i}")))
            .select(Arc::new(|_| {}));
        assert!(!f.is_animated() && !f.is_interactive() && !f.popup_on());
        assert_eq!(f.selected_value(), Some(Some(2)));
        let (title, body, place, pinned) = f.popup_parts();
        assert_eq!(title.map(|t| t(3)), Some("item 3".to_string()));
        assert!(body.is_none() && !pinned && place == PopupPlacement::Above);
        assert!(f.select_fn().is_some() && f.focus_fn().is_none());
    }

    #[test]
    fn ids_come_from_names_the_call_site_or_a_sibling() {
        let a = Follow::here();
        let b = Follow::here();
        assert_ne!(a.element_id(0), b.element_id(0), "two call sites");
        assert_ne!(a.element_id(0), a.element_id(1), "the instance number");
        assert_eq!(Follow::named("x").element_id(5), "follow-x");
        assert_eq!(Follow::named("x").sub("y").element_id(0), "follow-x/y");
        assert_eq!(Follow::named("x").id("z").element_id(0), "z");
    }

    #[test]
    fn marks_flow_through_the_builders() {
        let f = Follow::named("q").answering_input().self_moving(true);
        assert!(f.is_answering_input() && f.is_self_moving());
        assert!(f.response_value().is_none());
    }
}
