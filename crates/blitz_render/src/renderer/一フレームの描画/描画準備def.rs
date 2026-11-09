//! 描画準備: スロットの前回の描画を待ち終えた後に、3Dの描画とUIだけの描画が描く内容を組むまで運ぶ、そのスロットの資源と時計と書き込みの数。

use super::super::フレーム進行def::フレームスロット資源;
use super::super::描画の計測def::CPU区間時計;
use crate::vulkan::sync::描画完了を待ち終えたスロット;

pub(in crate::renderer) struct 描画準備 {
    pub(in crate::renderer) cpu区間時計: Option<CPU区間時計>, // CPU区間の計測が有効なら、前の表示を待った後に刻み始めた時計
    pub(in crate::renderer) スロット資源: フレームスロット資源,
    pub(in crate::renderer) 描画完了を待ち終えたスロット: 描画完了を待ち終えたスロット, // 照明問い合わせのスロットへ書くときに渡す、このスロットのフェンスを待ち終えたことを示す値
    pub(in crate::renderer) シェーダー定数を書き込んだ視点の数: u32,                    // 3Dの描画の準備が書き込んだ視点の数。UIだけの描画では0のままである
}
