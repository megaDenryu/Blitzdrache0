//! @purpose `組んだプレハブ` の実装を分けた根拠は `.claude/規約/コード/分割.md` の条5(呼び出し連鎖の中の独立した工程)である。プロジェクトの参照先を受け取り、組んだプレハブを返す。

use blitz_prefab_editing_export::{try_実行用のプレハブを組む, まとめ方の閾値};

use crate::プロジェクトの参照先def::プロジェクトの参照先;
use crate::ベイクの知らせlist::ベイクの知らせList;
use crate::{プレハブのベイクの知らせ, 組んだプレハブdef::組んだプレハブ, 読めなかったか断られたプレハブ};

impl 組んだプレハブ {
    pub(crate) fn from参照先(参照先: &プロジェクトの参照先<'_>) -> Self {
        let mut 読めなかったか断られたプレハブlist = 参照先.読めなかったか重なったプレハブlist().to_vec();
        let mut 実行用のプレハブlist = Vec::new();
        let mut 知らせlist = Vec::new();
        for プレハブ in 参照先.プレハブlist().iter().copied() {
            match try_実行用のプレハブを組む(プレハブ, 参照先.参照先の表(), まとめ方の閾値::仮の値) {
                Ok(結果) => {
                    let 表記 = 結果.実行用のプレハブ().元のプレハブ().clone();
                    知らせlist.extend(ベイクの知らせList::from書き出し結果(&結果).into_iter().map(|中身| プレハブのベイクの知らせ::from表記と中身(表記.clone(), 中身)));
                    実行用のプレハブlist.push(結果.into実行用のプレハブ());
                }
                Err(理由) => 読めなかったか断られたプレハブlist.push(読めなかったか断られたプレハブ::書き出しが断った {
                    識別子: プレハブ.アセットの識別子(),
                    理由: 理由.to_string(),
                }),
            }
        }
        Self::from実行用のプレハブと知らせと断られた理由(実行用のプレハブlist, 知らせlist, 読めなかったか断られたプレハブlist)
    }
}
