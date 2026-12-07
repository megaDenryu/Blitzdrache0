//! プレハブCommand: プレハブを変える1回の操作。木のコマンド・形のコマンド(形の識別子との組)・ファイル全体の値のコマンドの3つの選択肢を持つ。分ける軸は書き換える物である。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断6、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_model_editing_core::{モデル全体の値Command, 形Command, 形の識別子};

use crate::木Command;

/// プレハブCommandとは、プレハブを変える1回の操作を、木のコマンド・形のコマンド・ファイル全体の値のコマンドのどれかで表したもののことである。
#[derive(Debug, Clone, PartialEq)]
pub enum プレハブCommand {
    /// ゲームオブジェクトの木と形Mapを変える。
    木(木Command),
    /// 形Mapの形1つの積み重ねを変える。
    形 {
        /// 変える形。
        形: 形の識別子,
        /// 形のコマンド。
        コマンド: 形Command,
    },
    /// ファイル全体の値(モデルの骨格・名前付きの画像Map・材質Map)を変える。骨を消すコマンドは、その骨を指す全部の形のスキンの層も書き換える。
    モデル全体の値(モデル全体の値Command),
}

impl M不変Data for プレハブCommand {}
impl MStateMachineCommandInput for プレハブCommand {}
impl MCommand for プレハブCommand {}

impl プレハブCommand {
    /// 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::木(コマンド) => コマンド.操作の名前(),
            Self::形 { コマンド, .. } => コマンド.操作の名前(),
            Self::モデル全体の値(コマンド) => コマンド.操作の名前(),
        }
    }
}
