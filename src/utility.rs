//! 余白(`m-3`・`py-4` など)と見出し(`h1`〜`h6`)のクラス。

use crate::component::decl;
use rcss3::Declaration;

/// 余白の段階 0〜5。
const SPACES: [&str; 6] = ["0", "0.25rem", "0.5rem", "1rem", "1.5rem", "3rem"];

/// `m`/`p` + 向き(なし・`t`・`b`・`s`・`e`・`x`・`y`)+ `-0`〜`-5`(余白は`-auto`も)。
pub fn spacing_declarations(class: &str) -> Option<Vec<Declaration>> {
    let (head, size) = class.split_once('-')?;
    let (property, side) = if let Some(side) = head.strip_prefix('m') {
        ("margin", side)
    } else {
        ("padding", head.strip_prefix('p')?)
    };
    let value = match size {
        "auto" if property == "margin" => "auto",
        n if n.len() == 1 => *SPACES.get(n.parse::<usize>().ok()?)?,
        _ => return None,
    };
    let sides: &[&str] = match side {
        "" => &[""],
        "t" => &["-top"],
        "b" => &["-bottom"],
        "s" => &["-left"],
        "e" => &["-right"],
        "x" => &["-left", "-right"],
        "y" => &["-top", "-bottom"],
        _ => return None,
    };
    Some(sides.iter().map(|s| decl(&format!("{property}{s}"), value)).collect())
}

/// 見出しの見た目を付けるクラス `h1`〜`h6`。
pub fn heading_declarations(class: &str) -> Option<Vec<Declaration>> {
    let size = match class {
        "h1" => "2.5rem",
        "h2" => "2rem",
        "h3" => "1.75rem",
        "h4" => "1.5rem",
        "h5" => "1.25rem",
        "h6" => "1rem",
        _ => return None,
    };
    Some(vec![decl("font-size", size), decl("font-weight", "500"), decl("line-height", "1.2"), decl("margin-bottom", "0.5rem")])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_covers_sides_and_scale() {
        let y = spacing_declarations("py-4").unwrap();
        assert_eq!(y.len(), 2);
        assert!(y.iter().all(|d| d.property.starts_with("padding-") && d.value == "1.5rem"));
        assert_eq!(spacing_declarations("my-3").unwrap()[0].value, "1rem");
        assert_eq!(spacing_declarations("mx-auto").unwrap()[1].value, "auto");
        assert_eq!(spacing_declarations("m-0").unwrap()[0].property, "margin");
        for bad in ["px-auto", "m-6", "mz-1", "col-6", "m-03", "p-"] {
            assert_eq!(spacing_declarations(bad), None, "{bad}");
        }
    }

    #[test]
    fn headings() {
        assert!(heading_declarations("h3").unwrap().iter().any(|d| d.value == "1.75rem"));
        assert_eq!(heading_declarations("h7"), None);
    }
}
