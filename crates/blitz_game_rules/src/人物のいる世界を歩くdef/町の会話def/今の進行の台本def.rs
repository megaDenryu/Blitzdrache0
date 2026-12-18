//! @explain @purpose @see 今の進行の台本: 台本と、台本の進行の定義の中にある今の時点の組。時点で場面を判定し、時点を動かし、動かして場面が変わる人物を挙げる。
//! 台本と時点を1つの値にするのは、時点が台本の進行の定義の番号であり、別の台本の時点は意味を持たないためである。台本を差し替えるときは、時点を名前で探し直して一緒に替える。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「判断5」

use blitz_design::{MModelState, M不変Data};
use blitz_person::{人物の識別子, 台本, 番号付きの台本の場面};
use blitz_progress::{名前のある時点, 時間帯の名前, 章の名前, 進行の動きCommands, 進行の時点, 進行の時点の特定Error};
use blitz_rpg_conversation::会話の場面の判定;

/// @explain @contract 今の進行の台本とは、台本と、台本の進行の定義の中にある今の時点の組のことである。
/// 時点は、章か時間帯が0件の台本では無い。時点が無い間は、どの人物にも当たる場面が無い。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 今の進行の台本 {
    台本: 台本,
    今の時点: Option<進行の時点>,
}

impl M不変Data for 今の進行の台本 {}
impl MModelState for 今の進行の台本 {}

impl 今の進行の台本 {
    /// @explain 台本から作る。時点は最初の章と最初の時間帯である。
    pub(super) fn from台本(台本: 台本) -> Self {
        let 今の時点 = 最初の時点(&台本);
        Self { 台本, 今の時点 }
    }

    /// @explain 台本を差し替えた値。今の時点を名前で探し直し、新しい進行の定義に同じ名前の章と時間帯があればその時点に、無ければ最初の時点にする。
    #[must_use]
    pub(super) fn with台本を差し替えた(self, 台本: 台本) -> Self {
        let 探し直した時点 = self.今の時点().and_then(|時点| 台本.進行の定義().try_時点を特定する(時点.章(), 時点.時間帯()).ok());
        let 今の時点 = 探し直した時点.or_else(|| 最初の時点(&台本));
        Self { 台本, 今の時点 }
    }

    pub(super) fn 今の時点(&self) -> Option<名前のある時点<'_>> {
        let 今の時点 = self.今の時点?;
        self.台本.進行の定義().iter時点().find(|時点| 時点.時点() == 今の時点)
    }

    pub(super) fn 今の時点の番号(&self) -> Option<進行の時点> {
        self.今の時点
    }

    pub(super) fn try_時点を特定する(&self, 章: &章の名前, 時間帯: &時間帯の名前) -> Result<進行の時点, 進行の時点の特定Error> {
        self.台本.進行の定義().try_時点を特定する(章, 時間帯)
    }

    pub(super) fn calc動かした時点(&self, 動き: &進行の動きCommands) -> Option<進行の時点> {
        self.今の時点.map(|時点| self.台本.進行の定義().calc動かした時点(時点, 動き))
    }

    #[must_use]
    pub(super) fn with今の時点(self, 時点: 進行の時点) -> Self {
        Self { 今の時点: Some(時点), ..self }
    }

    /// @explain @contract 人物の今の場面を判定する。台本に無い人物と、時点が無いときは、当たる場面が無い。
    pub(super) fn 場面を判定する(&self, 人物: &人物の識別子) -> 会話の場面の判定<番号付きの台本の場面<'_>> {
        self.時点の場面を判定する(self.今の時点, 人物)
    }

    /// @explain @contract 今の時点から新しい時点へ変わると、当たる場面が変わる人物。当たる場面が無い状態も1つの結果として比べ、比べるのは台本の場面番号である。
    pub(super) fn iter場面が変わる人物(&self, 新しい時点: 進行の時点) -> impl Iterator<Item = &人物の識別子> {
        self.台本.iter人物の識別子().filter(move |人物| self.find当たった場面番号(self.今の時点, 人物) != self.find当たった場面番号(Some(新しい時点), 人物))
    }

    // @contract 時点が無ければ当たる場面も無い。当たったが話しかけられない場面も、当たった場面として番号を返す。
    fn find当たった場面番号(&self, 時点: Option<進行の時点>, 人物: &人物の識別子) -> Option<usize> {
        self.時点の場面を判定する(時点, 人物).当たった場面().map(番号付きの台本の場面::場面番号)
    }

    // @contract 時点が無ければ当たる場面も無い。
    fn 時点の場面を判定する(&self, 時点: Option<進行の時点>, 人物: &人物の識別子) -> 会話の場面の判定<番号付きの台本の場面<'_>> {
        match 時点 {
            None => 会話の場面の判定::当たる場面が無い,
            Some(時点) => 会話の場面の判定::from場面list(&時点, self.台本.iter番号付きの場面(人物)),
        }
    }
}

// @explain 最初の章と最初の時間帯。章か時間帯が0件の台本では無い。
fn 最初の時点(台本: &台本) -> Option<進行の時点> {
    台本.進行の定義().iter時点().next().map(|時点| 時点.時点())
}
