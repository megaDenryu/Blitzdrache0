//! @explain @purpose @coupled 視点の操作: 利用者がキーかメニューで求めた、シーンビューの視点を選んでいるものへ寄せる・決まった向きへ切り替える・地面に沿わせるかを切り替えるの3つの操作と、切り替え先の視点の向き。
//!
//! 受け取るのはカメラを持つ層6である。層4はカメラを知らないため、どの操作が求められたかだけを渡す。
//! 「北から」とは、カメラが注視点の北に立ち南を向くことである。「真上」は見下ろす角が範囲の上限の向きである。

use blitz_design::{MValueObject, M不変Data};

/// @explain 視点の向きとは、視点の向きを切り替える操作が、注視点を保ったまま切り替える先の向きのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 視点の向き {
    真上,
    北から,
    東から,
    南から,
    西から,
}

impl M不変Data for 視点の向き {}
impl MValueObject for 視点の向き {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 視点の操作 {
    /// @explain F。選んでいるものへ寄せる。何も選んでいなければ編集中のチャンクの全体が収まるように寄せる。
    選んだものへ寄せる,
    /// @explain 注視点を保ったまま、決まった向きへ切り替える。
    向きを切り替える(視点の向き),
    地面に沿わせるかを切り替える,
}

impl M不変Data for 視点の操作 {}
impl MValueObject for 視点の操作 {}
