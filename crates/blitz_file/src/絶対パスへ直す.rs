//! @explain @purpose 絶対パスへ直す工程: 外から渡された生のパスを、作業ディレクトリを基準に絶対パスへ直す。
//!
//! 作業ディレクトリへの依存を、絶対ディレクトリパスと絶対ファイルパスの作り方の両方が、この1か所へ閉じる。
//! 生の `PathBuf` を受けて返すのは、外のパスが型付きのパスへ入る境界の1か所だけだからである。

use std::path::PathBuf;

use super::ルートを作れない理由def::ルートの生成Error;

/// @explain 空のパスは断り、相対パスは作業ディレクトリを基準に絶対パスへ直す。
pub(crate) fn try_絶対パスへ直す(パス: PathBuf) -> Result<PathBuf, ルートの生成Error> {
    if パス.as_os_str().is_empty() {
        return Err(ルートの生成Error::空である);
    }
    std::path::absolute(&パス).map_err(|エラー| ルートの生成Error::絶対パスにできない {
        元のパス: パス.display().to_string(),
        事由: エラー.to_string(),
    })
}
