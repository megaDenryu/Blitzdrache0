//! @explain @purpose @rejected @contract @see 組み立て規則: 何をどう組み立てるかの種類を数え上げた判別共用体。
//!
//! トレイトでなく判別共用体にするのは、本リポジトリが「条件分岐はenumと網羅的match」を規約にしているためである。
//! 規則の種類が増えるたびに選択肢を足し、網羅性を型で保つ。
//!
//! **選択肢は木と一間四方の骨格の2つである。** 規則を1つ足すと、この網羅的matchへ対応を書き足すまでコンパイルが通らない。
//! 参照: `_doc/設計/部品カタログと接合点.md`「部品カタログと展開器」

use super::instruction::組み立て手順;
use super::一間四方の骨格の規則def::一間四方の骨格の規則;
use super::木の規則def::木の規則;
use super::生成の種def::生成の種;

#[derive(Debug, Clone, PartialEq)]
pub enum 組み立て規則 {
    木(木の規則),
    一間四方の骨格(一間四方の骨格の規則),
}

impl 組み立て規則 {
    /// @explain @contract 種から手順を生む。同じ種と同じ規則からは常に同じ手順が出る。
    pub(super) fn calc組み立て手順(&self, 種: 生成の種) -> 組み立て手順 {
        match self {
            Self::木(規則) => 規則.calc組み立て手順(種),
            Self::一間四方の骨格(規則) => 規則.calc組み立て手順(種),
        }
    }
}
