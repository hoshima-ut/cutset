//! The argument stage of the command search (issue #29): a command that only runs with one
//! required value (a timecode, a number of frames, a name) asks for it inside the search, read from
//! the command's registered parameters (`CommandSpec::params`). Commands with more to give keep
//! "Needs arguments"; the ones with a menu entry open their own dialog as before.

use egui::accesskit::Live;
use egui::{Align2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use serde_json::{Value, json};

use crate::FilmcraftApp;
use crate::theme::Tokens;

/// The value's field.
pub(crate) fn field_id() -> egui::Id {
    egui::Id::unique("command-search-argument")
}

/// What the stage shows: the chosen command's name, the value it asks for, why the last Return
/// did not run it, whether the field takes the focus now, and the window's width.
pub(crate) struct Shown<'a> {
    pub command: &'a str,
    pub arg: &'a Arg,
    pub error: Option<&'a str>,
    pub focus: bool,
    pub width: f32,
}

/// The stage in the search's window: the command's name, then the field for its value, then the
/// reason the value was not taken (a live region).
pub(crate) fn stage_ui(app: &mut FilmcraftApp, ui: &mut egui::Ui, s: &Shown<'_>, text: &mut String) {
    let t = app.tokens;
    let (rect, _) = ui.allocate_exact_size(vec2(s.width, 40.0), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, t.field_bg);
    let name = ui.painter().text(pos2(rect.min.x + 12.0, rect.center().y), Align2::LEFT_CENTER, s.command, Tokens::ui(13.0), t.text_dim);
    let inner = Rect::from_min_max(pos2(name.max.x + 12.0, rect.min.y + 8.0), pos2(rect.max.x - 10.0, rect.max.y - 8.0));
    let label = s.arg.label();
    let edit = egui::TextEdit::singleline(text)
        .id(field_id())
        .hint_text(label.as_str())
        .frame(egui::Frame::NONE)
        .font(Tokens::ui(15.0))
        .desired_width(inner.width())
        .align(Align2::LEFT_CENTER);
    let resp = crate::widgets::accessible_name(ui.put(inner, edit), label.as_str());
    let command = s.command.to_string();
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_description(command));
    if s.focus || !ui.ctx().memory(|m| m.focused().is_some()) {
        resp.request_focus();
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
    }
    app.auto.add("commandSearch.argument", rect, &label);
    if let Some(why) = s.error {
        ui.add_space(6.0);
        let r = ui.label(egui::RichText::new(why).font(Tokens::ui(12.5)).color(t.danger));
        ui.ctx().accesskit_node_builder(r.id, |node| node.set_live(Live::Polite));
    }
}

/// What the value is typed as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A number; `integer` takes whole numbers only.
    Number {
        integer: bool,
    },
    Text,
    /// A timecode (`00:00:01:00`), passed as text for the engine to read at the sequence's rate.
    Timecode,
}

/// The one value a command needs: the parameter's key and what it is typed as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arg {
    pub key: String,
    pub kind: Kind,
}

impl Arg {
    /// The field's name in the interface language: the parameter's key in words ("Timecode").
    pub fn label(&self) -> String {
        let mut words = String::new();
        for (i, c) in self.key.chars().enumerate() {
            if i == 0 {
                words.extend(c.to_uppercase());
            } else if c.is_uppercase() {
                words.push(' ');
                words.extend(c.to_lowercase());
            } else {
                words.push(c);
            }
        }
        crate::i18n::t(&words).to_string()
    }

    /// Why the command did not run, for the stage: a value the engine could not read is asked for
    /// again in the interface language; any other reason is the engine's own.
    pub fn rejected(&self, error: String) -> String {
        match self.kind {
            Kind::Timecode if error.contains("invalid parameters") => tl!("Enter a timecode").to_string(),
            _ => error,
        }
    }

    /// The command's parameters for `text`, or why it cannot be one (translated).
    pub fn params(&self, text: &str) -> Result<Value, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err(tl!("Enter a value").to_string());
        }
        let value = match self.kind {
            Kind::Text | Kind::Timecode => json!(text),
            Kind::Number { integer: true } => json!(text.parse::<i64>().map_err(|_| tl!("Enter a whole number").to_string())?),
            Kind::Number { integer: false } => {
                let n = text.parse::<f64>().ok().filter(|n| n.is_finite()).ok_or_else(|| tl!("Enter a number").to_string())?;
                json!(n)
            }
        };
        Ok(json!({ self.key.as_str(): value }))
    }
}

