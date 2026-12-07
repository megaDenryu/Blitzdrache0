//! モデルのUVCommand: UV の層の UV を変える1回の操作。確認は UV の層の編集先が行い、断る理由は `UVのコマンドの確認Error` にある。
//! UV のコマンドを足すときは、ここへ選択肢と操作の名前を1つずつ足し、UV の層の編集先の振り分けへ確認を1つ足す。`形Command` と `モデル全体の値Command` の選択肢は変えない。

use std::collections::BTreeSet;

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

use crate::{UVの移動量, 層の識別子, 面の角の識別子};

/// モデルのUVCommandとは、UV の層の UV を変える1回の操作を、UV を投影する・UV を動かすのどちらかで表したもののことである。
#[derive(Debug, Clone, PartialEq)]
pub enum モデルのUVCommand {
    /// UV の層の今の結果の全部の面の角へ、箱の6方向への投影で UV を付け直す。
    UVを投影する {
        /// 投影する UV の層の識別子。
        層: 層の識別子,
    },
    /// UV の層の今の結果の、選んだ面の角の UV を、同じ移動量だけ動かす。
    UVを動かす {
        /// UV を動かす UV の層の識別子。
        層: 層の識別子,
        /// 動かす面の角。
        面の角set: BTreeSet<面の角の識別子>,
        /// 動かす量。零でない。
        移動量: UVの移動量,
    },
}

impl M不変Data for モデルのUVCommand {}
impl MStateMachineCommandInput for モデルのUVCommand {}
impl MCommand for モデルのUVCommand {}

impl モデルのUVCommand {
    /// コマンドが書き換える UV の層の識別子。
    pub(crate) fn 名指した層(&self) -> 層の識別子 {
        match self {
            Self::UVを投影する { 層 } | Self::UVを動かす { 層, .. } => *層,
        }
    }

    /// 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::UVを投影する { .. } => "UV を投影する",
            Self::UVを動かす { .. } => "UV を動かす",
        }
    }
}
