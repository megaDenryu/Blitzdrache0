//! 描画段階資源のうち、クラスタの選別だけに触れる操作。
//! 触れるのは`クラスタ選別`のフィールド1つであり、他の段階の資源には触れない。
//!
//! 呼ばれるのは毎フレームの描画対象入力の組み立て時である。

use super::描画段階資源;
use crate::vulkan;

impl 描画段階資源 {
    /// そのフレームスロットの選別のパスが要る束縛先と即時定数。
    pub(in crate::renderer) fn toクラスタ選別の描画入力(
        &self,
        フレーム添字: vulkan::sync::フレームスロット添字,
        カメラ相対ビュー変換: blitz_math::変換<blitz_math::ワールド, blitz_math::ビュー>,
    ) -> vulkan::cluster_light_assignment::クラスタ選別の描画入力 {
        self.クラスタ選別.to描画入力(フレーム添字, カメラ相対ビュー変換)
    }
}
