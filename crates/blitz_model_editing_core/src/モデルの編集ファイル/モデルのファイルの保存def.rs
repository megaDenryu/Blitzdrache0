//! 層3の保存できるファイルの実装。保存の形は、積み重ねだけを書き、計算の結果を書かない。読み込みは、積み重ねを検めて作る関数を通す。
//! 読めない理由は、`モデルのreadError` が持つ。

use blitz_editor_core::{保存できるファイル, 保存の内容};

use crate::保存の形::モデル素データ;
use crate::{モデルのreadError, モデルのファイル};

impl 保存できるファイル for モデルのファイル {
    type 保存の内容のreadError = モデルのreadError;

    fn to保存の内容(&self) -> 保存の内容 {
        モデル素データ::from層の積み重ね(self.積み重ね()).to保存の内容()
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, モデルのreadError> {
        Ok(Self::from積み重ね(モデル素データ::try_parseバイト列(内容.バイト列())?.try_into層の積み重ね()?))
    }
}
