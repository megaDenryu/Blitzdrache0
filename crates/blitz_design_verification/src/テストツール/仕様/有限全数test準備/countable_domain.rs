//! @explain @purpose @contract `有限に数え上げられる領域` を実装するtest準備。目盛りを1つずつ進めるだけの領域であり、
//! 探索が実物の状態遷移するメソッドを呼んで状態遷移モデルを組めることと、数え上げが標本に限ると名乗ったときに
//! 網羅性がそれを引き継ぐことをテストが確認するために置く。
//!
//! **この領域は検証器自身の単体テストのtest準備であり、実ゲームの仕様の代表ケースでも受理の根拠でもない**
//! (Issue #174 のオーナー裁定)。目盛りは実在のドメインの量ではない。
//!
//! 数え上げを `連続量を含む標本` で答えるのは、実ゲームの領域(歩行方向のように連続量を引数に取るコマンドを持つ領域)が
//! 標本しか並べられないことを、この小さな領域で写すためである。

use blitz_design::{MCommand, MModelEvent, MModelState, MStateMachineCommandInput, M不変Data};

use crate::{数え上げ, 有限に数え上げられる領域, 状態遷移の帰結, 設計概念の識別用情報};

/// @explain @purpose test準備の名前の空間。Rustのソースから抽出した概念と混ざらないようにこの表記だけをここへ入れる。
const 目盛りの名前の空間: &str = "目盛りを進める領域のtest準備";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 目盛りの位置 {
    目盛り: u8,
}

/// @explain この領域のコマンド。進めるか止まるかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 目盛りCommand {
    進める,
    止まる,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 目盛りEvent {
    目盛りが1つ進んだ,
}

/// @explain @contract 目盛りを上限まで進める領域。上限の目盛りを保持し、そこから先へは進めない。
pub struct 目盛りを進める領域 {
    上限の目盛り: u8,
}

impl M不変Data for 目盛りの位置 {}
impl MModelState for 目盛りの位置 {}
impl M不変Data for 目盛りCommand {}
impl MCommand for 目盛りCommand {}
impl MStateMachineCommandInput for 目盛りCommand {}
impl M不変Data for 目盛りEvent {}
impl MModelEvent for 目盛りEvent {}

impl 目盛りを進める領域 {
    pub fn new(上限の目盛り: u8) -> Self {
        Self { 上限の目盛り }
    }
}

impl 有限に数え上げられる領域 for 目盛りを進める領域 {
    type 状態 = 目盛りの位置;
    type コマンド = 目盛りCommand;
    type 出来事 = 目盛りEvent;
    type 状態の識別用情報 = 目盛りの位置;

    fn 初期状態を数え上げる(&self) -> 数え上げ<Self::状態> {
        数え上げ::全件(vec![目盛りの位置 { 目盛り: 0 }])
    }

    fn 状態で試すコマンドを数え上げる(&self, _状態: &Self::状態) -> 数え上げ<Self::コマンド> {
        数え上げ::連続量を含む標本 {
            標本: vec![目盛りCommand::進める, 目盛りCommand::止まる],
            連続量の説明: "進める量が連続量であると仮に名乗らせたtest準備である".to_string(),
        }
    }

    fn 一回の状態遷移を行う(&self, 状態: &Self::状態, コマンド: &Self::コマンド) -> 状態遷移の帰結<Self::状態, Self::出来事> {
        match コマンド {
            目盛りCommand::止まる => 状態遷移の帰結::成功 {
                次の状態: 状態.clone(),
                出来事一覧: Vec::new(),
            },
            目盛りCommand::進める if 状態.目盛り < self.上限の目盛り => 状態遷移の帰結::成功 {
                次の状態: 目盛りの位置 { 目盛り: 状態.目盛り.saturating_add(1) },
                出来事一覧: vec![目盛りEvent::目盛りが1つ進んだ],
            },
            目盛りCommand::進める => 状態遷移の帰結::失敗 {
                元の状態: 状態.clone(),
                説明: format!("目盛り{}は上限{}であり、これ以上進めない", 状態.目盛り, self.上限の目盛り),
            },
        }
    }

    /// @explain @contract 状態そのものを識別用情報にする。目盛りは整数であり、異なる目盛りが同じ識別用情報へ写ることはない。
    fn to状態の識別用情報(&self, 状態: &Self::状態) -> Self::状態の識別用情報 {
        状態.clone()
    }

    fn 状態を名指す(&self, 状態: &Self::状態) -> 設計概念の識別用情報 {
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(目盛りの名前の空間, &format!("目盛りの位置(第{}目盛り)", 状態.目盛り))
    }

    fn コマンドを名指す(&self, コマンド: &Self::コマンド) -> 設計概念の識別用情報 {
        let 語 = match コマンド {
            目盛りCommand::進める => "進める",
            目盛りCommand::止まる => "止まる",
        };
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(目盛りの名前の空間, &format!("目盛りの操作({語})"))
    }

    fn 出来事を名指す(&self, _出来事: &Self::出来事) -> 設計概念の識別用情報 {
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(目盛りの名前の空間, "目盛りが1つ進んだ")
    }

    fn 規則を名指す(&self) -> 設計概念の識別用情報 {
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(目盛りの名前の空間, "目盛りを進める規則")
    }
}
