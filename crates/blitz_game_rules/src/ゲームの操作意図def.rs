//! @explain @purpose @see ゲームロジック層が消費する操作の意図と、確定済みの操作入力からそこへの写像を所有する。
//!
//! 写像をゲーム側へ置くのは、どの操作がどんな意味を持つかがゲームごとに変わるためである。共通入力層が担うのは
//! デバイスからデバイス非依存の入力までの段階であり、その先の意味付けがこの写像である(判断3の2段階の構成)。
//! 意図は、胴体の移動の命令の組を持つ `MValueObject` であり、ゲームの物理の前の処理の中で局所変数として運ぶ。写像は命令の組ごとの解釈を呼んで組む。
//! 胴体の移動は意図を丸ごと受け取らない。ゲーム(`歩くだけ`)が物理の前の処理の中で意図から命令の組を取り出し、胴体の移動は命令の組だけを受け取る。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断3」。

use blitz_design::{MValueObject, M不変Data};

use blitz_game::確定済みの操作入力;
use blitz_game::胴体の移動Commands;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ゲームの操作意図 {
    胴体の移動の命令の組: 胴体の移動Commands,
}

impl M不変Data for ゲームの操作意図 {}
impl MValueObject for ゲームの操作意図 {}

impl ゲームの操作意図 {
    pub fn new(胴体の移動の命令の組: 胴体の移動Commands) -> Self {
        Self { 胴体の移動の命令の組 }
    }

    pub fn 無操作() -> Self {
        Self::new(胴体の移動Commands::何もしない())
    }

    pub fn from確定済みの操作入力(入力: 確定済みの操作入力) -> Self {
        Self::new(胴体の移動Commands::from確定済みの操作入力(&入力))
    }

    /// @explain 適用の方式を通した入力が無い刻みでは、無操作の意図を作る。
    pub fn from適用の方式を通した操作入力(入力: Option<確定済みの操作入力>) -> Self {
        入力.map(Self::from確定済みの操作入力).unwrap_or_else(Self::無操作)
    }

    pub fn 胴体の移動の命令の組(&self) -> 胴体の移動Commands {
        self.胴体の移動の命令の組
    }
}
