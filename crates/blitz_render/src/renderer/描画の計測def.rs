//! レンダラーが描画の様子を外から観測させるために持つ計測と計器を1つに閉じる型。描画の結果を1つも変えない。
//! 寿命と有効化の条件は計測ごとに別々である(CPU区間はコマンドライン指定、実表示は拡張と機能の対応可否、パス別GPU時間はタイムスタンプの対応)。
//! 共通するのは、フレームの記録の前後の決まった位置で刻み、レンダラーの問い合わせが読むことである。
//! フレームの記録の前後で刻む操作は`フレームの計測`、CPU区間の時計と標本は`cpu区間時間`、生成パスの本数の記録は`生成パス数の集計`、最後のフレームのパスの並びの記録は`パスの名前listの記録def`、
//! その並びを視点ごとに区切った値は`視点ごとに区切ったパスの名前def`、共有の焼き上げの最初の完了を追う暖機の進みは`暖機の進みdef`にある。

#[path = "描画の計測def/cpu区間時間.rs"]
mod cpu区間時間;
#[path = "描画の計測def/パスの名前listの記録def.rs"]
mod パスの名前listの記録def;
#[cfg(test)]
#[path = "描画の計測def/パスの名前listの記録tests.rs"]
mod パスの名前listの記録tests;
#[path = "描画の計測def/フレームの計測.rs"]
mod フレームの計測;
#[path = "描画の計測def/暖機の進みdef.rs"]
mod 暖機の進みdef;
#[path = "描画の計測def/生成パス数の集計.rs"]
mod 生成パス数の集計;
#[path = "描画の計測def/視点ごとに区切ったパスの名前def.rs"]
mod 視点ごとに区切ったパスの名前def;

use crate::vulkan;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::パス別gpu計測::パス別GPU計測;
use crate::vulkan::実表示計測::実表示計測;
use crate::実表示時刻計測::実表示計測状況;

pub(in crate::renderer) use cpu区間時間::CPU区間時計;
pub use cpu区間時間::CPU区間時間;
use cpu区間時間::CPU区間計測;
use パスの名前listの記録def::パスの名前listの記録;
pub use 暖機の進みdef::暖機の状態;
use 暖機の進みdef::暖機の進み;
use 生成パス数の集計::生成パス数の記録一式;
pub use 生成パス数の集計::{大気のベイク済み画像生成パス数の記録, 間接照明生成パス数の記録};
pub use 視点ごとに区切ったパスの名前def::{視点ごとに区切ったパスの名前List, 視点のパスの名前List, 視点の入力の順番};

/// `gpu計測`が`None`になりうるのは、計測が無効であることを型で表すためである(判断30)。
/// `生成パス数の記録`は更新判定が働いているかを実測で見る計器であり、タイムスタンプの対応に依らずグラフの積み上げから数えるため常に数える。
/// `記録の計器`はセット番号ごとの束縛回数と、パスごとの描画・パイプライン切替・材質切替を持ち、3Dの描画のたびに数え直す。
pub(in crate::renderer) struct 描画の計測 {
    gpu計測: Option<パス別GPU計測>,   // タイムスタンプ非対応デバイスでは`None`
    cpu区間計測: Option<CPU区間計測>, // ベンチでCPU区間の計測を有効にするまで`None`
    実表示計測: 実表示計測,
    生成パス数の記録: 生成パス数の記録一式,
    記録の計器: vulkan::frame::記録の計器,
    パスの名前listの記録: パスの名前listの記録, // 記録を始めた実行だけが、最後に送信した3Dの描画のパスの並びを持つ
    暖機: 暖機の進み,
}

impl 描画の計測 {
    pub(in crate::renderer) fn new(gpu計測: Option<パス別GPU計測>, 実表示計測: 実表示計測) -> Self {
        Self {
            gpu計測,
            cpu区間計測: None,
            実表示計測,
            生成パス数の記録: 生成パス数の記録一式::new(),
            記録の計器: vulkan::frame::記録の計器::default(),
            パスの名前listの記録: パスの名前listの記録::new(),
            暖機: 暖機の進み::new(),
        }
    }

    /// ベンチ用CPU区間計測を有効にする。通常実行では計測時計を読まない。
    pub(in crate::renderer) fn cpu区間計測を有効にする(&mut self, ウォームアップフレーム数: u32, 標本容量: usize) {
        self.cpu区間計測 = Some(CPU区間計測::new(ウォームアップフレーム数, 標本容量));
    }

    /// ベンチ用の実表示時刻計測を有効にする。戻り値は対応状況であり、非対応なら記録は始まらない。
    pub(in crate::renderer) fn 実表示計測を有効にする(&mut self, ウォームアップ観測数: u32, 標本容量: usize) -> 実表示計測状況 {
        self.実表示計測.記録を開始する(ウォームアップ観測数, 標本容量)
    }

    /// タイムスタンプ非対応のデバイスでは計測そのものが無いため始まらない。
    pub(in crate::renderer) fn パス別gpu時間のフレーム別記録を始める(&mut self) {
        if let Some(計測) = self.gpu計測.as_mut() {
            計測.フレーム別の記録を始める();
        }
    }

    /// 3Dの描画のパスの並びの記録を始める。始めるまでは名前の並びを1要素も確保しない。
    pub(in crate::renderer) fn パスの並びの記録を始める(&mut self) {
        self.パスの名前listの記録.始める();
    }

    /// フレームのGPU時間の記録を始める。タイムスタンプ非対応のデバイスでは計測そのものが無いため始まらず、読み出しがそのことを答える。
    pub(in crate::renderer) fn フレームのgpu時間の記録を始める(&mut self) {
        if let Some(計測) = self.gpu計測.as_mut() {
            計測.フレームのgpu時間の記録を始める();
        }
    }

    pub(in crate::renderer) fn 暖機の状態(&self) -> 暖機の状態 {
        self.暖機.状態()
    }

    pub(in crate::renderer) fn パスの名前listの記録(&self) -> &パスの名前listの記録 {
        &self.パスの名前listの記録
    }

    pub(in crate::renderer) fn gpu計測(&self) -> Option<&パス別GPU計測> {
        self.gpu計測.as_ref()
    }

    /// ウォームアップ後に収集したCPU区間時間。計測していないなら空配列。
    pub(in crate::renderer) fn cpu区間時間一覧(&self) -> &[CPU区間時間] {
        self.cpu区間計測.as_ref().map_or(&[], CPU区間計測::時間一覧)
    }

    pub(in crate::renderer) fn 実表示計測(&self) -> &実表示計測 {
        &self.実表示計測
    }

    pub(in crate::renderer) fn 生成パス数の記録(&self) -> &生成パス数の記録一式 {
        &self.生成パス数の記録
    }

    pub(in crate::renderer) fn 記録の計器(&self) -> &vulkan::frame::記録の計器 {
        &self.記録の計器
    }

    /// 前提: GPUの全作業の完了を待った後に、レンダラーの破棄の順から1度だけ呼ばれる。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(計測) = &self.gpu計測 {
            計測.破棄する(device);
        }
    }
}
