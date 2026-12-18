//! @explain @purpose @see 持ち込むノード: 部分木を持ち込むコマンドが足すゲームオブジェクト1つの、識別子・親・中身。
//! 親と中身の選択肢は、持ち込むノードの引数としてだけ使う互いに関係の深い小さな値なので、1つのファイルに置く。
//! 中身は、形だけを持つTransform付き(glTF の取り込み)と、コンポーネント・ゲームの物の型と参照・ゲームの値ごとのTransform付きと、プレハブのインスタンス(インスタンスを切り離すときのコピー)を持てる。インスタンスの中身は、閉路の確認に使う参照の表を一緒に持つ。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め10・契約5の2。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの参照の表;
use blitz_model_editing_core::形の識別子;

use crate::コンポーネントの形::{コンポーネント, コンポーネントList, 形のコンポーネント};
use crate::{
    Transform付きゲームオブジェクト, ゲームオブジェクト, ゲームオブジェクトの名前, ゲームオブジェクトの識別子, プレハブのインスタンス, ローカル変換, 整理用ゲームオブジェクト
};

#[derive(Debug, Clone, PartialEq)]
pub struct 持ち込むノード {
    識別子: ゲームオブジェクトの識別子,
    親: 持ち込むノードの親,
    中身: 持ち込むノードの中身,
}

impl M不変Data for 持ち込むノード {}
impl MValueObject for 持ち込むノード {}

/// @explain @contract 持ち込むノードの親とは、持ち込むノードの親を、持ち込む先の親か、ノードの列の中の前にあるノードのどちらかで表したもののことである。列の最初のノード(部分木の根)だけが持ち込む先の親を持ち、ほかのノードは前にあるノードを親に持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 持ち込むノードの親 {
    足す先の親,
    /// @explain ノードの列の中の、前にあるノード。
    列の中(ゲームオブジェクトの識別子),
}

impl M不変Data for 持ち込むノードの親 {}
impl MValueObject for 持ち込むノードの親 {}

/// @explain @contract 持ち込むノードの中身とは、持ち込むゲームオブジェクトの中身を、整理用・形だけを持つTransform付き・コンポーネントごとのTransform付き・プレハブのインスタンスのどれかで表したもののことである。Transform付きが指す形は、どれも持ち込むコマンドが足す新しい形でなければならない。
#[derive(Debug, Clone, PartialEq)]
pub enum 持ち込むノードの中身 {
    整理用 {
        名前: ゲームオブジェクトの名前,
    },
    /// @explain 形のコンポーネントだけを持つか、コンポーネントを持たないTransform付きゲームオブジェクト。
    Transform付き {
        名前: ゲームオブジェクトの名前,
        /// @explain 親の空間でのローカル変換。
        ローカル変換: ローカル変換,
        /// @explain 指す新しい形。形を持たないなら None である。
        形: Option<形の識別子>,
    },
    /// @explain コンポーネント・ゲームの物の型と参照・ゲームの値を含めたTransform付きゲームオブジェクト。
    Transform付きゲームオブジェクト(Transform付きゲームオブジェクト),
    /// @contract プレハブのインスタンス。子を持てない。
    プレハブのインスタンス {
        インスタンス: プレハブのインスタンス,
        /// @explain 持ち込む直前の閉路の確認に使う表。
        参照の表: Arc<アセットの参照の表>,
    },
}

impl M不変Data for 持ち込むノードの中身 {}
impl MValueObject for 持ち込むノードの中身 {}

impl 持ち込むノード {
    pub fn from識別子と親と中身(識別子: ゲームオブジェクトの識別子, 親: 持ち込むノードの親, 中身: 持ち込むノードの中身) -> Self {
        Self { 識別子, 親, 中身 }
    }

    pub fn 識別子(&self) -> ゲームオブジェクトの識別子 {
        self.識別子
    }

    pub fn 親(&self) -> 持ち込むノードの親 {
        self.親
    }

    pub fn 中身(&self) -> &持ち込むノードの中身 {
        &self.中身
    }
}

impl 持ち込むノードの中身 {
    /// @explain 指す新しい形。整理用・インスタンス・形を持たないTransform付きなら空である。同じ形を2回以上返すことがある。
    pub fn iter指す形(&self) -> impl Iterator<Item = 形の識別子> + '_ {
        let (形だけ, コンポーネントごと) = match self {
            Self::整理用 { .. } | Self::プレハブのインスタンス { .. } => (None, None),
            Self::Transform付き { 形, .. } => (*形, None),
            Self::Transform付きゲームオブジェクト(transform付き) => (None, Some(transform付き.コンポーネントlist())),
        };
        形だけ.into_iter().chain(コンポーネントごと.into_iter().flat_map(コンポーネントList::iter指す形))
    }

    // @explain 木のノードが持つゲームオブジェクトの値にする。
    pub(crate) fn toゲームオブジェクト(&self) -> ゲームオブジェクト {
        match self {
            Self::整理用 { 名前 } => ゲームオブジェクト::整理用(整理用ゲームオブジェクト::from名前(名前.clone())),
            Self::Transform付き { 名前, ローカル変換, 形 } => {
                let コンポーネントlist = match 形 {
                    Some(形) => コンポーネントList::fromコンポーネント1つ(コンポーネント::形(形のコンポーネント::from形(*形))),
                    None => コンポーネントList::default(),
                };
                ゲームオブジェクト::Transform付き(Transform付きゲームオブジェクト::from名前とローカル変換とコンポーネントlist(
                    名前.clone(),
                    *ローカル変換,
                    コンポーネントlist,
                ))
            }
            Self::Transform付きゲームオブジェクト(transform付き) => ゲームオブジェクト::Transform付き(transform付き.clone()),
            Self::プレハブのインスタンス { インスタンス, .. } => ゲームオブジェクト::プレハブのインスタンス(インスタンス.clone()),
        }
    }
}
