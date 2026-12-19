use app_base::ui_locale::{tr, tr_with};
use store::MessageImportance;

pub const IMPORTANT_LABEL: &str = "ui.chat.importance.important";
pub const URGENT_LABEL: &str = "ui.chat.importance.urgent";

/// Teams strings "Important!" / "Urgent!", shown in capitals (`text-transform: uppercase`).
pub fn important_label() -> String {
    app_base::ui_locale::tr("state.importance.important")
}
pub fn urgent_label() -> String {
    app_base::ui_locale::tr("state.importance.urgent")
}

pub fn importance_label(importance: MessageImportance) -> Option<String> {
    match importance {
        MessageImportance::Normal => None,
        MessageImportance::High => Some(tr(IMPORTANT_LABEL)),
        MessageImportance::Urgent => Some(tr(URGENT_LABEL)),
    }
}

pub fn urgent_toast_title(sender: &str) -> String {
    app_base::ui_locale::tr_with("state.importance.urgent_toast", &[("sender", sender)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_match_the_teams_strings_in_capitals() {
        app_base::ui_locale::apply_locale("en");
        assert_eq!(importance_label(MessageImportance::Normal), None);
        assert_eq!(
            importance_label(MessageImportance::High),
            Some("IMPORTANT!".to_owned())
        );
        assert_eq!(
            importance_label(MessageImportance::Urgent),
            Some("URGENT!".to_owned())
        );
    }

    #[test]
    fn the_urgent_toast_title_names_the_sender() {
        app_base::ui_locale::apply_locale("en");
        assert_eq!(
            urgent_toast_title("Lea Schneider"),
            "Lea Schneider sent an urgent message"
        );
    }
}
