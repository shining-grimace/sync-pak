use super::{AndroidWindowAdapter, WindowInner, print_jni_error};
use i_slint_core::input::FocusReason;
use i_slint_core::item_tree::{ItemRc, ParentItemTraversalMode};
use i_slint_core::items::{Flickable, TextInput};
use std::ops::ControlFlow;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum ImeAction {
    #[default]
    Default,
    Next,
    Done,
}

fn next_editor(current: &ItemRc) -> Option<ItemRc> {
    // Scope navigation to the enclosing scroll area. Offscreen fields in that
    // area still count, and conditional items only exist while displayed.
    let mut ancestor = current.parent_item(ParentItemTraversalMode::StopAtPopups);
    while let Some(item) = ancestor {
        if item.downcast::<Flickable>().is_some() {
            let mut passed_current = false;
            return item.visit_descendants(|candidate| {
                if candidate == current {
                    passed_current = true;
                } else if passed_current
                    && let Some(editor) = candidate.downcast::<TextInput>()
                    && editor.as_pin_ref().single_line()
                    && editor.as_pin_ref().enabled()
                    && !editor.as_pin_ref().read_only()
                {
                    return ControlFlow::Break(candidate.clone());
                }
                ControlFlow::Continue(())
            });
        }
        ancestor = item.parent_item(ParentItemTraversalMode::StopAtPopups);
    }
    None
}

impl AndroidWindowAdapter {
    pub(super) fn refresh_ime_action(&self) {
        let window = WindowInner::from_pub(&self.window);
        let action = match window.focus_item.borrow().upgrade() {
            Some(item)
                if item.downcast::<TextInput>().is_some_and(|editor| {
                    editor.as_pin_ref().single_line() && !editor.as_pin_ref().read_only()
                }) =>
            {
                if next_editor(&item).is_some() {
                    ImeAction::Next
                } else {
                    ImeAction::Done
                }
            }
            _ => ImeAction::Default,
        };
        if self.ime_action.replace(action) != action {
            self.java_helper
                .set_ime_action(action as i32)
                .unwrap_or_else(|error| print_jni_error(&self.app, error));
        }
    }

    pub(crate) fn perform_ime_action(&self, next: bool) {
        let window = WindowInner::from_pub(&self.window);
        let Some(current) = window.focus_item.borrow().upgrade() else {
            return;
        };
        let Some(editor) = current.downcast::<TextInput>() else {
            return;
        };
        if next && let Some(target) = next_editor(&current) {
            window.set_focus_item(&target, true, FocusReason::Programmatic);
            return;
        }

        window.set_focus_item(&current, false, FocusReason::Programmatic);
        editor.as_pin_ref().accepted.call(&());
    }
}
