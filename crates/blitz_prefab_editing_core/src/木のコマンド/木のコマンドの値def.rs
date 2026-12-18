//! @proof @purpose @see 木のコマンドの値: 木のコマンドが持つ値のうち、ゲームオブジェクトの識別子と形の識別子のほかのもの。兄弟の中の添字・新しいゲームオブジェクトの中身・コンポーネントの指定・新しい形である。
//! どれも木のコマンドの引数としてだけ使う、互いに関係の深い小さな値なので、1つのファイルに置く。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断6、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2・契約8。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの参照の表;
use blitz_model_editing_core::形の識別子;

use crate::{ゲームオブジェクトの名前, コンポーネント, プレハブのインスタンス, ローカル変換, 共有される形, 形の名前};

/// @proof 兄弟の中の添字とは、親の子の列の中の位置(0から数える)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 兄弟の中の添字(usize);

impl M不変Data for 兄弟の中の添字 {}
impl MValueObject for 兄弟の中の添字 {}

impl 兄弟の中の添字 {
    pub const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    pub const fn 添字(&self) -> usize {
        self.0
    }
}

/// @proof @explain 新しい形とは、コマンドが形Mapへ新しく入れる形の、識別子・名前・形の組のことである。識別子は、画面がプレハブの次に発行する形の識別子を読んで入れる。形は画面が作る(箱だけの形なら `形::default()` を包む)。
#[derive(Debug, Clone, PartialEq)]
pub struct 新しい形 {
    識別子: 形の識別子,
    名前: 形の名前,
    形: Arc<共有される形>,
}

impl M不変Data for 新しい形 {}
impl MValueObject for 新しい形 {}

impl 新しい形 {
    pub fn from識別子と名前と形(識別子: 形の識別子, 名前: 形の名前, 形: Arc<共有される形>) -> Self {
        Self { 識別子, 名前, 形 }
    }

    pub fn 識別子(&self) -> 形の識別子 {
        self.識別子
    }

    pub fn 名前(&self) -> &形の名前 {
        &self.名前
    }

    pub fn 形(&self) -> &Arc<共有される形> {
        &self.形
    }
}

/// @proof @explain @contract @see コンポーネントの指定とは、コマンドがTransform付きゲームオブジェクトに付けるコンポーネントを、形を指さないコンポーネントの値か、新しい形を形Mapへ入れてその形を指す形のコンポーネントのどちらかで表したもののことである。コンポーネントの種類を足すときは、`コンポーネント` に選択肢を足すだけで、ここは変えない。ゲームのコンポーネントは、画面が目録の既定値で埋めた欄の表と一緒に、形を指さないコンポーネントとして指定する(契約B2)。
/// 第2段階は形の共有を起こさないので、形Mapにすでにある形を指すコンポーネントは付けられない(契約2)。形を共有して複製する操作と一緒に、後の段階で足す。
#[derive(Debug, Clone, PartialEq)]
pub enum コンポーネントの指定 {
    /// @contract 形を指さないコンポーネントの値。形を指すコンポーネントを指定すると、確認で断る。
    形を指さない(コンポーネント),
    新しい形(新しい形),
}

impl M不変Data for コンポーネントの指定 {}
impl MValueObject for コンポーネントの指定 {}

#[derive(Debug, Clone, PartialEq)]
pub enum 新しいゲームオブジェクトの中身 {
    プレハブのインスタンス {
        インスタンス: プレハブのインスタンス,
        /// @purpose 配置する直前の閉路の確認に使う表。
        参照の表: Arc<アセットの参照の表>,
    },
    整理用 {
        名前: ゲームオブジェクトの名前,
    },
    Transform付き {
        名前: ゲームオブジェクトの名前,
        /// @explain 親の空間でのローカル変換。
        ローカル変換: ローカル変換,
        /// @contract 付ける順のコンポーネント。同じ種類を2つ以上含まない。
        コンポーネントlist: Vec<コンポーネントの指定>,
    },
}

impl M不変Data for 新しいゲームオブジェクトの中身 {}
impl MValueObject for 新しいゲームオブジェクトの中身 {}
