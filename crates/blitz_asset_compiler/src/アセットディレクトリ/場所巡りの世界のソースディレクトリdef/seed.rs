//! 場所巡りの世界を焼いた乱数の種の読み書き。種のファイルの名前は書き手も読み手もパスの宣言から引く。

use super::場所巡りの世界のソースディレクトリ;
use crate::アセットの配置Error;
use crate::生成台帳def::マップ生成の乱数の種;

impl 場所巡りの世界のソースディレクトリ {
    pub fn try_write生成に使った乱数の種(&self, 種: マップ生成の乱数の種) -> Result<(), アセットの配置Error> {
        Self::try_書き込む(self.パス.乱数の種(), format!("{}\n", 種.値()).as_bytes())
    }

    /// 生成に使った乱数の種を書いたファイルの中身。
    pub fn try_生成に使った乱数の種を読む(&self) -> Result<マップ生成の乱数の種, アセットの配置Error> {
        let ファイル = self.パス.乱数の種();
        let 文字列 = ファイル.try_read文字列().map_err(|エラー| アセットの配置Error::宣言したファイルを読めなかった {
            ファイル: ファイル.clone(),
            事由: エラー.to_string(),
        })?;
        文字列.trim().parse::<u32>().map(マップ生成の乱数の種::new).map_err(|_| アセットの配置Error::乱数の種が不正 { ファイル: ファイル.clone(), 文字列 })
    }
}
