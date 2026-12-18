//! @explain @see 足す項目: 木の一覧の「足す」のメニューと行の右クリックのメニューが並べる、足せる物の種類と、その物を足す木のコマンド。
//! 項目の列と名前をこのファイルの1か所で決め、2つの入口(ボタンの行の「足す」のメニューと行の右クリックのメニュー)が同じ列を使う。
//! 足す位置は、基準のゲームオブジェクトの次の兄弟であり、基準が根か木に無いときは根の子の末尾である。基本形の項目は、Transform付きゲームオブジェクトと、その基本形だけを持つ新しい形を1つのコマンドで作る。
//! 参照: `_doc/設計/基本形の実装の設計.md` の決め6。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{利用者が付ける名前の生成Error, 基本形の種類, 層の積み重ね, 形};
use blitz_prefab_editing_core::{
    ゲームオブジェクトの名前, コンポーネントの指定, プレハブ, ローカル変換, 共有される形, 形の名前, 持ち込む先, 新しいゲームオブジェクトの中身, 新しい形, 木Command, 足せるゲームオブジェクトKind
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 足す項目 {
    整理用,
    空のTransform付き,
    基本形(基本形の種類),
}

impl M不変Data for 足す項目 {}
impl MValueObject for 足す項目 {}

impl 足す項目 {
    /// @explain メニューに上から並べる順の、全部の項目。
    pub(super) fn 全部() -> Vec<Self> {
        let mut 項目list = vec![Self::整理用, Self::空のTransform付き];
        項目list.extend(基本形の種類::全部.into_iter().map(Self::基本形));
        項目list
    }

    pub(super) fn メニューの名前(&self) -> &'static str {
        match self {
            Self::整理用 => "整理用",
            Self::空のTransform付き => "空のゲームオブジェクト",
            Self::基本形(種類) => 種類.名前(),
        }
    }

    /// @explain @contract この項目の物の、木を持つファイルが答える足せる種類。ファイルが足せると答えない種類の項目は、メニューに出さない。
    pub(super) fn 足せる種類(&self) -> 足せるゲームオブジェクトKind {
        match self {
            Self::整理用 => 足せるゲームオブジェクトKind::整理用,
            Self::空のTransform付き => 足せるゲームオブジェクトKind::形を持たないTransform付き,
            Self::基本形(_) => 足せるゲームオブジェクトKind::形を持つTransform付き,
        }
    }

    /// @explain この項目の物を、渡された親と位置へ足す木のコマンド。識別子は、木と形Mapの次に発行する識別子を読んで入れる。
    pub(super) fn try_calc足すコマンド(&self, 足す先: 持ち込む先, プレハブ: &プレハブ) -> Result<木Command, 利用者が付ける名前の生成Error> {
        Ok(木Command::ゲームオブジェクトを作る {
            親: 足す先.親(),
            位置: 足す先.位置(),
            識別子: プレハブ.木().次に発行する識別子(),
            中身: self.try_to中身(プレハブ)?,
        })
    }

    // @explain 作るゲームオブジェクトの中身。空の Transform付きの名前は「空」、基本形の名前は種類の名前であり、基本形は、その基本形だけの形を新しく作って指す。
    fn try_to中身(&self, プレハブ: &プレハブ) -> Result<新しいゲームオブジェクトの中身, 利用者が付ける名前の生成Error> {
        match self {
            Self::整理用 => Ok(新しいゲームオブジェクトの中身::整理用 {
                名前: ゲームオブジェクトの名前::try_from文字列("整理用")?,
            }),
            Self::空のTransform付き => Ok(新しいゲームオブジェクトの中身::Transform付き {
                名前: ゲームオブジェクトの名前::try_from文字列("空")?,
                ローカル変換: ローカル変換::default(),
                コンポーネントlist: Vec::new(),
            }),
            Self::基本形(種類) => {
                let 形の本体 = 形::from積み重ね(層の積み重ね::from元の形の層(種類.to既定の元の形の層()));
                let 新しい形 = 新しい形::from識別子と名前と形(プレハブ.形map().次に発行する識別子(), 形の名前::try_from文字列(種類.名前())?, Arc::new(共有される形::from形(形の本体)));
                Ok(新しいゲームオブジェクトの中身::Transform付き {
                    名前: ゲームオブジェクトの名前::try_from文字列(種類.名前())?,
                    ローカル変換: ローカル変換::default(),
                    コンポーネントlist: vec![コンポーネントの指定::新しい形(新しい形)],
                })
            }
        }
    }
}
