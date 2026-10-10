//! コンポジションルートが所有する `アプリ`(ApplicationHandler実装)。ウィンドウ生成・レンダラー生成・1フレーム実行の配線だけを行い、ロジックは書かない。
//! `main.rs`が呼ぶ口は、生成する・起動時エラーを取り出す・検証カウンタを取得する・終了時報告を出す・据え付けを破棄する、の5つだけである。
#[path = "app/create.rs"]
mod create;
#[path = "app/draw_bundle_ledger.rs"]
mod draw_bundle_ledger;
#[path = "app/draw_dispatch.rs"]
mod draw_dispatch;
#[path = "app/frame.rs"]
pub(crate) mod frame;
#[path = "app/handler.rs"]
mod handler;
#[path = "app/persistent_bundles.rs"]
mod persistent_bundles;
#[path = "app/shutdown.rs"]
mod shutdown;
#[path = "app/sph_setup.rs"]
mod sph_setup;
#[path = "app/streaming.rs"]
mod streaming;
#[path = "app/visibility.rs"]
mod visibility;
#[path = "app/window_setup.rs"]
mod window_setup;
#[path = "app/アニメーション再生def.rs"]
mod アニメーション再生def;
#[path = "app/アプリdef.rs"]
mod アプリdef;
#[path = "app/シーンの初期カメラ.rs"]
mod シーンの初期カメラ;
#[path = "app/シーンの初期ライティング.rs"]
mod シーンの初期ライティング;
#[path = "app/シーンの読み込み.rs"]
pub(crate) mod シーンの読み込み;
#[path = "app/フレームの書き出し.rs"]
mod フレームの書き出し;
#[path = "app/フレーム間隔計測def.rs"]
mod フレーム間隔計測def;
#[path = "app/報告要求def.rs"]
mod 報告要求def;
#[path = "app/布の参照比較def.rs"]
pub(crate) mod 布の参照比較def;
#[path = "app/布の構築.rs"]
pub(crate) mod 布の構築;
#[path = "app/布の配線def.rs"]
mod 布の配線def;
#[path = "app/時間帯.rs"]
pub(crate) mod 時間帯;
#[path = "app/時間進行配線def.rs"]
mod 時間進行配線def;
#[path = "app/検収の観測def.rs"]
mod 検収の観測def;
#[path = "app/検収の起動設定def.rs"]
mod 検収の起動設定def;
#[path = "app/画面の据え付けdef.rs"]
mod 画面の据え付けdef;
#[path = "app/画面へ重ねるuiの描画データ.rs"]
mod 画面へ重ねるuiの描画データ;
#[path = "app/粒子の描画の指定.rs"]
mod 粒子の描画の指定;
#[path = "app/終了時の報告.rs"]
mod 終了時の報告;
#[path = "app/終了時の観測.rs"]
mod 終了時の観測;
#[path = "app/自己操作の配線def.rs"]
mod 自己操作の配線def;
#[path = "app/視点の配線def.rs"]
mod 視点の配線def;
#[path = "app/資源の配線def.rs"]
mod 資源の配線def;
#[path = "app/起動時に一度だけ使う設定def.rs"]
mod 起動時に一度だけ使う設定def;
use draw_bundle_ledger::描画束の台帳;
pub(crate) use アプリdef::アプリ;
pub(crate) use フレーム間隔計測def::{フレーム時間統計, フレーム間隔から統計を集計する};
use 布の配線def::布の配線;
pub(crate) use 時間進行配線def::{固定刻みの番号, 描画機会の番号, 描画補間の割合, 進める刻み数};
use 検収の観測def::検収の観測;
use 検収の起動設定def::検収の起動設定;
use 画面の据え付けdef::画面の据え付け;
pub(crate) use 終了時の観測::終了時の観測一式;
use 自己操作の配線def::自己操作の配線;
use 視点の配線def::視点の配線;
use 資源の配線def::資源の配線;
use 起動時に一度だけ使う設定def::起動時に一度だけ使う設定;
pub(crate) use {draw_dispatch::時間再構成の突き合わせの要約, streaming::ストリーミング要約};
