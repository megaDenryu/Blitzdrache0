//! @explain @contract ブラシの1回の動きで世界の高さの格子を変えるコマンド。検査と適用は同じ押し当ての列を使う。
//! 押し当てた場所はブラシを押したときの範囲のチャンクの中心から測り、コマンドはその範囲を持つ。編集中のチャンクを後で切り替えても、コマンドが変える格子点は変わらない。
use crate::{チャンクの格子点の範囲, 世界の高さの格子, 押し当ての番号, 造成のストローク, 造成の押し当て, 造成の確認Error};
use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

/// @explain 造成Commandとは、シーンのファイルの世界の高さの格子をブラシの1回の動きで変えるコマンドである。
#[derive(Debug, Clone, PartialEq)]
pub enum 造成Command {
    /// @explain 押した範囲の中心から測った押し当ての列を、押し当てた順に適用する。
    押し当てる {
        /// @explain ブラシを押したときの範囲。押し当てた場所はこの範囲のチャンクの中心から測る。
        範囲: チャンクの格子点の範囲,
        /// @explain 押し当てた順の列。
        ストローク: 造成のストローク,
    },
}
impl M不変Data for 造成Command {}
impl MStateMachineCommandInput for 造成Command {}
impl MCommand for 造成Command {}
impl 造成Command {
    // @contract 範囲が格子と同じ区画割りのものであり、押し当てた場所がどれも世界の内側にあり、押し当ての列を適用しても高さが単精度に収まることを確認する。
    pub(crate) fn check世界の高さの格子(&self, 格子: &世界の高さの格子) -> Result<(), 造成の確認Error> {
        let 範囲 = self.範囲();
        if 範囲.区画割り() != 格子.区画割り() {
            return Err(造成の確認Error::範囲が世界の区画割りと違う);
        }
        let 押し当ての列 = self.押し当ての列();
        if let Some(押し当てた場所の番号) = 押し当ての列.iter().position(|押し当て| !範囲.押し当てた場所が世界の内側か(押し当て.押し当てた場所())) {
            return Err(造成の確認Error::押し当てた場所が世界の外にある { 押し当てた場所の番号 });
        }
        let mut 最大 = 格子.高さの絶対値の最大();
        for (押し当てた場所の番号, 押し当て) in 押し当ての列.iter().enumerate() {
            最大 = match 押し当て.単精度に収まる絶対値の最大を見積もる(最大) {
                Some(次の最大) => 次の最大,
                None => {
                    return Err(造成の確認Error::押し当てた高さが単精度に収まらないおそれがある {
                        押し当てた場所の番号: 押し当ての番号::new(押し当てた場所の番号),
                    });
                }
            };
        }
        Ok(())
    }

    // @contract 押し当ての列を押し当てた順に格子へ押し当てる。前提: コマンドは `check世界の高さの格子` を通っている。
    pub(crate) fn apply世界の高さの格子(&self, 格子: 世界の高さの格子) -> 世界の高さの格子 {
        let 範囲 = self.範囲();
        self.押し当ての列().iter().fold(格子, |格子, 押し当て| 格子.apply押し当て(&範囲, 押し当て))
    }

    /// @explain コマンドが持つ押し当てを押し当てた順に読む。
    pub fn 押し当ての列(&self) -> &[造成の押し当て] {
        match self {
            Self::押し当てる { ストローク, .. } => ストローク.押し当ての列(),
        }
    }

    /// @explain ブラシを押したときの範囲。押し当てた場所はこの範囲のチャンクの中心から測る。
    pub fn 範囲(&self) -> チャンクの格子点の範囲 {
        match self {
            Self::押し当てる { 範囲, .. } => *範囲,
        }
    }
}
