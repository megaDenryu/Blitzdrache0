// @explain @contract @see キーフレーム素データ: キーフレーム1つの保存の形。時刻は整数のフリック数、回転は x・y・z・w の4成分、補間は補間Kindの選択肢の名前で書く。
// 回転は `境界用xyzw配列` で書き、`try_from単位長のxyzw配列` で読む。正規化し直さないので、書き出す前と同じ値に戻る。
// 参照: `_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B9。

use blitz_math::{クォータニオン, 骨の局所};
use blitz_timeline::タイムラインの時間差;
use serde::{Deserialize, Serialize};

use super::{アニメーションクリップの値の確認Error, キーフレームの補間素データ};
use crate::{アニメーションクリップの中の時刻, キーフレーム};

#[derive(Serialize, Deserialize)]
pub(super) struct キーフレーム素データ {
    時刻: i64,
    回転: [f32; 4],
    補間: キーフレームの補間素データ,
}

impl キーフレーム素データ {
    pub(super) fn fromキーフレーム(キーフレーム: &キーフレーム) -> Self {
        Self {
            時刻: キーフレーム.時刻().toタイムラインの時間差().フリック数(),
            回転: キーフレーム.回転().境界用xyzw配列(),
            補間: キーフレームの補間素データ::from補間kind(キーフレーム.補間kind()),
        }
    }

    // @explain 回転の成分が有限で、長さが1かを確認して、キーフレームを作る。時刻の範囲は、アニメーションクリップを作るときに確認する。
    pub(super) fn try_toキーフレーム(&self) -> Result<キーフレーム, アニメーションクリップの値の確認Error> {
        let 時刻 = アニメーションクリップの中の時刻::fromタイムラインの時間差(タイムラインの時間差::fromフリック数(self.時刻));
        let 回転 = クォータニオン::<骨の局所, 骨の局所>::try_from単位長のxyzw配列(self.回転)?;
        Ok(キーフレーム::from時刻と回転と補間kind(時刻, 回転, self.補間.to補間kind()))
    }
}
