//! The mark on a viewport cell of the Layer Manager that shows something else
//! than the view template of the viewport.

use iced::{Element, Length};
use ocs_session::view_templates::Property;

use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::{chrome, kit_metrics as km};
use crate::{t, tf};

/// The words of the marks on a cell that shows `shown`; `None` without one.
fn exception_tip(exceptions: &[Property], shown: &[Property]) -> Option<String> {
    let names: Vec<String> = exceptions
        .iter()
        .filter(|property| shown.contains(property))
        .map(|property| {
            match property {
                Property::Frozen => t!("Freeze"),
                Property::Color => t!("Color"),
                Property::Linetype => t!("Linetype"),
                Property::Lineweight => t!("Lineweight"),
                Property::Transparency => t!("Transparency"),
            }
            .into_owned()
        })
        .collect();
    if names.is_empty() {
        return None;
    }
    let properties = names.join(", ");
    Some(tf!("Differs from the view template: {properties}").into_owned())
}

/// What the mark of a viewport's colour cell stands for. Outside the viewport
/// there are no lists for the linetype, lineweight and transparency, so the
/// colour cell speaks for them too.
pub(super) fn colour_cell_shows(active: bool) -> &'static [Property] {
    let look = &[
        Property::Color,
        Property::Linetype,
        Property::Lineweight,
        Property::Transparency,
    ];
    if active {
        &look[..1]
    } else {
        look
    }
}

/// `cell`, which shows the properties `shown`, with a dot in its corner and a
/// tip where one of them is among the `exceptions` of the viewport.
pub(super) fn marked<'a>(
    cell: impl Into<Element<'a, Message>>,
    exceptions: &[Property],
    shown: &[Property],
) -> Element<'a, Message> {
    let cell = cell.into();
    let Some(tip) = exception_tip(exceptions, shown) else {
        return cell;
    };
    let corner = iced::widget::container(kit::menu::dot(km::DIRTY_DOT, chrome::accent))
        .align_right(Length::Fill)
        .align_top(Length::Fill);
    kit::tooltip(
        iced::widget::stack![cell, corner],
        tip,
        kit::TipPosition::Top,
    )
}
