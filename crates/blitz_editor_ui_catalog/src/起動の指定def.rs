//! 起動の指定: カタログを人が見るために開く起動か、今の1画面をデザインごとに読み戻して出力フォルダーへ書き出す起動かの区別と、起動の引数からの読み取り。
//! 引数の語を英字にするのは、`cargo xtask ui-catalog` が渡す外部との約束だからである。引数が無ければ、人が見るふだんの起動である。
//! 書き出しの語の直後には、出力フォルダーを1つだけ渡す。カタログはリポジトリの中の場所を導かないため、起動する側が決める。
//! 参照: `_doc/設計/カタログの書き出しと測る条件と並びの実装の設計.md` の3.1。

#[path = "起動の指定def/起動の指定のparseerrordef.rs"]
mod 起動の指定のparseerrordef;

use blitz_design::{MValueObject, M不変Data};
use blitz_file::{ルートの生成Error, 絶対ディレクトリパス};

pub(crate) use self::起動の指定のparseerrordef::起動の指定のparseError;

/// 書き出しを選ぶ引数の語。続けて出力フォルダーを1つだけ渡す。
const 書き出しの語: &str = "--export";

/// 起動の指定とは、カタログを人が見るために開くふだんの起動か、今の1画面をデザインごとに読み戻して、指定した出力フォルダーへ書き出して閉じる起動かの区別のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 起動の指定 {
    /// 人が見るために開き、ウインドウが閉じられるまで待つ。
    ふだん,
    /// 出力フォルダーを空にして、デザインごとに今の1画面を書き出し、書き終えたら自分で閉じる。
    書き出す(絶対ディレクトリパス),
}

impl M不変Data for 起動の指定 {}
impl MValueObject for 起動の指定 {}

impl 起動の指定 {
    /// 実行ファイルの名前を除いた起動の引数を読む。引数が無ければふだんの起動であり、書き出しの語の後には出力フォルダーをちょうど1つ求める。
    pub(crate) fn try_parse起動の引数(引数: impl IntoIterator<Item = String>) -> Result<Self, 起動の指定のparseError> {
        let mut 引数 = 引数.into_iter();
        let Some(語) = 引数.next() else {
            return Ok(Self::ふだん);
        };
        let 指定 = match 語.as_str() {
            書き出しの語 => Self::書き出す(try_parse出力フォルダーの引数(引数.next())?),
            _ => return Err(起動の指定のparseError::知らない語(語)),
        };
        match 引数.next() {
            None => Ok(指定),
            Some(余った語) => Err(起動の指定のparseError::余った語(余った語)),
        }
    }
}

// 書き出しの語の次の語を出力フォルダーとして読む。語が無いか空ならフォルダーが無く、絶対パスへ直せなければその理由で拒む。
fn try_parse出力フォルダーの引数(語: Option<String>) -> Result<絶対ディレクトリパス, 起動の指定のparseError> {
    match 語.map(絶対ディレクトリパス::try_from起動引数) {
        None | Some(Err(ルートの生成Error::空である)) => Err(起動の指定のparseError::出力フォルダーが無い),
        Some(Err(理由)) => Err(起動の指定のparseError::出力フォルダーを作れない(理由)),
        Some(Ok(フォルダー)) => Ok(フォルダー),
    }
}
