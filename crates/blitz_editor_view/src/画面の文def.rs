//! @explain @contract @purpose @see 画面の文: 画面に出すことが決まった1つの文の値と、文の中へそのまま入れてよい値の性質(`画面に出す値`)と、並べてつなぐマクロ。
//!
//! 作り方は次に限る。文字列の定数から作る(`from定数`)、定数と `画面に出す値` を並べてつなぐ(マクロ `画面の文!`)、フォルダーから名前だけを取る(`fromフォルダーの名前`)、画面の文どうしをつなぐ(`続けた文`・`並べてつなぐ`)。`String`・定数でない `&str`・`Display` を実装した値から作る公開の作り方と、`From`・`FromStr`・`Into` の実装を置かない。誤りの型の文・絶対パス・識別子が画面の文へ暗黙に入る道を、型で止めるためである。
//! 参照: `_doc/設計/画面の文を誤りとログの文から分ける実装の設計.md` の判断2。

#[path = "画面の文def/利用者が書いた文def.rs"]
mod 利用者が書いた文def;
#[path = "画面の文def/画面に出す値def.rs"]
mod 画面に出す値def;

pub use 利用者が書いた文def::利用者が書いた文;
pub use 画面に出す値def::画面に出す値;

use blitz_editor_core::絶対ディレクトリパス;
use std::fmt;

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 画面の文(String);

impl M不変Data for 画面の文 {}
impl MValueObject for 画面の文 {}

impl 画面の文 {
    /// @explain @contract フォルダーの末尾の名前だけを出す。ドライブの根など、名前が無い場合も絶対パスを出さない。
    pub fn fromフォルダーの名前(フォルダー: &絶対ディレクトリパス) -> Self {
        match フォルダー.外部の道具へ渡すパス().file_name() {
            Some(名前) => Self(名前.to_string_lossy().replace(['\r', '\n'], " ")),
            None => Self::from定数("一番上のフォルダー"),
        }
    }

    pub fn from定数(文: &'static str) -> Self {
        Self(文.to_owned())
    }

    /// @explain 画面の文を、間に何も挟まず順につないだ画面の文。マクロ `画面の文!` が使う。
    pub fn 並べてつなぐ(部品list: &[画面の文]) -> Self {
        Self(部品list.iter().map(|部品| 部品.0.as_str()).collect())
    }

    /// @explain この文の後ろに、別の画面の文を間に何も挟まずつないだ画面の文。
    #[must_use]
    pub fn 続けた文(&self, 他: &画面の文) -> Self {
        Self(format!("{}{}", self.0, 他.0))
    }

    /// @explain 画面の部品へ渡す境界で使う、表示する文字。
    pub fn as表示する文字(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for 画面の文 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(&self.0)
    }
}

/// @explain @contract 文字列の定数と `画面に出す値` を並べてつないだ画面の文を作る。定数でない `&str` と `String` と誤りの型は、`画面に出す値` を実装していないので渡せない。他のクレートからは `blitz_editor_view::画面の文!` で使う。
/// 例: `画面の文!("ファイル「", 保存先, "」を保存できませんでした。")`
#[macro_export]
macro_rules! 画面の文 {
    ($($部品:expr),+ $(,)?) => {
        $crate::画面の文::並べてつなぐ(&[$(<_ as $crate::画面に出す値>::to画面の文(&$部品)),+])
    };
}
