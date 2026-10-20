//! 日本語の検査の依頼の引数: `cargo xtask gemini-japanese-check` の起動引数を読んだ値。位置で渡す2つ(対象のファイル・結果の JSON)と、名前に続けて渡す3つ(命名チェック員の報告・モデル・応答を待つ秒数)を持つ。
//!
//! ファイルの引数は、絶対パスならそのまま、相対パスならリポジトリのルートからのパスとして読む(`ファイルの表記`)。

use blitz_file::絶対ディレクトリパス;

use super::geminiのモデルdef::Geminiのモデル;
use super::ファイルの表記def::ファイルの表記;
use super::依頼の失敗def::日本語の検査の依頼Error;
use super::応答を待つ秒数def::応答を待つ秒数;
use super::検査で読み書きするファイルdef::検査で読み書きするファイル;

/// 命名チェック員の報告のファイルを渡す引数の名前。
pub(crate) const 報告を指定する引数: &str = "--naming-report";
/// モデルを渡す引数の名前。
pub(crate) const モデルを指定する引数: &str = "--model";
/// 応答を待つ秒数を渡す引数の名前。
pub(crate) const 秒数を指定する引数: &str = "--timeout";

/// 読んだ起動引数。ファイルはまだ書かれたままの表記である。
pub(crate) struct 日本語の検査の依頼の引数 {
    対象: ファイルの表記,
    結果: ファイルの表記,
    命名チェック員の報告: Option<ファイルの表記>,
    モデル: Geminiのモデル,
    待つ秒数: 応答を待つ秒数,
}

impl 日本語の検査の依頼の引数 {
    /// 起動引数を読む。位置で渡す引数がちょうど2つでないか、名前の後ろに値が無いか、知らない名前があれば、読めない理由を返す。
    pub(crate) fn try_parse起動引数(引数一覧: &[String]) -> Result<Self, 日本語の検査の依頼Error> {
        let 読めない = |理由: String| 日本語の検査の依頼Error::引数を読めない { 理由 };
        let mut 位置の引数一覧: Vec<String> = Vec::new();
        let mut 命名チェック員の報告 = None;
        let mut モデル = Geminiのモデル::default();
        let mut 待つ秒数 = 応答を待つ秒数::default();
        let mut 残り = 引数一覧.iter();
        while let Some(引数) = 残り.next() {
            if !引数.starts_with("--") {
                位置の引数一覧.push(引数.clone());
                continue;
            }
            let 値 = 残り.next().ok_or_else(|| 読めない(format!("{引数} の次に値が無い")))?;
            match 引数.as_str() {
                報告を指定する引数 => 命名チェック員の報告 = Some(ファイルの表記::new(値.clone())),
                モデルを指定する引数 => モデル = Geminiのモデル::new(値.clone()),
                秒数を指定する引数 => 待つ秒数 = 応答を待つ秒数::parse表記(値).ok_or_else(|| 読めない(format!("{引数} の値 {値} が1以上の整数でない")))?,
                _ => return Err(読めない(format!("知らない引数 {引数} がある"))),
            }
        }
        let [対象, 結果] = <[String; 2]>::try_from(位置の引数一覧).map_err(|一覧| 読めない(format!("位置で渡す引数(対象のファイルと結果のjson)は2つだが、{}つ渡された", 一覧.len())))?;
        Ok(Self {
            対象: ファイルの表記::new(対象),
            結果: ファイルの表記::new(結果),
            命名チェック員の報告,
            モデル,
            待つ秒数,
        })
    }

    /// 3つのファイルの引数を絶対パスへ直した組。
    pub(crate) fn try_to読み書きするファイル(&self, ルート: &絶対ディレクトリパス) -> Result<検査で読み書きするファイル, 日本語の検査の依頼Error> {
        let 報告 = self.命名チェック員の報告.as_ref().map(|表記| 表記.try_to絶対ファイルパス(ルート)).transpose()?;
        Ok(検査で読み書きするファイル::from対象と結果と報告(
            self.対象.try_to絶対ファイルパス(ルート)?,
            self.結果.try_to絶対ファイルパス(ルート)?,
            報告,
        ))
    }

    /// Gemini に使わせるモデル。
    pub(crate) fn モデル(&self) -> &Geminiのモデル {
        &self.モデル
    }

    /// Gemini の応答を待つ秒数。
    pub(crate) fn 待つ秒数(&self) -> 応答を待つ秒数 {
        self.待つ秒数
    }
}
