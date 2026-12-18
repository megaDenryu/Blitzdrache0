//! @purpose @rejected `--cloth-xpbd-reference-shape <文字列>`の文字列と参照比較の題材の形の相互の変換。題材の形の選択肢は動いているシーン構造が持ち、
//! 起動引数の文字列はここだけが持つ。解析と文字列への変換の2つを同じファイルに置くのは、2つが同じ文字列の表の両向きであり、片方だけを直して食い違わせないためである。
//! 型の側ではなくここに置くのは、型が動いているシーン構造にあり、木の外では型へ`impl`を書けないためである。

use super::{参照比較の題材の形, 布の参照比較の指定の解析Error};

pub(super) fn try_parse参照比較の題材の形(文字列: &str) -> Result<参照比較の題材の形, 布の参照比較の指定の解析Error> {
    match 文字列 {
        "vertical-top-row" => Ok(参照比較の題材の形::垂直に吊るして上端の行を固定),
        "horizontal-top-row" => Ok(参照比較の題材の形::水平に敷いて上端の行を固定),
        "horizontal-two-edges" => Ok(参照比較の題材の形::水平に敷いて上端の行と右端の列を固定),
        "horizontal-one-point" => Ok(参照比較の題材の形::水平に敷いて上端の左の一点を固定),
        _ => Err(布の参照比較の指定の解析Error::参照比較の題材の形不正(format!(
            "vertical-top-row / horizontal-top-row / horizontal-two-edges / horizontal-one-point のいずれかでない({文字列})"
        ))),
    }
}

/// @explain 報告の行へ書く文字列。`try_parse参照比較の題材の形`の逆である。
pub(crate) fn to参照比較の題材の形の引数の文字列(形: 参照比較の題材の形) -> &'static str {
    match 形 {
        参照比較の題材の形::垂直に吊るして上端の行を固定 => "vertical-top-row",
        参照比較の題材の形::水平に敷いて上端の行を固定 => "horizontal-top-row",
        参照比較の題材の形::水平に敷いて上端の行と右端の列を固定 => "horizontal-two-edges",
        参照比較の題材の形::水平に敷いて上端の左の一点を固定 => "horizontal-one-point",
    }
}
