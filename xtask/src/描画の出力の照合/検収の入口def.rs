//! @coupled @contract @see 検収の入口: 描画の出力の照合が子プロセスとして走らせる `cargo xtask` のコマンド1本。
//!
//! 並びの11本は、ネイティブ版エディターの作業(PR #206)が描画の結果を変えていないことを確かめるのに走らせた入口と同じである。
//! その作業はリポジトリの外のスクリプトでこの11本を順に走らせ、出力のハッシュを変更の前と照合した。
//! 並びを変えると、変える前に書き出した基準と照合できなくなる。照合は基準に無い入口を違反にするためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断13」の検証の(2)

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 検収の入口(&'static str);

impl 検収の入口 {
    pub(crate) const 全部: [Self; 11] = [
        Self("terrain-visual"),
        Self("temporal-visual"),
        Self("sky-time"),
        Self("sky-lut"),
        Self("ibl-step"),
        Self("auto-exposure"),
        Self("temporal-reconstruction"),
        Self("motion-vector"),
        Self("indirect-probe"),
        Self("origin-invariance"),
        Self("smoke"),
    ];

    // @explain 基準の表のファイルに書かれた名前から入口を探す。並びに無い名前は無いことを返し、読む側が書式の破れにする。
    pub(super) fn find名前(名前: &str) -> Option<Self> {
        Self::全部.into_iter().find(|入口| 入口.0 == 名前)
    }

    // @explain 子プロセスへ渡すコマンド名と、ログのファイル名の一部。
    pub(super) fn コマンド名(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for 検収の入口 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}
