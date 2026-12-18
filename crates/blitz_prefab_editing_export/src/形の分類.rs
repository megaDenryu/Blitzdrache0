//! @explain @contract 同じ根の中の形の配置と最終結果のメッシュを読み、描く物の組み立てが組むメッシュの描き方を決める。形は形の鍵(元のプレハブのアセットの識別子と形の識別子)で数え、別のプレハブの同じ番号の形を混ぜない(設計書の決め5)。

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use blitz_model_editing_core::スキンウェイトつきのメッシュ;
use blitz_prefab_editing_core::{アセットの識別子, プレハブ};

use crate::形の描き方def::形の描き方;
use crate::形の鍵;
use crate::根の描き方def::根の描き方;
use crate::根の配置def::根の配置;
use crate::置き方の計画def::置き方の計画Error;
use crate::{まとめ方の閾値, 出力頂点数, 同じ形の配置数};

// @purpose @contract 面の角の集計は形の大きさに比例するため、同じ形を複数の根で使っても1回で済ませる。
// スキンの形かを決めるのは、書き出しの中でこの型を作るときだけである。スキンの形は、決めたときに借りたスキンウェイトつきのメッシュを持ち、重みの表はそれを読む。借りた参照を持ち、1回の書き出しの呼び出しの中だけで生きる作業の値なので、`M不変Data` の定義(参照を持てない)に当たらず、設計解釈マーカーを付けない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum 最終結果の特徴<'プレハブ> {
    面が無い,
    スキン(スキンウェイトつきのメッシュ<'プレハブ>),
    固定(出力頂点数),
}

impl<'プレハブ> 最終結果の特徴<'プレハブ> {
    fn try_from形(プレハブ: &'プレハブ プレハブ, 形: 形の鍵) -> Result<Self, 置き方の計画Error> {
        let 映している形 = プレハブ.find映している形(形.形()).ok_or(置き方の計画Error::形の最終結果が無い(形))?;
        if let Some(スキンの形のメッシュ) = 映している形.asスキンの形のメッシュ() {
            return Ok(Self::スキン(スキンの形のメッシュ));
        }
        let 頂点数 = 映している形.計算したメッシュ().面の角list().calc面の角の数();
        Ok(if 頂点数 == 0 { Self::面が無い } else { Self::固定(出力頂点数::new(頂点数)) })
    }

    // @explain スキンの形なら、決めたときに借りたスキンウェイトつきのメッシュを返す。
    pub(crate) fn スキンの形のメッシュ(&self) -> Option<スキンウェイトつきのメッシュ<'プレハブ>> {
        match self {
            Self::スキン(スキンの形のメッシュ) => Some(*スキンの形のメッシュ),
            Self::面が無い | Self::固定(_) => None,
        }
    }
}

// @proof @contract 形の分類とは、1回の書き出しのあいだだけ持つ、展開で届いたプレハブの表とまとめ方の閾値と、形の鍵ごとに1回だけ求めた最終結果の特徴の控えの組のことである。借りた参照を持つ作業の値なので、設計解釈マーカーを付けない。
pub(crate) struct 形の分類<'表, 'プレハブ> {
    プレハブmap: &'表 BTreeMap<アセットの識別子, &'プレハブ プレハブ>,
    閾値: まとめ方の閾値,
    特徴map: BTreeMap<形の鍵, 最終結果の特徴<'プレハブ>>,
}

impl<'表, 'プレハブ> 形の分類<'表, 'プレハブ> {
    pub(crate) fn new(プレハブmap: &'表 BTreeMap<アセットの識別子, &'プレハブ プレハブ>, 閾値: まとめ方の閾値) -> Self {
        Self {
            プレハブmap, 閾値, 特徴map: BTreeMap::new()
        }
    }

    // @explain 分類したスキンの形ごとの、スキンウェイトつきのメッシュ。形の鍵の順である。
    pub(crate) fn intoスキンの形map(self) -> BTreeMap<形の鍵, スキンウェイトつきのメッシュ<'プレハブ>> {
        self.特徴map.into_iter().filter_map(|(形, 特徴)| 特徴.スキンの形のメッシュ().map(|メッシュ| (形, メッシュ))).collect()
    }

    // @explain 1つの根の配置を、まとめる(先行順)→ インスタンス(形の鍵の順)→ スキン(先行順)の順の描き方に分ける。インスタンスにするかは、同じ根で同じ形の鍵を指す配置の数と出力頂点数で決める。
    pub(crate) fn try_根の配置を分類する(&mut self, 配置: 根の配置) -> Result<根の描き方, 置き方の計画Error> {
        let mut 配置数map = BTreeMap::new();
        for 置いた形 in 配置.形の配置list() {
            if let 最終結果の特徴::固定(_) = self.try_calc特徴(置いた形.形())? {
                *配置数map.entry(置いた形.形()).or_insert(0) += 1;
            }
        }
        let mut 描き方list = Vec::new();
        let mut インスタンス用置き方map: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut スキンlist = Vec::new();
        for 置いた形 in 配置.形の配置list() {
            let 形 = 置いた形.形();
            let 置き方 = 置いた形.置き方();
            match self.特徴map[&形] {
                最終結果の特徴::面が無い => {}
                最終結果の特徴::スキン(_) => スキンlist.push(形の描き方::スキン { 形, 置き方 }),
                最終結果の特徴::固定(頂点数) if self.閾値.インスタンスにするか(同じ形の配置数::new(配置数map[&形]), 頂点数) => {
                    インスタンス用置き方map.entry(形).or_default().push(置き方);
                }
                最終結果の特徴::固定(_) => 描き方list.push(形の描き方::まとめる { 形, 置き方 }),
            }
        }
        描き方list.extend(インスタンス用置き方map.into_iter().map(|(形, 置き方の列)| 形の描き方::インスタンス { 形, 置き方の列 }));
        描き方list.extend(スキンlist);
        Ok(根の描き方::from根と描き方list(配置.into計画の根(), 描き方list))
    }

    // @explain 形の鍵の最終結果の特徴。初めての形なら求めて控える。
    fn try_calc特徴(&mut self, 形: 形の鍵) -> Result<最終結果の特徴<'プレハブ>, 置き方の計画Error> {
        Ok(match self.特徴map.entry(形) {
            Entry::Occupied(項目) => *項目.get(),
            Entry::Vacant(項目) => *項目.insert(最終結果の特徴::try_from形(self.プレハブmap[&形.アセット()], 形)?),
        })
    }
}
