//! この値は、同じ描画で集めたライティング・空・大気・遠方環境・露出・経過秒を保持する。
//! 呼び出し側は各値を読み、自分の描画対象と合わせてフレーム描画入力を作る。

use blitz_appearance::露出倍率;
use blitz_math::秒;
use blitz_render::atmosphere_lut_input::大気のベイク済み画像の入力;
use blitz_render::distant_environment::遠方環境の入力;
use blitz_render::{ライティング入力, 空入力};

/// 同じ描画で集めた、ライティング・空・大気・遠方環境・露出・自動露出の経過秒。
pub(in crate::app) struct フレームの見え方の描画入力 {
    ライティング: ライティング入力,
    空: Option<空入力>,
    大気: Option<大気のベイク済み画像の入力>,
    遠方環境: Option<遠方環境の入力>,
    露出: 露出倍率,
    自動露出の経過秒: 秒,
}

impl フレームの見え方の描画入力 {
    pub(super) fn 生成する(
        ライティング: ライティング入力, 空: Option<空入力>, 大気: Option<大気のベイク済み画像の入力>, 遠方環境: Option<遠方環境の入力>, 露出: 露出倍率, 自動露出の経過秒: 秒
    ) -> Self {
        Self {
            ライティング,
            空,
            大気,
            遠方環境,
            露出,
            自動露出の経過秒,
        }
    }

    /// そのフレームのライティング。
    pub(in crate::app) fn ライティング(&self) -> ライティング入力 {
        self.ライティング
    }

    /// 空入力。空を描かない世界では無い。
    pub(in crate::app) fn 空(&self) -> Option<空入力> {
        self.空
    }

    /// 大気のベイク済み画像の入力。大気を焼かない構成では無い。
    pub(in crate::app) fn 大気(&self) -> Option<大気のベイク済み画像の入力> {
        self.大気
    }

    /// 遠方環境の入力。遠方環境を焼かないフレームでは無い。
    pub(in crate::app) fn 遠方環境(&self) -> Option<遠方環境の入力> {
        self.遠方環境
    }

    /// そのフレームの露出倍率。
    pub(in crate::app) fn 露出(&self) -> 露出倍率 {
        self.露出
    }

    /// 自動露出の時間適応へ渡す経過秒。
    pub(in crate::app) fn 自動露出の経過秒(&self) -> 秒 {
        self.自動露出の経過秒
    }
}
