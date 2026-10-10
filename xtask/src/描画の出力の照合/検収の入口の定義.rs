//! 検収の入口: 描画の出力の照合が子プロセスとして走らせる `cargo xtask` のコマンド1本。
//!
//! 並びの11本は、ネイティブ版エディターの作業(PR #206)が描画の結果を変えていないことを確かめるのに走らせた入口と同じである。
//! その作業はリポジトリの外のスクリプトでこの11本を順に走らせ、出力のハッシュを変更の前と照合した。
//! 並びを変えると、変える前に書き出した基準と照合できなくなる。照合は基準に無い入口を違反にするためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断13」の検証の(2)

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 検収の入口(&'static str);

impl 検収の入口 {
    pub(super) const 全部: [Self; 11] = [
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

    // 基準の表のファイルに書かれた名前から入口を探す。並びに無い名前は無いことを返し、読む側が書式の破れにする。
    pub(super) fn find名前(名前: &str) -> Option<Self> {
        Self::全部.into_iter().find(|入口| 入口.0 == 名前)
    }

    // 子プロセスへ渡すコマンド名と、ログのファイル名の一部。
    pub(super) fn コマンド名(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for 検収の入口 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::検収の入口;

    #[test]
    fn 全部の入口がコマンドの一覧に在る() {
        let 一覧: BTreeSet<&str> = crate::command_ui::command_catalog::全件().iter().map(|項目| 項目.ascii名()).collect();
        for 入口 in 検収の入口::全部 {
            assert!(一覧.contains(入口.コマンド名()), "{入口}がcargo xtaskのコマンドの一覧に無い");
        }
    }

    #[test]
    fn 同じ入口を2度並べない() {
        let 名前の集合: BTreeSet<&str> = 検収の入口::全部.into_iter().map(検収の入口::コマンド名).collect();
        assert_eq!(名前の集合.len(), 検収の入口::全部.len());
    }
}
