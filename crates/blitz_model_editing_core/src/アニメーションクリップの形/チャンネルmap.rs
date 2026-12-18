//! @explain @contract @see チャンネルMap: アニメーションクリップが持つ、チャンネルの指す先からチャンネルへの表と、キーフレームを置く・消す・動かす・補間Kindを変える書き換え。時刻の範囲は見ず、アニメーションクリップが書き換えた後の表で確認する。
//! 参照: `_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B8。

use std::collections::{BTreeMap, BTreeSet};

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{クォータニオン, 骨の局所};

use super::{
    アニメーションクリップの中の時刻, キーフレーム, キーフレームの指定, キーフレームの時刻の範囲, キーフレームの書き換えError, キーフレームの移動Error, キーフレームの補間Kind, チャンネル, チャンネルの指す先
};
use crate::骨の識別子;

// @explain チャンネルMapとは、チャンネルの指す先からチャンネルへの表のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct チャンネルMap {
    チャンネルmap: BTreeMap<チャンネルの指す先, チャンネル>,
}

impl M不変Data for チャンネルMap {}
impl MValueObject for チャンネルMap {}

impl チャンネルMap {
    pub(crate) fn fromチャンネルmap(チャンネルmap: BTreeMap<チャンネルの指す先, チャンネル>) -> Self {
        Self { チャンネルmap }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (チャンネルの指す先, &チャンネル)> {
        self.チャンネルmap.iter().map(|(指す先, チャンネル)| (*指す先, チャンネル))
    }

    pub(crate) fn find(&self, 指す先: チャンネルの指す先) -> Option<&チャンネル> {
        self.チャンネルmap.get(&指す先)
    }

    // @explain 範囲の外の時刻を持つ最初のキーフレームを探す。全部が範囲にあれば `None` を返す。
    pub(crate) fn find範囲の外のキーフレーム(&self, 範囲: キーフレームの時刻の範囲) -> Option<キーフレームの指定> {
        self.iter().find_map(|(指す先, チャンネル)| {
            チャンネル
                .キーフレームlist()
                .iter()
                .find(|キーフレーム| !範囲.含むか(キーフレーム.時刻()))
                .map(|キーフレーム| キーフレームの指定::from指す先と時刻(指す先, キーフレーム.時刻()))
        })
    }

    // @explain 1つの時刻に、骨ごとの回転を置いた表。チャンネルが無い骨にはチャンネルを作る。
    #[must_use]
    pub(crate) fn with回転を置いた(mut self, 時刻: アニメーションクリップの中の時刻, 骨ごとの回転map: &BTreeMap<骨の識別子, クォータニオン<骨の局所, 骨の局所>>) -> Self {
        for (骨, 回転) in 骨ごとの回転map {
            let 指す先 = チャンネルの指す先::骨の回転(*骨);
            let 置いた後 = match self.チャンネルmap.remove(&指す先) {
                Some(チャンネル) => チャンネル.with回転を置いた(時刻, *回転),
                None => チャンネル::fromキーフレーム(キーフレーム::from時刻と回転と補間kind(時刻, *回転, キーフレームの補間Kind::default())),
            };
            self.チャンネルmap.insert(指す先, 置いた後);
        }
        self
    }

    // @explain @contract 名指したキーフレームを消した表。最後のキーフレームを消したチャンネルは表から消える。名指したキーフレームが無ければ断る。
    pub(crate) fn try_withキーフレームを消した(mut self, キーフレームの指定set: &BTreeSet<キーフレームの指定>) -> Result<Self, キーフレームの書き換えError> {
        for (指す先, 時刻set) in self.check指定したキーフレームがある(キーフレームの指定set)? {
            if let Some(残り) = self.チャンネルmap.remove(&指す先).and_then(|チャンネル| チャンネル.withキーフレームを消した(&時刻set)) {
                self.チャンネルmap.insert(指す先, 残り);
            }
        }
        Ok(self)
    }

    // @explain @contract 名指したキーフレームの補間Kindを置き換えた表。名指したキーフレームが無ければ断る。
    pub(crate) fn try_with補間kindを変えた(mut self, キーフレームの指定set: &BTreeSet<キーフレームの指定>, 補間kind: キーフレームの補間Kind) -> Result<Self, キーフレームの書き換えError> {
        for (指す先, 時刻set) in self.check指定したキーフレームがある(キーフレームの指定set)? {
            if let Some(チャンネル) = self.チャンネルmap.remove(&指す先) {
                self.チャンネルmap.insert(指す先, チャンネル.with補間kindを変えた(&時刻set, 補間kind));
            }
        }
        Ok(self)
    }

    // @explain @contract 名指したキーフレームを同じ時間差だけ動かした表。名指したキーフレームが無いか、動かした先が同じチャンネルのキーフレームと重なれば断る。
    pub(crate) fn try_withキーフレームを動かした(
        mut self, キーフレームの指定set: &BTreeSet<キーフレームの指定>, 時間差: アニメーションクリップの中の時刻
    ) -> Result<Self, キーフレームの書き換えError> {
        for (指す先, 時刻set) in self.check指定したキーフレームがある(キーフレームの指定set)? {
            let Some(チャンネル) = self.チャンネルmap.remove(&指す先) else { continue };
            let 動かした後 = チャンネル.try_withキーフレームを動かした(&時刻set, 時間差).map_err(|理由| match 理由 {
                キーフレームの移動Error::動かした先が重なる { 時刻 } => キーフレームの書き換えError::動かした先が重なる {
                    重なった先: キーフレームの指定::from指す先と時刻(指す先, 時刻),
                },
            })?;
            self.チャンネルmap.insert(指す先, 動かした後);
        }
        Ok(self)
    }

    // @explain 名指したチャンネルを消した表。無ければそのままの表を返す。
    #[must_use]
    pub(crate) fn withチャンネルを消した(mut self, 指す先: チャンネルの指す先) -> Self {
        self.チャンネルmap.remove(&指す先);
        self
    }

    // @explain @contract 指定したキーフレームが全部あるかを確認し、チャンネルの指す先ごとの時刻の組に分けて返す。
    fn check指定したキーフレームがある(
        &self,
        キーフレームの指定set: &BTreeSet<キーフレームの指定>,
    ) -> Result<BTreeMap<チャンネルの指す先, BTreeSet<アニメーションクリップの中の時刻>>, キーフレームの書き換えError> {
        let mut 指す先ごとの時刻map: BTreeMap<チャンネルの指す先, BTreeSet<アニメーションクリップの中の時刻>> = BTreeMap::new();
        for キーフレーム in キーフレームの指定set {
            if self.find(キーフレーム.指す先()).and_then(|チャンネル| チャンネル.find時刻のキーフレーム(キーフレーム.時刻())).is_none() {
                return Err(キーフレームの書き換えError::キーフレームが無い { キーフレーム: *キーフレーム });
            }
            指す先ごとの時刻map.entry(キーフレーム.指す先()).or_default().insert(キーフレーム.時刻());
        }
        Ok(指す先ごとの時刻map)
    }
}
