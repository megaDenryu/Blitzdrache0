//! @explain @contract @see 配置情報の一覧のパネル: 層6が渡した世界の配置情報の一覧の行のListと、利用者が入れた絞り込みと、絞り込んだ後に残る行の添字のListを持ち、一覧のパネルへ置く木(絞り込みの欄と、種類ごとの見出しと行)を組む。
//! 行のListは種類ごとに名前の順に並んでおり(`配置情報の一覧の行List`)、このパネルは並べ直さない。見出しは、絞り込みの後に残った行の種類が替わる位置に出す。
//! 絞り込みの判定は、行のListか絞り込みを替えたときに1回だけ行い、残る行の添字のListとして持つ。描画のたびには全部の行を判定しない。
//! 選んでいる行の強調は、行のListを作り直さずに、木を組むときに受けた今の選択から決める。行を押すと、その物を選び直す変更を通知する。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「一覧のパネル」。

use std::sync::Arc;

use blitz_chunk_editing_core::{共有される配置情報の一覧の行List, 選んでいる配置情報, 配置情報の一覧の行List};
use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{ノード, 一行テキスト入力, 子, 縦積み};

use super::{一覧に出すもの, 共有される残る行の添字List, 押した一覧の行, 配置情報のパネルの変更, 配置情報の一覧の絞り込み};
use crate::チャンク編集のパネルの変更;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct 配置情報の一覧のパネル {
    行list: Option<Arc<共有される配置情報の一覧の行List>>, // 層6が、ファイルが変わったときに作り直して渡す。複製のたびに行のListを写さないよう共有する。まだ渡していないか、ファイルを開き直した直後は無い
    絞り込み: 配置情報の一覧の絞り込み,
    残る行の添字: Arc<共有される残る行の添字List>, // 行のListのうち、名前が絞り込みの文字列を含む行の添字。行のListか絞り込みを替えたときだけ求め直す
}

impl M不変Data for 配置情報の一覧のパネル {}
impl MValueObject for 配置情報の一覧のパネル {}

impl 配置情報の一覧のパネル {
    /// @explain 世界の配置情報の一覧の行のList。層6がまだ渡していなければ無い。
    pub fn 行list(&self) -> Option<&配置情報の一覧の行List> {
        self.行list.as_deref().map(共有される配置情報の一覧の行List::行list)
    }

    /// @explain 行のListを、層6が作り直したListへ替えた値。絞り込みは残し、残る行を求め直す。
    #[must_use]
    pub fn with行list(&self, 行list: Arc<共有される配置情報の一覧の行List>) -> Self {
        Self::from行listと絞り込み(Some(行list), self.絞り込み.clone())
    }

    /// @explain 絞り込みを、利用者が入れた文字列へ替えた値。残る行を求め直す。
    #[must_use]
    pub fn with絞り込み(&self, 絞り込み: 配置情報の一覧の絞り込み) -> Self {
        Self::from行listと絞り込み(self.行list.clone(), 絞り込み)
    }

    /// @explain ファイルを新しく作ったか開いた直後の値。行のListは次に層6が渡すまで無くし、絞り込みは直前の値のまま残す。
    #[must_use]
    pub fn ファイルを開いた後の値(&self) -> Self {
        Self::from行listと絞り込み(None, self.絞り込み.clone())
    }

    /// @explain 一覧に上から並べるもの。名前が絞り込みを含む行だけを残し、残った行の種類が替わる位置に種類の見出しを置く。選んでいる物の行には印を付ける。
    pub fn calc一覧に出すもの(&self, 選んでいる: Option<&選んでいる配置情報>) -> Vec<一覧に出すもの<'_>> {
        let Some(共有の行list) = &self.行list else {
            return Vec::new();
        };
        let mut 出すものlist = Vec::new();
        let mut 前の種類 = None;
        for (添字, 行) in self.残る行の添字.添字list().iter().filter_map(|添字| 共有の行list.行list().行list().get(*添字).map(|行| (*添字, 行))) {
            if 前の種類 != Some(行.種類の表示名()) {
                出すものlist.push(一覧に出すもの::見出し(行.種類の表示名()));
                前の種類 = Some(行.種類の表示名());
            }
            出すものlist.push(一覧に出すもの::行 {
                行,
                押したとき: 押した一覧の行::new(Arc::clone(共有の行list), 添字),
                選んでいるか: 選んでいる == Some(行.対象()),
            });
        }
        出すものlist
    }

    /// @explain 一覧のパネルへ置く木。先頭に絞り込みの欄(打つたびに絞り込む)を置き、その下へ見出しと行を並べる。行は選んでいる間は面が強調され、押すとその物を選ぶ。
    pub fn 木を組む(&self, 選んでいる: Option<&選んでいる配置情報>) -> ノード<チャンク編集のパネルの変更> {
        let 絞り込みを打った = |文字列| チャンク編集のパネルの変更::配置情報(配置情報のパネルの変更::絞り込みの入力(配置情報の一覧の絞り込み::new(文字列)));
        let mut 中身 = 子![一行テキスト入力(self.絞り込み.表記(), 絞り込みを打った).案内文("名前で絞り込む").幅いっぱい()];
        中身.extend(self.calc一覧に出すもの(選んでいる).into_iter().map(一覧に出すもの::into部品));
        縦積み(中身).into()
    }

    // @explain 行のListと絞り込みから、残る行の添字を求めた値。
    fn from行listと絞り込み(行list: Option<Arc<共有される配置情報の一覧の行List>>, 絞り込み: 配置情報の一覧の絞り込み) -> Self {
        let 添字list = 行list.as_deref().map_or_else(Vec::new, |共有の行list| {
            共有の行list
                .行list()
                .行list()
                .iter()
                .enumerate()
                .filter(|(_, 行)| 絞り込み.名前が絞り込みの文字列を含むか(行.画面に出す名前()))
                .map(|(添字, _)| 添字)
                .collect()
        });
        let 残る行の添字 = Arc::new(共有される残る行の添字List::new(添字list));
        Self { 行list, 絞り込み, 残る行の添字 }
    }
}
