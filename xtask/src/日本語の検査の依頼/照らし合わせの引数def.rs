//! 照らし合わせの引数: `cargo xtask japanese-check-reconcile` の起動引数を読んだ値。位置で渡す結果の JSON を1つだけ持つ。
//!
//! ファイルの引数は、絶対パスならそのまま、相対パスならリポジトリのルートからのパスとして読む(`ファイルの表記`)。

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::ファイルの表記def::ファイルの表記;
use super::依頼の失敗def::日本語の検査の依頼Error;

/// 読んだ起動引数。結果のファイルはまだ書かれたままの表記である。
pub(crate) struct 照らし合わせの引数 {
    結果: ファイルの表記,
}

impl 照らし合わせの引数 {
    /// 起動引数を読む。引数がちょうど1つでないか、`--` で始まる引数があれば、読めない理由を返す。
    pub(crate) fn try_parse起動引数(引数一覧: &[String]) -> Result<Self, 日本語の検査の依頼Error> {
        let 読めない = |理由: String| 日本語の検査の依頼Error::照らし合わせの引数を読めない { 理由 };
        if let Some(引数) = 引数一覧.iter().find(|引数| 引数.starts_with("--")) {
            return Err(読めない(format!("知らない引数 {引数} がある")));
        }
        let [結果] = <[String; 1]>::try_from(引数一覧.to_vec()).map_err(|一覧| 読めない(format!("引数(結果のjson)は1つだが、{}つ渡された", 一覧.len())))?;
        Ok(Self { 結果: ファイルの表記::new(結果) })
    }

    /// 結果の JSON を絶対パスへ直したもの。
    pub(crate) fn try_to結果のファイル(&self, ルート: &絶対ディレクトリパス) -> Result<絶対ファイルパス, 日本語の検査の依頼Error> {
        self.結果.try_to絶対ファイルパス(ルート)
    }
}
