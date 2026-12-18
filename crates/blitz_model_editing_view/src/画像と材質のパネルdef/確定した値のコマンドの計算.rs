//! @explain @contract @purpose @see 確定した値のコマンドの計算: 利用者が選んだ材質の欄で確定した値と、映しているファイルの今の材質から、材質を変えるコマンドを計算する。
//! 切り出しの根拠は、`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の条5(呼び出し連鎖の中の独立した工程)である。受け取るのは、確定した欄の値と映しているファイルであり、返すのはコマンド(確定した値が今の材質と同じなら None)か、コアの値を作る関数が断った理由である。
//! 名前と基本色と粗さと金属度は、コアの入力を確認して作る関数(`材質の名前::try_from文字列`・`線形の色::try_from成分`・`材質の係数::try_from値`)を通る。画面は範囲の規則を持たない。

use blitz_editor_core::欄の値;
use blitz_model_editing_core::{モデルの材質Command, モデル全体の値Command, 材質, 材質の係数, 材質の名前, 線形の色};

use super::画像と材質の欄def::画像と材質の欄;
use super::画像と材質の欄の値の変換::{try_to倍率, try_to文字列};
use super::画像と材質の欄の確定error::画像と材質の欄の確定Error;
use crate::映しているプレハブdef::映しているプレハブ;

impl 画像と材質の欄 {
    /// @explain @contract @purpose 確定した欄の値から、ファイルへ適用するコマンドを計算する。確定した値が今の材質と同じなら `Ok(None)` を返す(同じ値を履歴へ積まないため)。下書きの欄と、ファイルに無い材質の欄は `Ok(None)` を返す。
    pub(super) fn try_calc確定した値のコマンド(&self, 新しい値: &欄の値, ファイル: &映しているプレハブ<'_>) -> Result<Option<モデル全体の値Command>, 画像と材質の欄の確定Error> {
        let Some(識別子) = self.材質() else {
            return Ok(None);
        };
        let Some(今の材質) = ファイル.モデル全体の値().材質map().find材質(識別子) else {
            return Ok(None);
        };
        let 新しい材質 = self.try_calc置き換えた材質(今の材質, 新しい値)?;
        Ok((新しい材質 != *今の材質).then_some(モデル全体の値Command::材質(モデルの材質Command::材質を変える { 材質: 識別子, 値: 新しい材質 })))
    }

    // @explain 今の材質の、この欄の項目だけを新しい値へ置き換えた材質。コアの値を作る関数が断った値は、その理由を返す。
    fn try_calc置き換えた材質(&self, 今の材質: &材質, 新しい値: &欄の値) -> Result<材質, 画像と材質の欄の確定Error> {
        match self {
            Self::材質の名前(_) => Ok(今の材質.clone().with名前(材質の名前::try_from文字列(try_to文字列(新しい値)?).map_err(画像と材質の欄の確定Error::from材質の名前の生成error)?)),
            Self::材質の基本色 { 成分, .. } => {
                let mut 色の成分 = 今の材質.基本色().成分();
                色の成分[成分.添字()] = try_to倍率(新しい値)?;
                Ok(今の材質.clone().with基本色(線形の色::try_from成分(色の成分)?))
            }
            Self::材質の粗さ(_) => Ok(今の材質.clone().with粗さ(材質の係数::try_from値(try_to倍率(新しい値)?)?)),
            Self::材質の金属度(_) => Ok(今の材質.clone().with金属度(材質の係数::try_from値(try_to倍率(新しい値)?)?)),
            Self::空の画像の名前 | Self::空の画像の幅 | Self::空の画像の高さ | Self::空の画像の色(_) | Self::新しい材質の名前 => Ok(今の材質.clone()),
        }
    }
}
