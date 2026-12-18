//! @proof @explain @contract @see 外す値: 名指した値を外す編集が外す、Transform付きゲームオブジェクトの中の値1つの名指し。
//! どれが使われていないかは目録と照らし合わせて画面が求め(契約B6)、コマンドは外す値を全部、自分の値として持つ。確認は目録を読まず、名指した値があることだけを見る(契約B2)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B2・契約B6。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::{ゲームのコンポーネントの不変の識別子, 欄の名前};

use crate::{Transform付きゲームオブジェクト, コンポーネントKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 外す値 {
    ゲームのコンポーネント(ゲームのコンポーネントの不変の識別子),
    ゲームのコンポーネントの欄の値 {
        コンポーネント: ゲームのコンポーネントの不変の識別子,
        欄: 欄の名前,
    },
    /// @explain @contract ゲームの物の型。型を外しても、参照の表は残す。
    ゲームの物の型,
    ゲームの物の型の参照(欄の名前),
}

impl M不変Data for 外す値 {}
impl MValueObject for 外す値 {}

impl 外す値 {
    // @explain @contract Transform付きゲームオブジェクトから、この値を外した値。名指した値が無ければ None を返す。
    pub(crate) fn apply(&self, transform付き: &Transform付きゲームオブジェクト) -> Option<Transform付きゲームオブジェクト> {
        let コンポーネントlist = transform付き.コンポーネントlist();
        let 型と参照 = transform付き.ゲームの物の型と参照();
        match self {
            Self::ゲームのコンポーネント(識別子) => {
                let 外した後 = コンポーネントlist.with種類のコンポーネントを外した(&コンポーネントKind::ゲーム(識別子.clone()))?;
                Some(transform付き.withコンポーネントlist(外した後))
            }
            Self::ゲームのコンポーネントの欄の値 { コンポーネント, 欄 } => {
                let 外した後 = コンポーネントlist.findゲームのコンポーネント(コンポーネント)?.with欄の値を外した(欄)?;
                Some(transform付き.withコンポーネントlist(コンポーネントlist.withゲームのコンポーネントを置き換えた(外した後)?))
            }
            Self::ゲームの物の型 => {
                型と参照.型()?;
                Some(transform付き.withゲームの物の型と参照(型と参照.with型(None)))
            }
            Self::ゲームの物の型の参照(欄) => Some(transform付き.withゲームの物の型と参照(型と参照.with参照を外した(欄)?)),
        }
    }
}
