//! @purpose @explain @contract ビルドの記録のファイル: 開発中のビルド出力先の中の、ビルドの記録のファイル1つ。ファイル名は `出力先のパスの宣言` が持ち、ここは読み書きだけを行う。
//!
//! 書き込みは一時ファイル経由である。書きかけの記録を正本として見せず、書き込みに失敗したとき前の記録が残る。
//! 出力先のパスは、呼び出し側のコンポジションルート(`xtask`・読み込み器を呼ぶエディター)が `開発中のビルド出力先のパス::ルートから組み立てる` で組んで渡す。このクレートは出力先の場所を知らず、パスを組み立てない。

use blitz_file::絶対ファイルパス;

use super::ビルドの記録def::ビルドの記録;
use super::ビルドの記録のread_error::ビルドの記録のreadError;
use super::ビルドの記録のwrite_error::ビルドの記録のwriteError;
use super::出力先のパスの宣言::開発中のビルド出力先のパス;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ビルドの記録のファイル {
    パス: 絶対ファイルパス,
}

impl ビルドの記録のファイル {
    /// @explain @contract コンポジションルートが組んだ出力先のパスから、その中のビルドの記録のファイルを指す。ファイルが在るかは問わない。
    pub fn from出力先(出力先: &開発中のビルド出力先のパス) -> Self {
        Self {
            パス: 出力先.ビルドの記録().clone()
        }
    }

    /// @explain ファイルを読み、ビルドの記録を作る。ファイルが無い・読めない・版が違う・形が壊れているときは、型付きのエラーで断る。
    pub fn try_readビルドの記録(&self) -> Result<ビルドの記録, ビルドの記録のreadError> {
        let 表記 = self.パス.try_read文字列().map_err(|エラー| ビルドの記録のreadError::ファイルを読めない {
            ファイル: self.パス.clone(),
            事由: エラー.to_string(),
        })?;
        ビルドの記録::try_parse表記(&表記).map_err(|理由| ビルドの記録のreadError::中身が壊れている { ファイル: self.パス.clone(), 理由 })
    }

    /// @explain ビルドの記録をファイルへ書く。出力先のディレクトリが無ければ作り、一時ファイル経由で書く。
    pub fn try_writeビルドの記録(&self, 記録: &ビルドの記録) -> Result<(), ビルドの記録のwriteError> {
        self.パス
            .try_親のディレクトリを作って一時ファイル経由で書き込む(記録.to_string().as_bytes())
            .map_err(|エラー| ビルドの記録のwriteError::new(self.パス.clone(), エラー.to_string()))
    }
}
