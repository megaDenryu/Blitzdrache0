//! @explain 透視投影の視錐台を距離区分へ分ける視野として扱う実装(1トレイト実装につき1ファイル)。
//! 奥行きの範囲は視錐台の近深度から、最大影距離と遠深度の近い方までであり、分け方は設定が持つ。

use glam::Vec3;

use blitz_math::{メートル, ワールド, 位置};

use super::band::距離区分の区間;
use super::bounding::{self, 距離区分の包囲球};
use super::camera_frustum::カメラ視錐台;
use super::settings::多段設定;
use super::split::{self, 分割結果};
use super::奥行きの範囲def::奥行きの範囲;
use super::距離区分へ分ける視野def::距離区分へ分ける視野;
use crate::error::多段の計算Error;

impl 距離区分へ分ける視野 for カメラ視錐台 {
    fn 前方(&self) -> Vec3 {
        self.軸().前方
    }

    fn try_分割する(&self, 設定: 多段設定) -> Result<分割結果, 多段の計算Error> {
        let 軸 = self.軸();
        let 遠深度 = if 設定.最大影距離() < 軸.遠深度 { 設定.最大影距離() } else { 軸.遠深度 };
        Ok(split::視錐台の深度区間を距離区分へ分割する(奥行きの範囲::try_new(軸.近深度, 遠深度)?, 設定))
    }

    fn スライスの隅(&self, 区間: 距離区分の区間) -> [位置<ワールド>; 8] {
        カメラ視錐台::スライスの隅(self, 区間)
    }

    fn calc包囲球(&self, 区間: 距離区分の区間) -> 距離区分の包囲球 {
        bounding::calc包囲球(&self.軸(), 区間)
    }

    /// @purpose @contract 透視投影はゆとりを足さない。透視投影の視点の多段の結果を変えないためであり、隅が包囲球に接して光の向きに並ぶ視点では最大で半テクセルはみ出しうる。
    fn calc光から遠い側のゆとり(&self, _刻み: メートル) -> メートル {
        メートル::new(0.0)
    }
}
