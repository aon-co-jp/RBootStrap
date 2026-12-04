//! フォーム部品(`form-control`・`form-select`・`form-label`・`input-group` など)の
//! クラス名からスタイル定義への変換。数値は本クレートで定めた値。

use crate::component::decl;
use rcss3::Declaration;

/// フォーム系クラス名に対応する宣言。フォーム系でなければ`None`。
pub fn form_declarations(class: &str) -> Option<Vec<Declaration>> {
    let field = |extra: &[(&str, &str)]| {
        let mut v = vec![
            decl("box-sizing", "border-box"),
            decl("display", "block"),
            decl("min-width", "0"),
            decl("width", "100%"),
            decl("padding", "0.375rem 0.75rem"),
            decl("font-size", "1rem"),
            decl("border", "1px solid #d8dbe0"),
            decl("border-radius", "0.375rem"),
            decl("background-color", "#ffffff"),
            decl("color", "#22252a"),
        ];
        v.extend(extra.iter().map(|(p, value)| decl(p, value)));
        v
    };
    Some(match class {
        "form-control" => field(&[]),
        "form-select" => field(&[("cursor", "pointer")]),
        "form-label" => vec![decl("display", "inline-block"), decl("margin-bottom", "0.5rem")],
        "form-text" => vec![decl("font-size", "0.875rem"), decl("color", "#6c7480"), decl("margin-top", "0.25rem")],
        "input-group" => vec![decl("display", "flex"), decl("align-items", "stretch"), decl("width", "100%"), decl("gap", "0.25rem")],
        "input-group-text" => vec![
            decl("display", "flex"),
            decl("align-items", "center"),
            decl("padding", "0.375rem 0.75rem"),
            decl("border", "1px solid #d8dbe0"),
            decl("border-radius", "0.375rem"),
            decl("background-color", "#f4f4f5"),
        ],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_form_classes() {
        assert!(form_declarations("form-control").unwrap().iter().any(|d| d.property == "width" && d.value == "100%"));
        assert!(form_declarations("input-group").is_some());
        // 幅 100% と内側の余白が足されて横にはみ出さないこと
        for c in ["form-control", "form-select"] {
            assert!(form_declarations(c).unwrap().iter().any(|d| d.property == "box-sizing" && d.value == "border-box"));
        }
        assert_eq!(form_declarations("form-unknown"), None);
    }
}
