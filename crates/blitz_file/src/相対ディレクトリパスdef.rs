//! @explain @contract @purpose 相対ディレクトリパス: あるルートからの相対のディレクトリを、ディレクトリ名の並びで表す値。根(空の並び)から子を1つずつ足してしか作れない。
//!
//! ディレクトリ名の並びで持つのは、区切り文字を含む文字列を連結してパスを作る経路を型の上で持たないためである。
//! 子のファイルとファイルの雛形を作るメソッドだけを持ち、相対ファイルパスへ子を足すメソッドは相対ファイルパスの側に無い(ファイルの下に何かを付ける誤りを型で止める)。
//! 基準の絶対ディレクトリパスから、その下の絶対ディレクトリパスまでの相対を求める関連関数もこの型が持つ。基準と対象の2つの絶対パスを対等に扱い、結果がこの型であるためである。使うのは、中身を並べて得たディレクトリを、人と台帳が読むルートからの相対の表記へ写す1か所である。

use std::fmt;
use std::path::Component;

use super::ディレクトリ名def::ディレクトリ名;
use super::ファイル名def::ファイル名;
use super::ファイル名の雛形def::ファイル名の雛形;
use super::基準の下の成分;
use super::相対パスの計算error::相対パスの計算Error;
use super::相対ファイルパスdef::相対ファイルパス;
use super::相対ファイルパスの雛形def::相対ファイルパスの雛形;
use super::絶対ディレクトリパスdef::絶対ディレクトリパス;

/// @explain ルートからの相対のディレクトリ。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct 相対ディレクトリパス(Vec<ディレクトリ名>);

impl 相対ディレクトリパス {
    /// @explain ルートそのもの(子を1つも持たない相対ディレクトリパス)。
    pub fn 根() -> Self {
        Self(Vec::new())
    }

    #[must_use]
    pub fn ディレクトリ(mut self, 名前: ディレクトリ名) -> Self {
        self.0.push(名前);
        self
    }

    /// @explain このディレクトリの直下のファイル。
    pub fn ファイル(self, 名前: ファイル名) -> 相対ファイルパス {
        相対ファイルパス::fromディレクトリと名前(self, 名前)
    }

    /// @explain このディレクトリの直下に、鍵を入れて名前を決めるファイル。
    pub fn ファイルの雛形(self, 雛形: ファイル名の雛形) -> 相対ファイルパスの雛形 {
        相対ファイルパスの雛形::fromディレクトリと雛形(self, 雛形)
    }

    /// @explain @contract 基準のディレクトリから、その下にある対象のディレクトリまでの相対ディレクトリパス。2つが同じなら根である。対象が基準の下に無いか、途中の名前がディレクトリ名の規則を破るか、UTF-8 で表せないなら無い。理由が要る呼び手は `try_calc基準からディレクトリへの相対` を使う。
    pub fn calc基準からディレクトリへの相対(基準: &絶対ディレクトリパス, 対象: &絶対ディレクトリパス) -> Option<Self> {
        Self::try_calc基準からディレクトリへの相対(基準, 対象).ok()
    }

    /// @explain @external `calc基準からディレクトリへの相対` と同じ計算で、作れなかったときは理由を返す。対象が基準の下にあるかは、Windows では大文字と小文字の違いと長いパスの接頭辞(`\?\`)の有無の違いを同じ場所として扱って決める。
    pub fn try_calc基準からディレクトリへの相対(基準: &絶対ディレクトリパス, 対象: &絶対ディレクトリパス) -> Result<Self, 相対パスの計算Error> {
        let 残りの成分 = 基準の下の成分::find残りの成分(基準.外部の道具へ渡すパス(), 対象.外部の道具へ渡すパス()).ok_or(相対パスの計算Error::基準の下に無い)?;
        let mut ディレクトリ = Self::根();
        for 成分 in 残りの成分 {
            let Component::Normal(名前) = 成分 else {
                return Err(相対パスの計算Error::親へ出る成分を含む);
            };
            let 文字列 = 名前.to_str().ok_or(相対パスの計算Error::UTF8でない名前を含む)?;
            ディレクトリ = ディレクトリ.ディレクトリ(ディレクトリ名::try_new(文字列.to_string()).map_err(相対パスの計算Error::名前の規則を破る)?);
        }
        Ok(ディレクトリ)
    }

    /// @explain 親のディレクトリ。根なら無い。
    pub fn 親(&self) -> Option<Self> {
        let (_, 親の名前list) = self.0.split_last()?;
        Some(Self(親の名前list.to_vec()))
    }

    /// @explain 最後のディレクトリの名前。根なら無い。
    pub fn 最後の名前(&self) -> Option<&ディレクトリ名> {
        self.0.last()
    }

    /// @explain このディレクトリが祖先のディレクトリと同じか、その下にあるか。
    pub fn 下にあるか(&self, 祖先: &Self) -> bool {
        self.0.starts_with(&祖先.0)
    }

    /// @explain @purpose 頭の元の頭を新しい頭へ置き換えたディレクトリ。元の頭の下に無ければ無い。フォルダーを動かしたとき、中のファイルの動いた先を求める。
    pub fn find頭を置き換えたもの(&self, 元の頭: &Self, 新しい頭: &Self) -> Option<Self> {
        let 残り = self.0.strip_prefix(元の頭.0.as_slice())?;
        Some(Self(新しい頭.0.iter().chain(残り).cloned().collect()))
    }

    pub(crate) fn ディレクトリ名list(&self) -> &[ディレクトリ名] {
        &self.0
    }
}

impl fmt::Display for 相対ディレクトリパス {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        for 名前 in &self.0 {
            write!(フォーマッタ, "{名前}/")?;
        }
        Ok(())
    }
}
