//! @explain @external 1つのアニメーションに含まれるチャンネルをジョイント添字ごとの秒で書いたチャンネルへ振り分け、全チャンネルの最後の時刻のうち最大のものをクリップの長さとして計算する(glTFに明示の長さのフィールドが無いため)。

use blitz_engine::{アニメーションクリップ, ジョイントの秒で書いたチャンネル};
use blitz_math::秒;

use crate::error::ソースのglTFのreadError;

use super::super::document::読み込んだGltf;
use super::super::skin::関節添字の対応;
use super::{keyframe, property};

// @explain 読んだアニメーションの全チャンネルと長さとは、1つのglTFのアニメーションから読んだ、ジョイントごとの秒で書いたチャンネルのリストと、全チャンネルの最後の時刻のうち最大の値(クリップの長さ)の組のことである。
pub(super) struct 読んだアニメーションの全チャンネルと長さ {
    ジョイントごとのチャンネルlist: Vec<ジョイントの秒で書いたチャンネル>,
    長さ: 秒,
}

impl 読んだアニメーションの全チャンネルと長さ {
    pub(super) fn try_fromアニメーション(gltf: &読み込んだGltf, アニメーション: &gltf::Animation<'_>, 関節添字の対応: &関節添字の対応, ジョイント数: usize) -> Result<Self, ソースのglTFのreadError> {
        let mut 全チャンネルと長さ = Self {
            ジョイントごとのチャンネルlist: vec![ジョイントの秒で書いたチャンネル::empty(); ジョイント数],
            長さ: 秒::default(),
        };
        for チャンネル in アニメーション.channels() {
            let 対象ノード添字 = チャンネル.target().node().index();
            let Some(&ジョイント添字) = 関節添字の対応.グローバルノードから新添字.get(&対象ノード添字) else {
                continue;
            };
            let 読み取り器 = チャンネル.reader(|バッファ| gltf.バッファ一覧.get(バッファ.index()).map(Vec::as_slice));
            全チャンネルと長さ.try_チャンネルを足す(ジョイント添字, &読み取り器, チャンネル.target().property(), チャンネル.sampler().interpolation())?;
        }
        Ok(全チャンネルと長さ)
    }

    // @explain 長さとジョイントごとの秒で書いたチャンネルから、エンジンの関数で実行用のアニメーションクリップを作る。
    pub(super) fn try_intoアニメーションクリップ(self, 名前: String) -> Result<アニメーションクリップ, ソースのglTFのreadError> {
        Ok(アニメーションクリップ::try_from秒で書いたキーの列(名前, self.長さ, self.ジョイントごとのチャンネルlist)?)
    }

    fn try_チャンネルを足す<'a, 's, F>(
        &mut self,
        ジョイント添字: usize,
        読み取り器: &gltf::animation::util::Reader<'a, 's, F>,
        プロパティ: gltf::animation::Property,
        補間方式: gltf::animation::Interpolation,
    ) -> Result<(), ソースのglTFのreadError>
    where
        F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
    {
        if matches!(プロパティ, gltf::animation::Property::MorphTargetWeights) {
            return Ok(());
        }
        let 時刻list = keyframe::try_時刻listを読む(読み取り器)?;
        if let Some(最後の時刻) = 時刻list.last().copied().filter(|時刻| *時刻 > self.長さ) {
            self.長さ = 最後の時刻;
        }
        let 今のチャンネル = std::mem::replace(&mut self.ジョイントごとのチャンネルlist[ジョイント添字], ジョイントの秒で書いたチャンネル::empty());
        self.ジョイントごとのチャンネルlist[ジョイント添字] = match プロパティ {
            gltf::animation::Property::Translation => 今のチャンネル.with平行移動(property::try_平行移動のチャンネルを読む(読み取り器, 補間方式, 時刻list)?),
            gltf::animation::Property::Rotation => 今のチャンネル.with回転(property::try_回転のチャンネルを読む(読み取り器, 補間方式, 時刻list)?),
            gltf::animation::Property::Scale => 今のチャンネル.withスケール(property::try_スケールのチャンネルを読む(読み取り器, 補間方式, 時刻list)?),
            gltf::animation::Property::MorphTargetWeights => 今のチャンネル,
        };
        Ok(())
    }
}
