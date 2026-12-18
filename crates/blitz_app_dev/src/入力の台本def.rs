//! @explain @purpose @coupled @see 入力の台本: 起動引数 `--input-script <台本のファイル>` で渡された台本から作る、描画機会ごとにゲームへ与えるキーの操作の台本。本体の`開発用の入力の台本`を実装する。
//! 台本のファイルは、AI と人がテキストで書けるように、1行に「描画機会の番号 操作 キー」を空白で区切って書く。書き方は定数 `台本の書き方` の1か所にあり、README の「ビルドとツール」の行が同じ書き方を案内する。
//! 台本は終わりを決めない。全部の行を与え終えた後も起動は続き、終わりは `--frames` が決める。
//! 参照: `_doc/計画/実機で確かめること.md` の「AI が通すときは」の文。

#[path = "入力の台本def/キーの名前.rs"]
mod キーの名前;
#[path = "入力の台本def/入力の台本のparse_error.rs"]
mod 入力の台本のparse_error;
#[path = "入力の台本def/台本の描画機会の番号def.rs"]
mod 台本の描画機会の番号def;
#[path = "入力の台本def/台本の行def.rs"]
mod 台本の行def;

pub(crate) use 入力の台本のparse_error::入力の台本のparseError;

use blitz_app::{キーの操作, 開発用の入力の台本};
use blitz_running_world::描画機会の番号;

use 台本の行def::台本の行;

/// @coupled @explain 台本の書き方。解析エラーの文がこの1か所の文を使う。README の `--input-script` の行は、同じ書き方を手で写している。
pub(crate) const 台本の書き方: &str = "1行に「描画機会の番号 操作 キー」を空白で区切って書く。操作は 押す・離す・押して離す のどれか。キーは Enter・Escape・Space・ArrowUp・ArrowDown・ArrowLeft・ArrowRight・ShiftLeft・F4〜F8・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE のどれか。空の行と # で始まる行は読み飛ばす。押して離すを同じ描画機会に与えて1回の押下として届くのは、押下を旗で覚えるキー(Enter・Escape・Space・F4〜F8)だけである。ArrowUp・ArrowDown・ArrowLeft・ArrowRight・ShiftLeft・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE は押している間だけを見るため、押す行と離す行の描画機会を分けて書く。--frames を付けた起動ではカメラの操作が固定姿勢になるため、KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE を与えてもカメラは動かない";

/// @explain 入力の台本とは、台本の行を描画機会の番号の順に並べたものと、どの行まで与えたかの現在位置のことである。
pub(crate) struct 入力の台本 {
    行list: Vec<台本の行>, // 描画機会の番号の順。同じ番号の行はファイルに書いた順
    次に与える行の位置: usize,
}

impl 入力の台本 {
    /// @explain 台本の文字列を行ごとに解析して作る。読めない行が1つでもあれば、行番号とその行を含むエラーを返す。
    pub(crate) fn try_parse文字列(文字列: &str) -> Result<Self, 入力の台本のparseError> {
        let mut 行list = 文字列.lines().enumerate().filter_map(|(位置, 行)| 台本の行::try_parse行(位置 + 1, 行).transpose()).collect::<Result<Vec<_>, _>>()?;
        行list.sort_by_key(台本の行::描画機会);
        Ok(Self { 行list, 次に与える行の位置: 0 })
    }
}

impl 開発用の入力の台本 for 入力の台本 {
    // @explain @contract まだ与えていない行のうち、指定された描画機会以前の行を全部与える。番号を飛ばした起動でも、行を取りこぼさない。
    fn on描画機会の始まり(&mut self, 描画機会の番号: 描画機会の番号) -> Vec<キーの操作> {
        let 与える行の数 = self.行list[self.次に与える行の位置..].iter().take_while(|行| 行.描画機会().この描画機会までに与えるか(描画機会の番号)).count();
        let 与える行 = &self.行list[self.次に与える行の位置..self.次に与える行の位置 + 与える行の数];
        self.次に与える行の位置 += 与える行の数;
        与える行.iter().flat_map(台本の行::toキーの操作list).collect()
    }
}