/// The one required scalar value `params` (a command's parameter summary, such as
/// `{"frames":i64}` or `{"time":ticks|"frame":i64|"timecode":str}`) asks for; None when it asks for
/// none, for more than one, or for one a person does not type (an id, ticks, a list).
pub fn single_argument(params: &str) -> Option<Arg> {
    let body = object_body(params)?;
    let required: Vec<&str> = split_top(body, ',').into_iter().map(str::trim).filter(|f| !f.is_empty() && !optional(f)).collect();
    let [field] = required.as_slice() else { return None };
    let alternatives: Vec<(&str, &str)> = split_top(field, '|').into_iter().filter_map(key_and_type).collect();
    if let Some((key, _)) = alternatives.iter().find(|(key, ty)| *key == "timecode" && *ty == "str") {
        return Some(Arg { key: (*key).to_string(), kind: Kind::Timecode });
    }
    let [(key, ty)] = alternatives.as_slice() else { return None };
    let kind = match *ty {
        "str" => Kind::Text,
        "i64" | "u32" | "u64" | "usize" | "int" => Kind::Number { integer: true },
        "f64" | "f32" | "num" | "number" => Kind::Number { integer: false },
        _ => return None,
    };
    Some(Arg { key: (*key).to_string(), kind })
}

/// What is inside the summary's one object: None for a choice of objects (`{…} | {…}`).
fn object_body(params: &str) -> Option<&str> {
    let s = params.trim();
    let rest = s.strip_prefix('{')?;
    let mut depth = 1;
    for (i, c) in rest.char_indices() {
        match c {
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            let after = rest[i + 1..].trim();
            return (after.is_empty() || after.starts_with('(')).then_some(&rest[..i]);
        }
    }
    None
}

/// `s` split at `sep` outside brackets and parentheses.
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in s.char_indices() {
        match c {
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            c if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// A field with a default (`=…`) or marked optional (`?`) need not be given.
fn optional(field: &str) -> bool {
    let without_note = field.split('(').next().unwrap_or(field).trim();
    without_note.contains('=') || without_note.ends_with('?')
}

/// `"key":type` as its key and type (`id`, `str`, `i64`…); None for a bare value.
fn key_and_type(alt: &str) -> Option<(&str, &str)> {
    let alt = alt.trim();
    let rest = alt.strip_prefix('"')?;
    let (key, ty) = rest.split_once("\":")?;
    let ty = ty.split(|c: char| c.is_whitespace() || c == '(').next().unwrap_or_default();
    (!key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric())).then_some((key, ty))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(params: &str) -> Option<(String, Kind)> {
        single_argument(params).map(|a| (a.key, a.kind))
    }

    #[test]
    fn one_required_typed_value_gets_a_stage() {
        assert_eq!(kind(r#"{"frames":i64}"#), Some(("frames".into(), Kind::Number { integer: true })));
        assert_eq!(kind(r#"{"query":str}"#), Some(("query".into(), Kind::Text)));
        assert_eq!(
            kind(r#"{"time":ticks|"frame":i64|"seconds":f64|"timecode":str}"#),
            Some(("timecode".into(), Kind::Timecode)),
            "a timecode among the choices"
        );
        assert_eq!(kind(r#"{"path":str (a .fcgt file)}"#), Some(("path".into(), Kind::Text)), "a note after the type");
        assert_eq!(kind(r#"{"db":f64,"wait":bool=false,"to":id?}"#), Some(("db".into(), Kind::Number { integer: false })), "the others have defaults");
    }

    #[test]
    fn ids_several_values_choices_of_objects_or_none_get_no_stage() {
        for params in [
            "{}",
            r#"{"item":id}"#,
            r#"{"item":id,"path":str}"#,
            r#"{"wait":bool=false}"#,
            r#"{"path":str} | {"back":true}"#,
            r#"{"track":id|"C1"}"#,
            r#"{"links":[{"item":id,"path":str}]}"#,
            r#"{"time":ticks|"frame":i64}"#,
        ] {
            assert_eq!(single_argument(params), None, "{params}");
        }
    }

    #[test]
    fn the_typed_text_becomes_the_parameter_or_a_reason() {
        let frames = Arg { key: "frames".into(), kind: Kind::Number { integer: true } };
        assert_eq!(frames.params(" 12 "), Ok(json!({"frames": 12})));
        assert!(frames.params("1.5").is_err() && frames.params("").is_err());
        let tc = Arg { key: "timecode".into(), kind: Kind::Timecode };
        assert_eq!(tc.params("00:00:01:00"), Ok(json!({"timecode": "00:00:01:00"})));
        let db = Arg { key: "db".into(), kind: Kind::Number { integer: false } };
        assert!(db.params("inf").is_err());
    }
}
