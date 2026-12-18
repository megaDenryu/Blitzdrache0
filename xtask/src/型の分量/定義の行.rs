//! @explain struct・enumの定義開始行から、宣言の種別と型名を読み取る。

use super::keyword::修飾子を取り除く;
use super::本体kind::本体Kind;

const 型名の終端文字: [char; 6] = ['<', '(', '{', ' ', ';', ':'];

pub fn 宣言の種別と型名を読み取る(行: &str) -> Option<(本体Kind, String)> {
    let 整形 = 行.trim();
    if 整形.starts_with("//") {
        return None;
    }
    let 本体 = 修飾子を取り除く(整形);
    let (種別, 残り) = match 本体.strip_prefix("struct ") {
        Some(残り) => (本体Kind::構造体, 残り),
        None => (本体Kind::列挙, 本体.strip_prefix("enum ")?),
    };
    let 型名: String = 残り.trim_start().chars().take_while(|文字| !型名の終端文字.contains(文字)).collect();
    if 型名.is_empty() { None } else { Some((種別, 型名)) }
}
