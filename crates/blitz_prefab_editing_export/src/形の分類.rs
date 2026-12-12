//! 同じ根の中の形の配置と最終結果のメッシュを読み、描く物の組み立てが組むメッシュの描き方を決める。

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use blitz_model_editing_core::{スキンウェイトつきのメッシュ, 形の識別子};
use blitz_prefab_editing_core::プレハブ;

use crate::動く部分木の根def::計画の根の添字;
use crate::形の置き場所def::形の置き場所;
use crate::根と形の走査::先行順の配置;
use crate::置き方の計画def::置き方の計画Error;
use crate::{まとめ方の閾値, 出力頂点数, 同じ形の配置数};

// 面の角の集計は形の大きさに比例するため、同じ形を複数の根で使っても1回で済ませる。
// スキンの形かを決めるのは、書き出しの中でこの型を作る所だけである。スキンの形は、決めたときに借りたスキンウェイトつきのメッシュを持ち、重みの表はそれを読む。借りた参照を持ち、1回の書き出しの呼び出しの中だけで生きる作業の値なので、`M不変Data` の定義(参照を持てない)に当たらず、設計解釈マーカーを付けない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum 最終結果の特徴<'プレハブ> {
    面が無い,
    スキン(スキンウェイトつきのメッシュ<'プレハブ>),
    固定(出力頂点数),
}

impl<'プレハブ> 最終結果の特徴<'プレハブ> {
    fn try_from形(プレハブ: &'プレハブ プレハブ, 形: 形の識別子) -> Result<Self, 置き方の計画Error> {
        let 映している形 = プレハブ.find映している形(形).ok_or(置き方の計画Error::形の最終結果が無い(形))?;
        let メッシュ = 映している形.計算したメッシュ();
        let 頂点数 = メッシュ.面の角list().calc面の角の数();
        if 頂点数 == 0 {
            return Ok(Self::面が無い);
        }
        Ok(match スキンウェイトつきのメッシュ::fromメッシュ(メッシュ) {
            Some(スキンの形のメッシュ) => Self::スキン(スキンの形のメッシュ),
            None => Self::固定(出力頂点数::new(頂点数)),
        })
    }

    // スキンの形なら、決めたときに借りたスキンウェイトつきのメッシュを返す。
    pub(crate) fn スキンの形のメッシュ(&self) -> Option<スキンウェイトつきのメッシュ<'プレハブ>> {
        match self {
            Self::スキン(スキンの形のメッシュ) => Some(*スキンの形のメッシュ),
            Self::面が無い | Self::固定(_) => None,
        }
    }
}

pub(crate) fn try_形を分類する<'プレハブ>(
    プレハブ: &'プレハブ プレハブ,
    根: 計画の根の添字,
    配置の列: 先行順の配置,
    閾値: まとめ方の閾値,
    特徴map: &mut BTreeMap<形の識別子, 最終結果の特徴<'プレハブ>>,
    出力: &mut Vec<形の置き場所>,
) -> Result<(), 置き方の計画Error> {
    let mut 配置数map = BTreeMap::new();
    for (形, _) in &配置の列 {
        let 特徴 = match 特徴map.entry(*形) {
            Entry::Occupied(項目) => *項目.get(),
            Entry::Vacant(項目) => *項目.insert(最終結果の特徴::try_from形(プレハブ, *形)?),
        };
        if let 最終結果の特徴::固定(_) = 特徴 {
            *配置数map.entry(*形).or_insert(0) += 1;
        }
    }
    let mut インスタンス: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut スキン = Vec::new();
    for (形, 置き方) in 配置の列 {
        match 特徴map[&形] {
            最終結果の特徴::面が無い => {}
            最終結果の特徴::スキン(_) => スキン.push(形の置き場所::スキン { 根, 形, 置き方 }),
            最終結果の特徴::固定(頂点数) if 閾値.インスタンスにするか(同じ形の配置数::new(配置数map[&形]), 頂点数) => {
                インスタンス.entry(形).or_default().push(置き方);
            }
            最終結果の特徴::固定(_) => 出力.push(形の置き場所::まとめる { 根, 形, 置き方 }),
        }
    }
    出力.extend(インスタンス.into_iter().map(|(形, 置き方の列)| 形の置き場所::インスタンス { 根, 形, 置き方の列 }));
    出力.extend(スキン);
    Ok(())
}
