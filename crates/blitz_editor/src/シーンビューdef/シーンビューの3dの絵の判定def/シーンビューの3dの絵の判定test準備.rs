//! シーンビューの3Dの絵の判定の試験の準備: 試験のカメラと、入力を描いて提示し収束を待つ期限も過ぎた前回描いた3Dの絵を作る関数。表の行ごとの試験の2つのファイルが共有する。

use std::time::{Duration, Instant};

use blitz_engine::カメラ;
use blitz_math::ラジアン;
use blitz_render::視点の3Dの絵の結末;

use super::前回描いた3Dの絵;
use crate::シーンビューdef::シーンビューの3Dの絵を決める入力;
use crate::再描画の予定def::自動露出の収束を待つ時間;

pub(super) const 十秒: Duration = Duration::from_secs(10);

pub(super) fn 試験のカメラ() -> カメラ {
    カメラ::new(blitz_engine::ピッチの範囲::try_new(ラジアン::度から(1.0)..=ラジアン::度から(87.0)).unwrap_or_else(|理由| panic!("試験の固定のピッチの範囲は空でない: {理由}")))
}

// 起動の時刻に入力を描いて提示し、収束を待つ期限も過ぎた時刻と、そのときの前回描いた3Dの絵。
pub(super) fn 落ち着いた前回(入力: シーンビューの3Dの絵を決める入力) -> (前回描いた3Dの絵, Instant) {
    let 起動 = Instant::now();
    let 前回 = 前回描いた3Dの絵::まだ描いていない.with提示した描画の結末(視点の3Dの絵の結末::描き直した, 入力, 自動露出の収束を待つ時間::from長さ(十秒), 起動);
    (前回, 起動 + 十秒)
}
