//! @explain @coupled @see 留めたインスペクターMap: 開いている留めたインスペクターの番号ごとに、留める物(ファイルの中の物)と名乗り(種類と名前)を持つ。
//! どのパネルがどの物を留めているかの持ち主はエディターを組み立てる層(`blitz_editor`)のパネルの持ち主であり、この型はその値の形と、番号から物を検索する方法を決める。エディター基盤の画面(`blitz_editor_view`)は、描画中に借りた Map を読み、留めたインスペクターの中身とタブの題名を組む。
//! 物の識別子の型は道具が決めるため、型引数で受ける。値は書き換えず、足した・外した・名乗りを替えた新しい値を返す。
//! 参照: `_doc/設計/ミュシャ風の部品とお知らせと留めたインスペクターの実装の設計.md` の判断 I1。

#[path = "留めたインスペクターmap/留めたインスペクターの名乗りdef.rs"]
mod 留めたインスペクターの名乗りdef;
#[path = "留めたインスペクターmap/留めたインスペクターの題名の貸し手def.rs"]
mod 留めたインスペクターの題名の貸し手def;

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use crate::{ファイルの中の物, 留めたインスペクターの番号};
pub use 留めたインスペクターの名乗りdef::留めたインスペクターの名乗り;
pub use 留めたインスペクターの題名の貸し手def::{留めたインスペクターの題名の貸し手, 留めたインスペクターの題名を返さない貸し手};

// @explain 留めた1枚が留める物と名乗り。
#[derive(Debug, Clone, PartialEq)]
struct 留めた物<物の識別子> {
    対象: ファイルの中の物<物の識別子>,
    名乗り: 留めたインスペクターの名乗り,
}

/// @explain 留めたインスペクターMapとは、開いている留めたインスペクターの番号ごとの、留める物と名乗りの組の表のことである。型引数は物の識別子である。
#[derive(Debug, Clone, PartialEq)]
pub struct 留めたインスペクターMap<物の識別子> {
    留めた物map: BTreeMap<留めたインスペクターの番号, 留めた物<物の識別子>>,
}

impl<物の識別子: M不変Data> M不変Data for 留めたインスペクターMap<物の識別子> {}
impl<物の識別子: MValueObject> MValueObject for 留めたインスペクターMap<物の識別子> {}

impl<物の識別子> Default for 留めたインスペクターMap<物の識別子> {
    fn default() -> Self {
        Self { 留めた物map: BTreeMap::new() }
    }
}

impl<物の識別子> 留めたインスペクターMap<物の識別子> {
    /// @explain 番号の留めたインスペクターが留める物。開いていない番号には無い。
    pub fn find対象(&self, 番号: 留めたインスペクターの番号) -> Option<&ファイルの中の物<物の識別子>> {
        self.留めた物map.get(&番号).map(|留めた| &留めた.対象)
    }

    /// @explain 番号の留めたインスペクターの名乗り。開いていない番号には無い。
    pub fn find名乗り(&self, 番号: 留めたインスペクターの番号) -> Option<&留めたインスペクターの名乗り> {
        self.留めた物map.get(&番号).map(|留めた| &留めた.名乗り)
    }

    /// @explain 開いている留めたインスペクターの番号。番号の順に並べる。
    pub fn 番号list(&self) -> Vec<留めたインスペクターの番号> {
        self.留めた物map.keys().copied().collect()
    }

    /// @explain 開いている留めたインスペクターを、番号と留める物と名乗りの組で、番号の順に返す。
    pub fn iter留めた物(&self) -> impl Iterator<Item = (留めたインスペクターの番号, &ファイルの中の物<物の識別子>, &留めたインスペクターの名乗り)> {
        self.留めた物map.iter().map(|(番号, 留めた)| (*番号, &留めた.対象, &留めた.名乗り))
    }

    /// @explain 使っている番号のどれとも重ならない、いちばん小さい番号。
    pub fn find空いた番号(&self) -> 留めたインスペクターの番号 {
        留めたインスペクターの番号::find最初の空いた番号(&self.番号list())
    }

    /// @explain 番号の留めたインスペクターを外した値。開いていない番号なら同じ値。
    #[must_use]
    pub fn with外した(&self, 番号: 留めたインスペクターの番号) -> Self
    where
        物の識別子: Clone,
    {
        let mut 留めた物map = self.留めた物map.clone();
        留めた物map.remove(&番号);
        Self { 留めた物map }
    }

    /// @explain 番号の留めたインスペクターを足した値(その番号が開いていれば置き換える)。
    #[must_use]
    pub fn with足した(&self, 番号: 留めたインスペクターの番号, 対象: ファイルの中の物<物の識別子>, 名乗り: 留めたインスペクターの名乗り) -> Self
    where
        物の識別子: Clone,
    {
        let mut 留めた物map = self.留めた物map.clone();
        留めた物map.insert(番号, 留めた物 { 対象, 名乗り });
        Self { 留めた物map }
    }

    /// @explain 番号の留めたインスペクターの名乗りを替えた値。開いていない番号なら同じ値。
    #[must_use]
    pub fn with名乗りを替えた(&self, 番号: 留めたインスペクターの番号, 名乗り: 留めたインスペクターの名乗り) -> Self
    where
        物の識別子: Clone,
    {
        let mut 留めた物map = self.留めた物map.clone();
        if let Some(留めた) = 留めた物map.get_mut(&番号) {
            留めた.名乗り = 名乗り;
        }
        Self { 留めた物map }
    }
}

impl<物の識別子: PartialEq> 留めたインスペクターMap<物の識別子> {
    /// @purpose 同じ物を留めている留めたインスペクターの番号。同じ物を留めたインスペクターは1枚だけにするため、あれば1つである。
    pub fn find同じ物の番号(&self, 対象: &ファイルの中の物<物の識別子>) -> Option<留めたインスペクターの番号> {
        self.留めた物map.iter().find(|(_, 留めた)| &留めた.対象 == 対象).map(|(番号, _)| *番号)
    }
}
