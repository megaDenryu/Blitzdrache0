//! @explain 形の描き方は、同じ根の中で面の材質ごとにまとめる場合、メッシュを共有してインスタンスとして描く場合、スキンを持つ場合の描き方と配置を表す。形が属する根は、描き方の列を持つ根の描き方が持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変換};

use crate::形の鍵;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 形の描き方 {
    /// @explain 同じ根で面の材質ごとにまとめる。
    まとめる {
        形: 形の鍵,
        /// @explain 形のローカル空間から根の空間への変換。
        置き方: 変換<ローカル, ローカル>,
    },
    /// @explain メッシュを共有して複数の位置に描く。
    インスタンス {
        形: 形の鍵,
        /// @explain 形のローカル空間から根の空間への変換を、ゲームオブジェクトの先行順に並べた列。
        置き方の列: Vec<変換<ローカル, ローカル>>,
    },
    /// @explain スキンの形を個別に描く。
    スキン {
        形: 形の鍵,
        /// @explain 形のローカル空間から根の空間への変換。
        置き方: 変換<ローカル, ローカル>,
    },
}

impl M不変Data for 形の描き方 {}
impl MValueObject for 形の描き方 {}

impl 形の描き方 {
    // @explain 描く形の鍵。
    pub(crate) fn 形(&self) -> 形の鍵 {
        match *self {
            Self::まとめる { 形, .. } | Self::インスタンス { 形, .. } | Self::スキン { 形, .. } => 形,
        }
    }

    // @explain @contract 形のローカル空間のメッシュをメッシュの表に1つだけ置き、同じ形の鍵を持つほかの描き方と共有するか。まとめる形は根の空間へ置いたメッシュを根ごとに作るので共有しない(設計書の決め7)。
    pub(crate) fn メッシュを共有するか(&self) -> bool {
        match self {
            Self::インスタンス { .. } | Self::スキン { .. } => true,
            Self::まとめる { .. } => false,
        }
    }
}
