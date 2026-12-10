//! 保存先へ書き込めなかったか、保存先を読めなかったことの理由。作るのは、ファイルを開いて読み書きする保存先のメソッドと、保存先へ利用者のファイルを書いて読む工程だけである。

use blitz_design::{MValueObject, M不変Data};

use crate::{保存先, 入出力の向き};

/// 保存先の入出力Errorとは、保存先へ書き込めなかったか、保存先を読めなかったことの理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("保存先 {} {向き}: {説明}", .保存先.表示用の表記())]
pub struct 保存先の入出力Error {
    向き: 入出力の向き,
    保存先: 保存先,
    種類: std::io::ErrorKind,
    説明: String,
}

impl M不変Data for 保存先の入出力Error {}
impl MValueObject for 保存先の入出力Error {}

impl 保存先の入出力Error {
    // 保存先を読み書きした入出力の失敗から作る。保存先のメソッドと、下の2つの作り方だけが呼ぶ。
    pub(crate) fn new(向き: 入出力の向き, 保存先: 保存先, エラー: &std::io::Error) -> Self {
        Self {
            向き,
            保存先,
            種類: エラー.kind(),
            説明: エラー.to_string(),
        }
    }

    // 保存先へ書き込めなかった入出力の失敗から作る。
    pub(crate) fn from書き込みの失敗(保存先: &保存先, エラー: &std::io::Error) -> Self {
        Self::new(入出力の向き::書き込み, 保存先.clone(), エラー)
    }

    // 保存先を読めなかった入出力の失敗から作る。
    pub(crate) fn from読み込みの失敗(保存先: &保存先, エラー: &std::io::Error) -> Self {
        Self::new(入出力の向き::読み込み, 保存先.clone(), エラー)
    }

    /// 失敗したのが書き込みか読み込みか。
    pub fn 向き(&self) -> 入出力の向き {
        self.向き
    }

    /// 失敗した保存先。
    pub fn 保存先(&self) -> &保存先 {
        &self.保存先
    }

    /// OSが返した入出力の失敗の種類。
    pub fn 種類(&self) -> std::io::ErrorKind {
        self.種類
    }
}
