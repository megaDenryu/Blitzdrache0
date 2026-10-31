//! 外から渡されたファイルの作り方: 起動引数、ダイアログ、OSが名指した実行ファイルから絶対ファイルパスを作る関連関数。
//!
//! ルートの作り方と同じく、作る時点で `std::path::absolute` で絶対パスへ直し、作業ディレクトリへの依存をこの1回に閉じる。
//! ファイルの名前で終わっていないパス(ルートそのものか `..` で終わるもの)はファイルを指さないため拒む。

use std::path::PathBuf;

use super::super::ルートを作れない理由def::ルートの生成Error;
use super::絶対ファイルパス;

impl 絶対ファイルパス {
    /// OSが示す現在の実行ファイル。裁定までは開発の道具とゲームの開発用の既定値だけに使い、配るエディターでは使わない。
    pub fn try_実行ファイル() -> Result<Self, ルートの生成Error> {
        let 実行ファイル = std::env::current_exe().map_err(|エラー| ルートの生成Error::実行ファイルの場所が分からない { 事由: エラー.to_string() })?;
        Self::try_fromファイルのパス(実行ファイル)
    }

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
        let 絶対パス = std::path::absolute(&パス).map_err(|エラー| ルートの生成Error::絶対パスにできない {
            元のパス: パス.display().to_string(),
            事由: エラー.to_string(),
        })?;
        if 絶対パス.file_name().is_none() || 絶対パス.parent().is_none() {
            return Err(ルートの生成Error::ファイルを指さない { 元のパス: パス.display().to_string() });
        }
        Ok(Self::from絶対のパス(絶対パス))
    }
}
