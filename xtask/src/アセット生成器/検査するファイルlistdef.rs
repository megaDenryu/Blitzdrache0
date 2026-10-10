//! 検査するファイルList: glTFの入力契約を検査させるファイルの並び。
//!
//! 1件以上あることを構築の口で課すのは、空の一覧で検査器を起こすと何も検査せずに成功が返るためである。
//! 引数の並びを組む段でこれを見ていたときは、空で起こす形が型としては成立していた。ここで課せば構築できない。

use std::path::Path;

use blitz_file::絶対ファイルパス;

use super::error::生成器の起動Error;

/// 注意: 1件以上を持つことがこの型の不変条件である。構築の口は下の1つだけである。
#[repr(transparent)]
pub struct 検査するファイルList(Vec<絶対ファイルパス>);

impl 検査するファイルList {
    /// コマンド行で受け取った語の並びから作る。1件も無い並びと、ファイルを指さない語は型付きエラーで返す。
    pub fn try_fromコマンド行の語(語一覧: &[String]) -> Result<Self, 生成器の起動Error> {
        if 語一覧.is_empty() {
            return Err(生成器の起動Error::検査するファイルが1つも無い);
        }
        let ファイル一覧 = 語一覧
            .iter()
            .map(|語| 絶対ファイルパス::try_from起動引数(語).map_err(|理由| 生成器の起動Error::起動引数がファイルを指さない { 語: 語.clone(), 理由 }))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self(ファイル一覧))
    }

    /// 生成器のプロセスへ引数として渡すパスの並び。
    pub(super) fn 一覧(&self) -> impl Iterator<Item = &Path> {
        self.0.iter().map(絶対ファイルパス::外部の道具へ渡すパス)
    }
}
