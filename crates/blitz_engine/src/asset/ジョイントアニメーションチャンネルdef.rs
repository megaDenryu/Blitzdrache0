//! 1ジョイント分のTRSチャンネル。各成分は無指定(恒等)を型で表すためOption。

use blitz_math::{クォータニオン, ローカル, 位置, 秒, 軸ごとの倍率};

use super::キーフレームのチャンネル::チャンネル;

/// 平行移動・回転・スケールのそれぞれのキーフレーム列。
/// いずれも`None`ならそのジョイントはその成分について恒等(判断43)。
#[derive(Debug, Clone, PartialEq)]
pub struct ジョイントアニメーションチャンネル {
    pub 平行移動: Option<チャンネル<位置<ローカル>>>,
    pub 回転: Option<チャンネル<クォータニオン<ローカル, ローカル>>>,
    pub スケール: Option<チャンネル<軸ごとの倍率>>,
}

impl ジョイントアニメーションチャンネル {
    /// どの成分も持たない(全チャンネル恒等)状態を作る。
    pub fn empty() -> Self {
        Self {
            平行移動: None, 回転: None, スケール: None
        }
    }

    /// 持っている成分のチャンネルの時刻列を、平行移動・回転・スケールの順に並べる。クリップが時刻と継続秒の関係を確かめるときに使う。
    pub(crate) fn iter時刻列(&self) -> impl Iterator<Item = &[秒]> {
        let 平行移動 = self.平行移動.as_ref().map(チャンネル::時刻列);
        let 回転 = self.回転.as_ref().map(チャンネル::時刻列);
        let スケール = self.スケール.as_ref().map(チャンネル::時刻列);
        [平行移動, 回転, スケール].into_iter().flatten()
    }
}
