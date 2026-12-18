//! @explain @purpose `.gitattributes` の内容を、素材の表から作る工程。素材の拡張子ごとに1行を作り、拡張子の字を大文字と小文字の両方に当たる形で書く。
//! 大文字と小文字を区別して照合する環境でも、`.PNG` の素材が通常の Git に入らないようにするためである。

use blitz_editor_core::素材Kind;

const 先頭の説明: &str = "# ブリッツエディターが新しいプロジェクトの作成時に書いた。素材(ゲームが読む画像・音・モデルなど)は、大きさにかかわらず Git LFS で管理する。\n";
const 追跡の属性: &str = "filter=lfs diff=lfs merge=lfs -text";

pub(super) fn calc内容() -> String {
    let 素材の行: String = 素材Kind::iter拡張子と素材kindの組()
        .map(|(拡張子, _)| format!("*.{} {}\n", calc大文字と小文字の両方に当たるパターン(&拡張子.点を除いた表記()), 追跡の属性))
        .collect();
    format!("{先頭の説明}{素材の行}")
}

// @explain 英字は `[pP]` の形にし、数字などはそのまま書く。
fn calc大文字と小文字の両方に当たるパターン(拡張子の表記: &str) -> String {
    拡張子の表記
        .chars()
        .map(|字| {
            if 字.is_ascii_alphabetic() {
                format!("[{}{}]", 字.to_ascii_lowercase(), 字.to_ascii_uppercase())
            } else {
                字.to_string()
            }
        })
        .collect()
}
