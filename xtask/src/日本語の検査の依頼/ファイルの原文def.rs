//! ファイルの原文: 照らし合わせのために読んだファイルの中身。Gemini が書いた表記がどの行に書かれているかと、名前がある行の前後に書かれているかを答える。
//!
//! 行は `\n` で区切って数える。`\r\n` で終わる行も同じ番号になる(`str::lines` も `\r` を行の中身から外す)。
//! 表記が改行を含むときは、表記が書き始められている行をその表記の行とする。

use blitz_file::絶対ファイルパス;

use super::依頼の失敗def::日本語の検査の依頼Error;
use super::行番号def::行番号;

/// 宣言を確かめるときに見る、宣言の場所の行の前後の行数。
const 宣言を確かめる前後の行数: usize = 2;

/// 読んだファイルの中身。
pub(crate) struct ファイルの原文(String);

impl ファイルの原文 {
    /// 読んだ中身をそのまま持つ。
    pub(crate) fn new(本文: String) -> Self {
        Self(本文)
    }

    /// ファイルを読んで、その中身を持つ。
    pub(crate) fn try_読む(ファイル: &絶対ファイルパス) -> Result<Self, 日本語の検査の依頼Error> {
        ファイル.try_文字列として読む().map(Self::new).map_err(|誤り| 日本語の検査の依頼Error::ファイルを読めない { パス: ファイル.to_string(), 誤り })
    }

    /// 読んだ中身。
    pub(crate) fn 本文(&self) -> &str {
        &self.0
    }

    /// 表記が書き始められている行を、原文の順に重ねずに並べる。空の表記はどこにも書かれていないものとする。
    fn 表記が始まる行一覧(&self, 表記: &str) -> Vec<行番号> {
        let mut 行一覧: Vec<行番号> = Vec::new();
        if 表記.is_empty() {
            return 行一覧;
        }
        let mut 数え終えた位置 = 0;
        let mut 行の添字 = 0;
        for (位置, _) in self.0.match_indices(表記) {
            行の添字 += self.0[数え終えた位置..位置].matches('\n').count();
            数え終えた位置 = 位置;
            let 行 = 行番号::from添字(行の添字);
            if 行一覧.last() != Some(&行) {
                行一覧.push(行);
            }
        }
        行一覧
    }

    /// 表記が書かれている行のうち、書かれていると言われた行に最も近い行。言われた行に書かれていればその行であり、近さが同じなら前の行を選ぶ。
    /// 言われた行が無ければ最初に書かれている行を返す。どこにも書かれていなければ無し。
    pub(crate) fn find表記に最も近い行(&self, 表記: &str, 言われた行: Option<行番号>) -> Option<行番号> {
        let 行一覧 = self.表記が始まる行一覧(表記);
        match 言われた行 {
            Some(言われた行) => 行一覧.into_iter().min_by_key(|行| 行.calc距離(言われた行)),
            None => 行一覧.first().copied(),
        }
    }

    /// 行の前後2行(その行を含む5行)のどれかに名前が書かれているか。空の名前はどこにも書かれていないものとする。
    pub(crate) fn 前後2行に書かれているか(&self, 行: 行番号, 名前: &str) -> bool {
        if 名前.is_empty() {
            return false;
        }
        let 範囲 = 行.前後の添字の範囲(宣言を確かめる前後の行数);
        self.0.lines().enumerate().filter(|(添字, _)| 範囲.contains(添字)).any(|(_, 行の中身)| 行の中身.contains(名前))
    }
}
