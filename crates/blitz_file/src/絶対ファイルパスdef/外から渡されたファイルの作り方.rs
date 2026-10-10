//! 外から渡されたファイルの作り方: 絶対ファイルパスを外の世界(起動引数・ダイアログ)が名指したファイルから作る2つの関連関数。呼ばれるのは、ファイルが決まった時点(起動・ダイアログで選んだ時点)の1回だけである。
//!
//! ルートの作り方と同じく、作る時点で `std::path::absolute` で絶対パスへ直し、作業ディレクトリへの依存をこの1回に閉じる。
//! ファイルの名前で終わっていないパス(ルートそのものか `..` で終わるもの)はファイルを指さないため拒む。

use std::path::PathBuf;

use super::super::ルートを作れない理由def::ルートの生成Error;
use super::絶対ファイルパス;

impl 絶対ファイルパス {
    /// 起動引数が名指したファイル。相対パスなら作業ディレクトリを基準に絶対パスへ直す。
    pub fn try_from起動引数(引数: impl Into<PathBuf>) -> Result<Self, ルートの生成Error> {
        Self::try_fromファイルのパス(引数.into())
    }

    /// OS標準のダイアログで選ばれたファイル。
    pub fn try_fromダイアログで選ばれたもの(選ばれたもの: impl Into<PathBuf>) -> Result<Self, ルートの生成Error> {
        Self::try_fromファイルのパス(選ばれたもの.into())
    }

    fn try_fromファイルのパス(パス: PathBuf) -> Result<Self, ルートの生成Error> {
        if パス.as_os_str().is_empty() {
            return Err(ルートの生成Error::空である);
        }
        let 絶対パス = std::path::absolute(&パス).map_err(|誤り| ルートの生成Error::絶対パスにできない {
            元のパス: パス.display().to_string(),
            事由: 誤り.to_string(),
        })?;
        if 絶対パス.file_name().is_none() || 絶対パス.parent().is_none() {
            return Err(ルートの生成Error::ファイルを指さない { 元のパス: パス.display().to_string() });
        }
        Ok(Self::from絶対のパス(絶対パス))
    }
}
