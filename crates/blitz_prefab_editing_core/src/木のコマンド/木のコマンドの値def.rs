//! 木のコマンドの値: 木のコマンドが持つ値のうち、ゲームオブジェクトの識別子と形の識別子のほかのもの。兄弟の中の添字・作るゲームオブジェクト・付けるコンポーネント・新しい形である。
//! どれも木のコマンドの引数としてだけ使う、互いに関係の深い小さな値なので、1つのファイルに置く。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断6、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2・契約8。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

use crate::{ゲームオブジェクトの名前, ローカル変換, 共有される形, 形の名前};

/// 兄弟の中の添字とは、親の子の列の中の位置(0から数える)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 兄弟の中の添字(usize);

impl M不変Data for 兄弟の中の添字 {}
impl MValueObject for 兄弟の中の添字 {}

impl 兄弟の中の添字 {
    /// 0から数えた添字から作る。
    pub const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// 0から数えた添字。
    pub const fn 添字(&self) -> usize {
        self.0
    }
}

/// 新しい形とは、コマンドが形Mapへ新しく入れる形の、識別子・名前・形の組のことである。識別子は、画面がプレハブの次に発行する形の識別子を読んで入れる。形は画面が作る(箱だけの形なら `形::default()` を包む)。
#[derive(Debug, Clone, PartialEq)]
pub struct 新しい形 {
    識別子: 形の識別子,
    名前: 形の名前,
    形: Arc<共有される形>,
}

impl M不変Data for 新しい形 {}
impl MValueObject for 新しい形 {}

impl 新しい形 {
    /// 識別子と名前と形から作る。
    pub fn from識別子と名前と形(識別子: 形の識別子, 名前: 形の名前, 形: Arc<共有される形>) -> Self {
        Self { 識別子, 名前, 形 }
    }

    /// 形Mapの中の識別子。
    pub fn 識別子(&self) -> 形の識別子 {
        self.識別子
    }

    /// 形の名前。
    pub fn 名前(&self) -> &形の名前 {
        &self.名前
    }

    /// 形。
    pub fn 形(&self) -> &Arc<共有される形> {
        &self.形
    }
}

/// 付けるコンポーネントとは、コマンドがTransform付きゲームオブジェクトに付けるコンポーネントを、形Mapにある形を指す形のコンポーネントか、新しい形を指す形のコンポーネントのどちらかで表したもののことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 付けるコンポーネント {
    /// 形Mapにある形を指す形のコンポーネント。
    形Mapにある形(形の識別子),
    /// 新しい形を形Mapへ入れ、その形を指す形のコンポーネント。
    新しい形(新しい形),
}

impl M不変Data for 付けるコンポーネント {}
impl MValueObject for 付けるコンポーネント {}

/// 作るゲームオブジェクトとは、ゲームオブジェクトを作るコマンドが作る中身のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 作るゲームオブジェクト {
    /// 整理用ゲームオブジェクトを作る。
    整理用 {
        /// 名前。
        名前: ゲームオブジェクトの名前,
    },
    /// Transform付きゲームオブジェクトを、付けるコンポーネントの並びと一緒に作る。
    Transform付き {
        /// 名前。
        名前: ゲームオブジェクトの名前,
        /// 親の空間でのローカル変換。
        ローカル変換: ローカル変換,
        /// 付ける順のコンポーネント。同じ種類を2つ以上含まない。
        コンポーネントlist: Vec<付けるコンポーネント>,
    },
}

impl M不変Data for 作るゲームオブジェクト {}
impl MValueObject for 作るゲームオブジェクト {}
