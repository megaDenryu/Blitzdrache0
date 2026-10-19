//! 名指しの選び方と初期状態の数え上げ方を選べるtest準備。2つの地点を行き来するだけの領域である。
//!
//! **この領域は検証器自身の単体テストのtest準備であり、実ゲームの仕様の代表ケースでも受理の根拠でもない**
//! (Issue #174 のオーナー裁定)。地点も甲乙も実在のドメインの量ではない。
//!
//! 状態の識別用情報は常に地点そのものでありまとめない。まとめるかどうかを名指しの側だけで選べるようにしてあるのは、
//! 異なる値に同じ名指しを与えたことが、異なる状態に同じ識別用情報を与えたこととは別の欠陥であることをテストが見るためである。
//! 繋いだ表記が紛れる名前を選べるのは、状態遷移の識別子が前状態と入力を1本の文字列へ連結しないことを見るためである
//! 参照: `crates/blitz_design_verification/src/状態遷移モデルdef/状態遷移の識別子def.rs`。
//!
//! 名指しの実装は子モジュールに置く(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の5号の、名前の付く工程の分離)。

#[path = "naming_choice_domain/enumeration.rs"]
mod enumeration;
#[path = "naming_choice_domain/naming.rs"]
mod naming;

use blitz_design::{MCommand, MModelEvent, MModelState, MStateMachineCommandInput, M不変Data};

/// test準備の名前の空間。Rustのソースから抽出した概念と混ざらないようにこの表記だけをここへ入れる。
pub(super) const 地点の名前の空間: &str = "名指しを選ぶ領域のtest準備";

/// この領域の状態。甲の地点と乙の地点の2つしかない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 地点 {
    甲,
    乙,
}

/// この領域のコマンド。どちらの地点へ動くかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 地点Command {
    甲へ動く,
    乙へ動く,
}

/// この領域の出来事。どちらの地点へ動いたかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 地点Event {
    甲へ動いた,
    乙へ動いた,
}

/// 名指しの選び方。どこでまとめるか、あるいは繋いだ表記が紛れる名前にするかを選ぶ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 名指しの選び方 {
    /// 状態もコマンドも出来事も、互いに等しくない値へ別の名前を与える。
    どれも同じ名前にまとめない,
    /// 2つのコマンドへ同じ名前を与える。
    コマンドを同じ名前にまとめる,
    /// 2つの出来事へ同じ名前を与える。
    出来事を同じ名前にまとめる,
    /// どの名前も互いに別でありながら、前状態と入力の表記を繋ぐと別の組と同じ1行になる名前にする。
    繋いだ表記が紛れる名前にする,
}

/// 初期状態の数え上げ方。全件で答えるか、連続量を含む標本で答えるかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 初期状態の数え上げ方 {
    /// 初期状態を全件並べたと名乗る。
    全件で答える,
    /// 初期状態は代表の標本に限ると名乗る。
    連続量を含む標本で答える,
}

/// 領域の組み立ての入力。同型の列挙を引数として並べると取り違えても型が通るため名前付きの組にする。
pub struct 名指しを選ぶ領域の構成 {
    名指しの選び方: 名指しの選び方,
    初期状態の数え上げ方: 初期状態の数え上げ方,
}

impl 名指しを選ぶ領域の構成 {
    /// 名指しをどう選ぶかと、初期状態をどう数え上げるかから組む。
    pub fn new(名指しの選び方: 名指しの選び方, 初期状態の数え上げ方: 初期状態の数え上げ方) -> Self {
        Self {
            名指しの選び方, 初期状態の数え上げ方
        }
    }
}

/// 2つの地点を行き来する領域。名指しの選び方と初期状態の数え上げ方を構成で受け取る。
pub struct 名指しを選ぶ領域 {
    構成: 名指しを選ぶ領域の構成,
}

impl M不変Data for 地点 {}
impl MModelState for 地点 {}
impl M不変Data for 地点Command {}
impl MCommand for 地点Command {}
impl MStateMachineCommandInput for 地点Command {}
impl M不変Data for 地点Event {}
impl MModelEvent for 地点Event {}

impl 名指しを選ぶ領域 {
    /// 構成から領域を組む。
    pub fn new(構成: 名指しを選ぶ領域の構成) -> Self {
        Self { 構成 }
    }

    /// この領域が選んだ名指しの選び方。
    pub(super) const fn 名指しの選び方(&self) -> 名指しの選び方 {
        self.構成.名指しの選び方
    }

    /// この領域が選んだ初期状態の数え上げ方。
    pub(super) const fn 初期状態の数え上げ方(&self) -> 初期状態の数え上げ方 {
        self.構成.初期状態の数え上げ方
    }
}
