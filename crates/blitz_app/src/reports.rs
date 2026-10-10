//! 終了時に要求された計測値をコンソールへ表示する。どの報告をどの順で出すかの取りまとめは`app::終了時の報告`、
//! 起動直後に出す構成の要約は`composition`、GPUメモリとCPU区間とフレーム間隔の計測値の表示は`計測値の表示`にある。

pub(crate) mod composition;
pub(crate) mod game;
#[path = "reports/gpuのフレーム別の標本.rs"]
pub(crate) mod gpuのフレーム別の標本;
#[path = "reports/gpu時間の表.rs"]
pub(crate) mod gpu時間の表;
pub(crate) mod streaming;
#[path = "reports/xpbd並列方式の計測.rs"]
pub(crate) mod xpbd並列方式の計測;
#[path = "reports/クラスタの割り当て.rs"]
pub(crate) mod クラスタの割り当て;
#[path = "reports/ストリーミングの要約.rs"]
pub(crate) mod ストリーミングの要約;
#[path = "reports/動きベクトル.rs"]
pub(crate) mod 動きベクトル;
#[path = "reports/大気のパス.rs"]
pub(crate) mod 大気のパス;
#[path = "reports/大気のベイク済み画像.rs"]
pub(crate) mod 大気のベイク済み画像;
#[path = "reports/天空状態.rs"]
pub(crate) mod 天空状態;
#[path = "reports/太陽の角度.rs"]
pub(crate) mod 太陽の角度;
#[path = "reports/太陽天頂区間の跨ぎ.rs"]
pub(crate) mod 太陽天頂区間の跨ぎ;
#[path = "reports/実表示間隔.rs"]
pub(crate) mod 実表示間隔;
#[path = "reports/局所可視性.rs"]
pub(crate) mod 局所可視性;
#[path = "reports/布のxpbd参照比較.rs"]
pub(crate) mod 布のxpbd参照比較;
#[path = "reports/影のgpu時間.rs"]
pub(crate) mod 影のgpu時間;
#[path = "reports/影の距離区分の割り当て.rs"]
pub(crate) mod 影の距離区分の割り当て;
#[path = "reports/描画の発行.rs"]
pub(crate) mod 描画の発行;
#[path = "reports/時間再構成.rs"]
pub(crate) mod 時間再構成;
#[path = "reports/点光源の影.rs"]
pub(crate) mod 点光源の影;
#[path = "reports/空の代表画素.rs"]
pub(crate) mod 空の代表画素;
#[path = "reports/空中遠近の最遠距離.rs"]
pub(crate) mod 空中遠近の最遠距離;
#[path = "reports/立方体画像の面境界.rs"]
pub(crate) mod 立方体画像の面境界;
#[path = "reports/終了時の報告.rs"]
pub(crate) mod 終了時の報告;
#[path = "reports/自動露出.rs"]
pub(crate) mod 自動露出;
#[path = "reports/計測値の表示.rs"]
mod 計測値の表示;
#[path = "reports/遠方環境.rs"]
pub(crate) mod 遠方環境;
#[path = "reports/遠方環境のキー.rs"]
pub(crate) mod 遠方環境のキー;
#[path = "reports/遠方環境の派生表現.rs"]
pub(crate) mod 遠方環境の派生表現;
#[path = "reports/遠方環境の消費の照合.rs"]
pub(crate) mod 遠方環境の消費の照合;

use 計測値の表示::{gpuメモリ統計を表示する, フレーム時間統計を表示する, レンダラーcpu区間を表示する, 可視個体の選別の区間を表示する};
