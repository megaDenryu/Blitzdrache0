//! @explain @see 既存の見た目のプレハブの扱い: 書こうとする見た目のプレハブと同じアセットの識別子のファイルが、プロジェクトに既にあるときの扱い。
//! 参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md` の判断6。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 既存の見た目のプレハブの扱い {
    /// @explain @purpose 書かずに飛ばして報告する。利用者がエディターで直していたものを、黙って失わないための既定である。
    飛ばす,
    /// @explain 同じアセットの識別子のファイルを、組んだ見た目で書き換える。
    書き換える,
}

impl M不変Data for 既存の見た目のプレハブの扱い {}
impl MValueObject for 既存の見た目のプレハブの扱い {}
