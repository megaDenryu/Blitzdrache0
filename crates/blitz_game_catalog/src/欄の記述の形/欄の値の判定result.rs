//! @explain @purpose @see 欄の値の判定Result: コンポーネントの欄の値1つを、目録の欄の値の記述と照らし合わせた結果。照らし合わせ(契約B6)のうち、範囲の外の値・選択肢に無い値・種類の合わない値を、値1つについて判定する。
//! 範囲と選べる名前の意味は目録の側の知識なので、判定は目録のクレートの `欄の値の記述` が持ち、層5の画面はこの結果を読む。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B6。

use blitz_design::{MResult, M不変Data};

/// @explain 欄の値の判定Resultとは、コンポーネントの欄の値1つが欄の値の記述に合うか、合わなければどう合わないかの判定の結果のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 欄の値の判定Result {
    /// @explain 種類が同じで、範囲と選べる名前にも合う。
    合う,
    種類が合わない,
    範囲の外,
    選択肢に無い,
}

impl M不変Data for 欄の値の判定Result {}
impl MResult for 欄の値の判定Result {}
