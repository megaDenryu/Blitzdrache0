//! @explain @contract 木に出すファイル: プロジェクトの木に出すファイル1つの、位置と自動保存の有無と、種類を文字で書いた見出しと、種類の記号と、ネイティブ版で開けない理由。見出しと記号と開けない理由は、種類の登録簿と開ける種類の列を知る層6が決めて渡し、層4は決めない。

use crate::画面の文;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{プロジェクトフォルダーの中のファイルの位置, 自動保存の有無};

use crate::{エクスプローラーから運ばれるプレハブ, 記号};

/// @explain 木に出すファイルとは、プロジェクトの木に出すファイル1つの、位置と自動保存の有無と、種類の見出しと、種類の記号と、ネイティブ版で開けない理由(開けるなら None)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 木に出すファイル {
    位置: プロジェクトフォルダーの中のファイルの位置,
    自動保存: 自動保存の有無,
    見出し: String,
    記号: 記号,
    開けない理由: Option<画面の文>,
    運べるプレハブ: Option<エクスプローラーから運ばれるプレハブ>, // プレハブのファイルだけが持つ。層6が決める
    参照元を探せるか: bool,                                       // アセットの識別子を持つ種類のファイルだけが真。層6が決める
}

impl M不変Data for 木に出すファイル {}
impl MValueObject for 木に出すファイル {}

impl 木に出すファイル {
    /// @explain 位置と自動保存の有無と見出しと種類の記号から作る。開けるファイルとして作る。
    pub fn new(位置: プロジェクトフォルダーの中のファイルの位置, 自動保存: 自動保存の有無, 見出し: String, 記号: 記号) -> Self {
        Self {
            位置,
            自動保存,
            見出し,
            記号,
            開けない理由: None,
            運べるプレハブ: None,
            参照元を探せるか: false,
        }
    }

    /// @explain ネイティブ版で開けないファイルとして、理由を添えた値。
    #[must_use]
    pub fn with開けない理由(self, 理由: 画面の文) -> Self {
        Self { 開けない理由: Some(理由), ..self }
    }

    /// @explain ドラッグで運べるプレハブとして、運ぶ値を添えた値。
    #[must_use]
    pub fn with運べるプレハブ(self, 運ぶ値: エクスプローラーから運ばれるプレハブ) -> Self {
        Self {
            運べるプレハブ: Some(運ぶ値), ..self
        }
    }

    /// @explain 参照元を探せるファイルとして、印を付けた値。
    #[must_use]
    pub fn with参照元を探せる(self) -> Self {
        Self { 参照元を探せるか: true, ..self }
    }

    /// @explain @contract 参照元を探せるか。アセットの識別子を持つ種類のファイルだけが探せる。
    pub fn 参照元を探せるか(&self) -> bool {
        self.参照元を探せるか
    }

    /// @explain ドラッグで運ぶ値。プレハブのファイルでなければ無い。
    pub fn find運べるプレハブ(&self) -> Option<&エクスプローラーから運ばれるプレハブ> {
        self.運べるプレハブ.as_ref()
    }

    pub fn 位置(&self) -> &プロジェクトフォルダーの中のファイルの位置 {
        &self.位置
    }

    pub fn 自動保存(&self) -> 自動保存の有無 {
        self.自動保存
    }

    pub fn 見出し(&self) -> &str {
        &self.見出し
    }

    /// @explain 種類の記号。エクスプローラーの行に出す。
    pub fn 記号(&self) -> 記号 {
        self.記号
    }

    /// @explain ネイティブ版で開けない理由。開けるなら None を返す。
    pub fn 開けない理由(&self) -> Option<&画面の文> {
        self.開けない理由.as_ref()
    }
}
