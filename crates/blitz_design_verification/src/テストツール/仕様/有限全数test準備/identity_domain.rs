//! @explain @contract @purpose 状態の識別用情報への変換の仕方を選べるtest準備。歩数を1つずつ動かすだけの領域であり、取りうるコマンドを全件で数え上げる。
//!
//! **この領域は検証器自身の単体テストのtest準備であり、実ゲームの仕様の代表ケースでも受理の根拠でもない**
//! (Issue #174 のオーナー裁定)。歩数は実在のドメインの量ではない。
//!
//! 名指し方と識別用情報への変換の仕方を別々に選べるようにしてあるのは、この2つが別のメソッドであることをテストが確認するためである。
//! 粗く名指す領域でも、識別用情報への変換の仕方が別の状態を1つへまとめなければ探索は状態を1件も捨てない。識別用情報への変換の仕方が名指しと同じ粗さで
//! 状態をまとめれば、探索は異なる状態に同じ識別用情報を与えたことを検出して全件を名乗らない。歩数の上限と下限で同じ説明の文で失敗するのは、
//! 同じ文面の別の失敗が1つのノードへ1つにまとめられないことを見るためである。

use blitz_design::{MCommand, MModelEvent, MModelState, MStateMachineCommandInput, M不変Data};

use crate::{数え上げ, 有限に数え上げられる領域, 状態遷移の帰結, 設計概念の識別用情報};

/// @explain @purpose test準備の名前の空間。Rustのソースから抽出した概念と混ざらないようにこの表記だけをここへ入れる。
const 歩数の名前の空間: &str = "歩数を動かす領域のtest準備";

// @purpose 上限でも下限でも同じ文で失敗する。同じ文面の別の失敗が同じノードへ1つにまとめられないことを見るために、意図して同じ文にしてある。
const 動けない説明: &str = "これ以上は動けない";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 歩数(u8);

/// @explain この領域のコマンド。1歩進むか1歩戻るかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 歩数Command {
    進む,
    戻る,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 歩数Event {
    歩数が1つ動いた,
}

/// @explain 状態の名指し方。人が読む表示の粗さを選ぶ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 状態の名指し方 {
    /// @explain @contract 歩数をそのまま名前に入れる。異なる歩数が同じ名前を持つことは無い。
    歩数をそのまま名指す,
    /// @explain 歩数の偶奇だけを名前に入れる。歩数0と歩数2が同じ名前を持つ。`blitz_esca` が位置をマスの番号へ丸めるのと同じ粗さである。
    偶奇だけで名指す,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 状態の識別用情報への変換の仕方 {
    /// @explain @contract 歩数をそのまま識別用情報にする。異なる歩数が同じ識別用情報へ写ることは無い。
    歩数をそのまま写す,
    /// @explain 歩数の偶奇だけを識別用情報にする。歩数0と歩数2が同じ識別用情報へ写り、探索が2件目を捨てる。
    偶奇へまとめる,
}

/// @explain 歩数を0から上限までの間で動かす領域。
pub struct 歩数を動かす領域 {
    上限の歩数: u8,
    名指し方: 状態の名指し方,
    写し方: 状態の識別用情報への変換の仕方,
}

impl M不変Data for 歩数 {}
impl MModelState for 歩数 {}
impl M不変Data for 歩数Command {}
impl MCommand for 歩数Command {}
impl MStateMachineCommandInput for 歩数Command {}
impl M不変Data for 歩数Event {}
impl MModelEvent for 歩数Event {}

impl 歩数を動かす領域 {
    pub fn new(上限の歩数: u8, 名指し方: 状態の名指し方, 写し方: 状態の識別用情報への変換の仕方) -> Self {
        Self { 上限の歩数, 名指し方, 写し方 }
    }
}

impl 有限に数え上げられる領域 for 歩数を動かす領域 {
    type 状態 = 歩数;
    type コマンド = 歩数Command;
    type 出来事 = 歩数Event;
    type 状態の識別用情報 = u8;

    fn 初期状態を数え上げる(&self) -> 数え上げ<Self::状態> {
        数え上げ::全件(vec![歩数(0)])
    }

    fn 状態で試すコマンドを数え上げる(&self, _状態: &Self::状態) -> 数え上げ<Self::コマンド> {
        数え上げ::全件(vec![歩数Command::進む, 歩数Command::戻る])
    }

    fn 一回の状態遷移を行う(&self, 状態: &Self::状態, コマンド: &Self::コマンド) -> 状態遷移の帰結<Self::状態, Self::出来事> {
        let 動けた先の歩数 = match コマンド {
            歩数Command::進む => (状態.0 < self.上限の歩数).then(|| 状態.0.saturating_add(1)),
            歩数Command::戻る => (状態.0 > 0).then(|| 状態.0.saturating_sub(1)),
        };
        match 動けた先の歩数 {
            Some(次の歩数) => 状態遷移の帰結::成功 {
                次の状態: 歩数(次の歩数),
                出来事一覧: vec![歩数Event::歩数が1つ動いた],
            },
            None => 状態遷移の帰結::失敗 {
                元の状態: *状態,
                説明: 動けない説明.to_string(),
            },
        }
    }

    fn to状態の識別用情報(&self, 状態: &Self::状態) -> Self::状態の識別用情報 {
        match self.写し方 {
            状態の識別用情報への変換の仕方::歩数をそのまま写す => 状態.0,
            状態の識別用情報への変換の仕方::偶奇へまとめる => 状態.0 % 2,
        }
    }

    fn 状態を名指す(&self, 状態: &Self::状態) -> 設計概念の識別用情報 {
        let 表記 = match self.名指し方 {
            状態の名指し方::歩数をそのまま名指す => format!("歩数(第{}歩)", 状態.0),
            状態の名指し方::偶奇だけで名指す => format!("歩数({}歩目)", if 状態.0 % 2 == 0 { "偶数" } else { "奇数" }),
        };
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(歩数の名前の空間, &表記)
    }

    fn コマンドを名指す(&self, コマンド: &Self::コマンド) -> 設計概念の識別用情報 {
        let 語 = match コマンド {
            歩数Command::進む => "進む",
            歩数Command::戻る => "戻る",
        };
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(歩数の名前の空間, &format!("歩数の操作({語})"))
    }

    fn 出来事を名指す(&self, _出来事: &Self::出来事) -> 設計概念の識別用情報 {
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(歩数の名前の空間, "歩数が1つ動いた")
    }

    fn 規則を名指す(&self) -> 設計概念の識別用情報 {
        設計概念の識別用情報::from実行時のドメイン概念の名前の空間と名前(歩数の名前の空間, "歩数を動かす規則")
    }
}
