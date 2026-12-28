//! The home page of the custom build (branch `custom` of the fork, never
//! sent upstream). What the page adds lives in this file, so a rebase onto
//! upstream meets only the one call in `view/mod.rs`. Its texts are English
//! only: they are not in the locale catalogue on purpose.

use super::Message;
use crate::ui::messages::FileOpenMsg;
use crate::ui::style::{chrome, start_metrics};
use iced::widget::{button, column, container, row, text, Space};
use iced::{Background, Border, Element, Fill, Theme};

/// The page of an official release, by its version without the `v`.
fn release_page(version: &str) -> String {
    format!("https://github.com/HakanSeven12/OpenCADStudio/releases/tag/v{version}")
}

/// The home page, led by a notice while upstream has an official release
/// newer than the one this build comes from.
pub(super) fn home_page<'a>(
    page: Element<'a, Message>,
    official_release: Option<&'a str>,
) -> Element<'a, Message> {
    match official_release {
        Some(version) => column![release_notice(version), page].into(),
        None => page,
    }
}

fn release_notice(version: &str) -> Element<'_, Message> {
    let words = column![
        text(format!("Official release {version} is available"))
            .size(start_metrics::SECTION_TITLE)
            .style(super::start_primary_style),
        text(format!(
            "This is custom build {}. Run ocs-build to update it.",
            env!("OCS_FULL_VERSION")
        ))
        .size(start_metrics::ACTION_TEXT),
    ]
    .spacing(start_metrics::GAP_S);
    let notes = button(text("Release notes").size(start_metrics::ACTION_TEXT))
        .on_press(Message::FileOpen(FileOpenMsg::OpenUrl(release_page(version))))
        .padding(start_metrics::ACTION_PAD)
        .style(button::primary);
    container(
        container(row![words, Space::new().width(Fill), notes].align_y(iced::Center))
            .width(Fill)
            .padding(start_metrics::CARD_PAD)
            .style(|theme: &Theme| container::Style {
                background: Some(Background::Color(chrome::panel(theme))),
                border: Border {
                    color: chrome::accent(theme),
                    width: 1.0,
                    radius: start_metrics::ACTION_RADIUS.into(),
                },
                ..Default::default()
            }),
    )
    .padding(start_metrics::CARD_PAD)
    .into()
}

#[cfg(test)]
mod tests {
    use crate::app::{Message, OpenCADStudio};
    use crate::io::update_check::UpdateInfo;
    use crate::ui::messages::UpdateMsg;

    /// Opted in to automatic updates, with a file to install: the custom
    /// build still only takes note of the release for its home page.
    #[test]
    fn an_official_release_is_noted_and_never_installed() {
        let mut app = OpenCADStudio::new_for_test();
        app.active_modal = None;
        app.pending.pending_startup_modals.clear();
        app.prefs.install_updates_automatically = true;
        let _ = app.update(Message::Update(UpdateMsg::CheckResult(Some(UpdateInfo {
            version: "9999.01".to_string(),
            body: String::new(),
            asset_url: Some("https://example.invalid/app.dmg".to_string()),
            plugin_wire_schema: None,
            addons: Vec::new(),
        }))));
        assert_eq!(app.lifecycle.update_notice_version.as_deref(), Some("9999.01"));
        assert!(app.lifecycle.update_progress.is_none(), "an install started");
        assert!(app.active_modal.is_none());
        assert!(app.pending.pending_startup_modals.is_empty());
        assert!(!crate::io::update_check::installs_in_place());
    }

    #[test]
    fn the_notice_opens_the_page_of_its_own_release() {
        assert_eq!(
            super::release_page("2026.53"),
            "https://github.com/HakanSeven12/OpenCADStudio/releases/tag/v2026.53"
        );
    }
}
