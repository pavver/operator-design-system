//! The scope a [ButtonGroup](crate::components::button_group) gives the buttons inside it:
//! the group's `enabled`, its exclusive lock, and the shared button size.

use egui::{Context, Id};

/// What the buttons of the innermost running group read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupScope {
    pub group: Id,
    pub enabled: bool,
    pub exclusive: bool,
    /// The button that ran an action last frame, which blocks the others while exclusive.
    pub busy: Option<Id>,
    /// Height every button takes, in points.
    pub height: Option<f32>,
    /// Width every button takes, in points (spread and vertical groups).
    pub width: Option<f32>,
}

fn scope_id() -> Id {
    Id::unique("operator-ui-egui button-group scope")
}

fn busy_id(group: Id) -> Id {
    group.with("busy-next")
}

fn members_id(group: Id) -> Id {
    group.with("members-next")
}

impl GroupScope {
    /// The scope of the group being drawn, if any.
    pub fn current(ctx: &Context) -> Option<GroupScope> {
        ctx.data(|data| data.get_temp::<Option<GroupScope>>(scope_id()))
            .flatten()
    }

    /// Makes `scope` current and returns the scope it replaces, to restore after the group.
    pub fn enter(ctx: &Context, scope: Option<GroupScope>) -> Option<GroupScope> {
        let outer = Self::current(ctx);
        ctx.data_mut(|data| data.insert_temp(scope_id(), scope));
        outer
    }

    /// Whether the button `id` may act: the group is on and no other button holds the lock.
    pub fn allows(&self, id: Id) -> bool {
        self.enabled && !(self.exclusive && self.busy.is_some_and(|busy| busy != id))
    }

    /// A button of the group reports it is running, for the next frame's lock.
    pub fn report_busy(ctx: &Context, group: Id, button: Id) {
        ctx.data_mut(|data| data.insert_temp(busy_id(group), Some(button)));
    }

    /// A button of the group counts itself, for the next frame's spread width.
    pub fn report_member(ctx: &Context, group: Id) {
        ctx.data_mut(|data| *data.get_temp_mut_or_default::<usize>(members_id(group)) += 1);
    }

    /// How many buttons counted themselves during the frame, cleared for the next one.
    pub fn take_members(ctx: &Context, group: Id) -> usize {
        ctx.data_mut(|data| data.remove_temp::<usize>(members_id(group)))
            .unwrap_or(0)
    }

    /// The button that reported running during the frame, cleared for the next one.
    pub fn take_busy(ctx: &Context, group: Id) -> Option<Id> {
        ctx.data_mut(|data| data.remove_temp::<Option<Id>>(busy_id(group)))
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exclusive_group_blocks_the_other_buttons() {
        let (a, b) = (Id::unique("a"), Id::unique("b"));
        let scope = GroupScope {
            group: Id::unique("g"),
            enabled: true,
            exclusive: true,
            busy: Some(a),
            height: None,
            width: None,
        };
        assert!(scope.allows(a) && !scope.allows(b));
        assert!(
            GroupScope {
                exclusive: false,
                ..scope
            }
            .allows(b)
        );
        assert!(
            !GroupScope {
                enabled: false,
                busy: None,
                ..scope
            }
            .allows(a)
        );
    }

    #[test]
    fn scopes_nest_and_busy_lasts_one_frame() {
        let ctx = Context::default();
        let group = Id::unique("g");
        let scope = GroupScope {
            group,
            enabled: true,
            exclusive: true,
            busy: None,
            height: None,
            width: None,
        };
        let outer = GroupScope::enter(&ctx, Some(scope));
        assert_eq!((outer, GroupScope::current(&ctx)), (None, Some(scope)));
        GroupScope::enter(&ctx, outer);
        assert_eq!(GroupScope::current(&ctx), None);
        GroupScope::report_busy(&ctx, group, Id::unique("a"));
        assert!(GroupScope::take_busy(&ctx, group).is_some());
        assert!(GroupScope::take_busy(&ctx, group).is_none());
        GroupScope::report_member(&ctx, group);
        GroupScope::report_member(&ctx, group);
        assert_eq!(GroupScope::take_members(&ctx, group), 2);
        assert_eq!(GroupScope::take_members(&ctx, group), 0);
    }
}
