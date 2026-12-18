//! @proof @explain 値を入れるコマンドの引数。参照の値は閉路の確認に使う表と一緒に持つ。
use crate::{アセットの識別子, 公開パラメータの値, 木のコマンドの確認Error};
use blitz_editor_core::アセットの参照の表;
use blitz_game_catalog::コンポーネントの欄の値;
use std::sync::Arc;

/// @proof インスタンスに置く値と、その操作に必要な確認材料。
#[derive(Debug, Clone, PartialEq)]
pub enum 公開パラメータの値の変更 {
    /// @explain 宣言元の既定値を使う。
    既定に戻す,
    欄の値(コンポーネントの欄の値),
    /// @explain プレハブの参照を置く。参照の表は操作を組んだ時点のもの。
    プレハブの参照(アセットの識別子, Arc<アセットの参照の表>),
}
impl 公開パラメータの値の変更 {
    pub(super) fn check変更後の値(&self, 配置先: アセットの識別子) -> Result<Option<公開パラメータの値>, 木のコマンドの確認Error> {
        match self {
            Self::既定に戻す => Ok(None),
            Self::欄の値(値) => Ok(Some(公開パラメータの値::欄の値(値.clone()))),
            Self::プレハブの参照(先, 表) => {
                check参照先(配置先, *先, 表)?;
                Ok(Some(公開パラメータの値::プレハブの参照(*先)))
            }
        }
    }
}

pub(super) fn check参照先(配置先: アセットの識別子, 先: アセットの識別子, 表: &アセットの参照の表) -> Result<(), 木のコマンドの確認Error> {
    if 配置先 == 先 {
        return Err(木のコマンドの確認Error::自分のプレハブを参照する);
    }
    if 表.参照を足すと閉路ができるか(配置先, 先) {
        return Err(木のコマンドの確認Error::プレハブの参照が閉路を作る);
    }
    Ok(())
}
impl blitz_design::M不変Data for 公開パラメータの値の変更 {}
impl blitz_design::MValueObject for 公開パラメータの値の変更 {}
