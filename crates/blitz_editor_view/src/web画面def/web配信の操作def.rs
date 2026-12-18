//! @explain @purpose Web配信の操作と Web画面の変更: Web の画面のパネルが求めた操作の2つの形。Web画面の変更は部品が通知する変更であり、Web画面が下書きへ当てる。Web配信の操作は、Web画面が描画の後に層6のイベントループの受け手へ渡す操作である。
//! Web配信の操作を `画面から求めた操作` へ足さず、道具が求めた操作と同じく、描画の後に層6が受け取る別の列にする。

use blitz_design::{MValueObject, M不変Data};

use super::web配信の設定def::{Web配信の待ち受け範囲, Web配信の設定};

/// @explain Web画面の変更とは、Web の画面のパネルの部品が送った、設定の下書きの変更か、操作の求めかのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Web画面の変更 {
    待ち受け範囲を選んだ(Web配信の待ち受け範囲),
    ブラウザで開くを押した,
    設定を当てるを押した,
    /// @explain 二次元の描画の欄が毎描画に知らせる出来事。QR コードの欄は入力を使わないため、何もしない。
    QRの欄が知らせた,
}

impl M不変Data for Web画面の変更 {}
impl MValueObject for Web画面の変更 {}

impl Web画面の変更 {
    /// @explain @contract この変更を受けた描画の次の描画を直ちに求めるか。欄が毎描画に知らせる出来事だけは求めない(求めると描画が止まらなくなる)。
    pub fn 直ちに再描画を求めるか(&self) -> bool {
        match self {
            Self::QRの欄が知らせた => false,
            Self::待ち受け範囲を選んだ(_) | Self::ブラウザで開くを押した | Self::設定を当てるを押した => true,
        }
    }
}

/// @explain Web配信の操作とは、Web の画面のパネルが層6のイベントループの受け手へ求めた、ブラウザで開くことか、設定を当てることかのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Web配信の操作 {
    /// @explain 動いているゲートウェイの配信の URL を、既定のブラウザで開く。
    ブラウザで開く,
    /// @explain @coupled 設定を当てる。層6がファイルへ書き、ゲートウェイを起動し直す。
    設定を当てる(Web配信の設定),
}

impl M不変Data for Web配信の操作 {}
impl MValueObject for Web配信の操作 {}
