//! @explain @coupled @contract @purpose @see 右ボタンの見回しの状態: シーンビューの上で Alt を押さずに右ボタンを押し始めた見回しのドラッグが、いま続いているかの区別。
//! 正本の持ち主は層6のシーンビューのカメラであり、シーンビューの集まりが全部のカメラから1つの値にまとめ、層6が描画ごとにキーの照合の条件へ渡す(設計書 `_doc/設計/字の記号を記号へ置き換えキーをUnityに合わせる実装の設計.md` の契約5)。画面は egui のポインタの状態から作り直さない。作り直すと、パネルの上で右ボタンを押したときも「見回している」になり、カメラの答えと食い違うためである。
//! 見回しているあいだ、キーの照合は Ctrl を伴うショートカットだけを照合する(W・E・R でギズモの種類が替わらない。説明書「2.5 キーが効くとき」)。

use blitz_design::{MValueObject, M不変Data};

/// @explain 右ボタンの見回しの状態とは、シーンビューの上で Alt を押さずに右ボタンを押し始めた見回しのドラッグが、いま続いているか、続いていないかの区別のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum 右ボタンの見回しの状態 {
    #[default]
    見回していない,
    見回している,
}

impl M不変Data for 右ボタンの見回しの状態 {}
impl MValueObject for 右ボタンの見回しの状態 {}

impl 右ボタンの見回しの状態 {
    pub fn from見回しているか(見回しているか: bool) -> Self {
        if 見回しているか { Self::見回している } else { Self::見回していない }
    }

    /// @explain @contract 見回しているか。見回しているあいだは、Ctrl を伴うショートカットだけを照合する。
    pub fn 見回しているか(self) -> bool {
        match self {
            Self::見回している => true,
            Self::見回していない => false,
        }
    }
}
