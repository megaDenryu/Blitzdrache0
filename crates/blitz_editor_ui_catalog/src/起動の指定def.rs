//! @coupled @explain @purpose @see 起動の指定: カタログを人が見るために開く起動か、今の1画面をデザインごとに読み戻して出力フォルダーへ書き出す起動かの区別と、起動の引数からの読み取り。
//! 引数を英字にするのは、`cargo xtask ui-catalog` が渡す外部との約束だからである。引数が無ければ、人が見る起動である。
//! 書き出しの引数の直後には、出力フォルダーを1つだけ渡す。カタログはリポジトリの中の場所を導かないため、起動する側が決める。
//! 起動の指定は引数から読んだ値であり、受け手が描くたびに従う `受け手の描き方` は、この値から作る作業の状態である(書き出しなら、書き出しの段階を持つ)。
//! 参照: `_doc/設計/カタログの書き出しと測る条件と並びの実装の設計.md` の3.1。

#[path = "起動の指定def/起動の指定のparse_error.rs"]
mod 起動の指定のparse_error;

use blitz_design::{MValueObject, M不変Data};
use blitz_file::{ルートの生成Error, 絶対ディレクトリパス};

pub(crate) use self::起動の指定のparse_error::起動の指定のparseError;

/// @explain 書き出しを選ぶ引数。続けて出力フォルダーを1つだけ渡す。
const 書き出しの引数: &str = "--export";

/// @explain 起動の指定とは、カタログを人が見るために開く起動か、今の1画面をデザインごとに読み戻して、指定した出力フォルダーへ書き出して閉じる起動かの区別のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 起動の指定 {
    /// @explain 人が見るために開き、ウインドウが閉じられるまで待つ。
    人が見る,
    /// @explain 出力フォルダーを空にして、デザインごとに今の1画面を書き出し、書き終えたら自分で閉じる。
    書き出す(絶対ディレクトリパス),
}

impl M不変Data for 起動の指定 {}
impl MValueObject for 起動の指定 {}

impl 起動の指定 {
    /// @explain @contract 実行ファイルの名前を除いた起動の引数を読む。引数が無ければ人が見る起動であり、書き出しの引数の後には出力フォルダーをちょうど1つ求める。
    pub(crate) fn try_parse起動の引数(引数list: impl IntoIterator<Item = String>) -> Result<Self, 起動の指定のparseError> {
        let mut 引数list = 引数list.into_iter();
        let Some(最初の引数) = 引数list.next() else {
            return Ok(Self::人が見る);
        };
        let 指定 = match 最初の引数.as_str() {
            書き出しの引数 => Self::書き出す(try_parse出力フォルダーの引数(引数list.next())?),
            _ => return Err(起動の指定のparseError::受け付けない引数(最初の引数)),
        };
        match 引数list.next() {
            None => Ok(指定),
            Some(余った引数) => Err(起動の指定のparseError::余った引数(余った引数)),
        }
    }
}

// @explain 書き出しの引数の次の引数を出力フォルダーとして読む。引数が無いか空なら出力フォルダー未指定のエラーとし、絶対パスへ直せなければその理由をエラーとして返す。
fn try_parse出力フォルダーの引数(引数: Option<String>) -> Result<絶対ディレクトリパス, 起動の指定のparseError> {
    match 引数.map(絶対ディレクトリパス::try_from起動引数) {
        None | Some(Err(ルートの生成Error::空である)) => Err(起動の指定のparseError::出力フォルダーが無い),
        Some(Err(理由)) => Err(起動の指定のparseError::出力フォルダーを絶対パスにできない(理由)),
        Some(Ok(フォルダー)) => Ok(フォルダー),
    }
}
