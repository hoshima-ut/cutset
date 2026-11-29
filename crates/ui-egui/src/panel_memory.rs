//! Panel state kept outside the dock tree that a relaunch brings back with the layout
//! (hoshima-ut/cutset#37): where each floating panel closed in the session floats again when it is
//! reopened (#1985), and the width of Effect Controls' effect list. Stored in `workspaces.json`
//! beside the remembered layout and written when the app closes.

use serde::{Deserialize, Serialize};

use crate::dock::PanelKind;
use crate::state::UiState;

/// A floating panel closed in the session and the rect `[x, y, width, height]` it floated in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClosedFloating {
    pub panel: String,
    pub rect: [f32; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanelMemory {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closed_floating: Vec<ClosedFloating>,
    /// Effect Controls' effect list width in points; `None` keeps the panel's own default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_list_width: Option<f32>,
}

impl PanelMemory {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// What `ui` holds now.
    pub fn of(ui: &UiState) -> Self {
        let closed_floating = ui.closed_floating.iter().map(|(panel, rect)| ClosedFloating { panel: panel.id(), rect: *rect }).collect();
        let effect_list_width = (ui.effect_controls_split > 0.0).then_some(ui.effect_controls_split);
        Self { closed_floating, effect_list_width }
    }

    /// Put the remembered state back into `ui`. The file is untrusted: unknown panels, repeated
    /// panels and rects or widths that are not finite and positive are dropped.
    pub fn apply(&self, ui: &mut UiState) {
        let mut closed: Vec<(PanelKind, [f32; 4])> = Vec::new();
        for entry in &self.closed_floating {
            let Some(panel) = PanelKind::from_name(&entry.panel) else { continue };
            let [x, y, w, h] = entry.rect;
            let sane = entry.rect.iter().all(|v| v.is_finite()) && w > 0.0 && h > 0.0 && x.abs() < 1e6 && y.abs() < 1e6;
            if sane && !closed.iter().any(|(p, _)| *p == panel) {
                closed.push((panel, entry.rect));
            }
        }
        ui.closed_floating = closed;
        if let Some(width) = self.effect_list_width.filter(|w| w.is_finite() && *w > 0.0 && *w < 1e6) {
            ui.effect_controls_split = width;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_entries_are_dropped() {
        let memory = PanelMemory {
            closed_floating: vec![
                ClosedFloating { panel: "History".into(), rect: [10.0, 20.0, 300.0, 200.0] },
                ClosedFloating { panel: "History".into(), rect: [99.0, 99.0, 300.0, 200.0] },
                ClosedFloating { panel: "Nope".into(), rect: [10.0, 20.0, 300.0, 200.0] },
                ClosedFloating { panel: "Info".into(), rect: [f32::NAN, 20.0, 300.0, 200.0] },
                ClosedFloating { panel: "Markers".into(), rect: [10.0, 20.0, -5.0, 200.0] },
            ],
            effect_list_width: Some(f32::INFINITY),
        };
        let mut ui = UiState::default();
        memory.apply(&mut ui);
        assert_eq!(ui.closed_floating, vec![(PanelKind::History, [10.0, 20.0, 300.0, 200.0])]);
        assert!(ui.effect_controls_split <= 0.0, "an unreadable width keeps the default");
    }
}
