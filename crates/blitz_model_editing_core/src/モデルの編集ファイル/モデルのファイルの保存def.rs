//! 層3の保存できるファイルの実装。保存の形は、積み重ねだけを書き、計算の結果を書かない。読み込みは、積み重ねを検めて作り、骨格と照らしてファイルを作る関数を通す。
//! 骨格の保存の形はまだ無いので、読み込みは骨の無い骨格で作る(スキンの層が骨を指していれば断る)。読めない理由は、`モデルのreadError` が持つ。

use blitz_editor_core::{保存できるファイル, 保存の内容};

use crate::保存の形::モデル素データ;
use crate::{モデルのreadError, モデルのファイル, モデルの値の確認Error, 骨格};

impl 保存できるファイル for モデルのファイル {
    type 保存の内容のreadError = モデルのreadError;

    fn to保存の内容(&self) -> 保存の内容 {
        モデル素データ::from層の積み重ね(self.積み重ね()).to保存の内容()
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, モデルのreadError> {
        let 積み重ね = モデル素データ::try_parseバイト列(内容.バイト列())?.try_into層の積み重ね()?;
        Ok(Self::try_from積み重ねと骨格(積み重ね, 骨格::default()).map_err(モデルの値の確認Error::from)?)
    }
}
