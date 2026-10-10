//! CLI引数の解析。CLIはプロセス境界のため、引数名はASCIIのまま扱う。
//! 型定義は`types`、値を伴う引数の個別処理は`value_args`、引数一覧から起動要求を組み立てる工程は`parse`に委ねる。

#[cfg(test)]
#[path = "cli/調整可能な量tests.rs"]
mod 調整可能な量tests;
#[cfg(test)]
#[path = "cli/起動引数tests.rs"]
mod 起動引数tests;
#[cfg(test)]
#[path = "cli/布の参照比較の引数tests.rs"]
mod 布の参照比較の引数tests;
#[cfg(test)]
#[path = "cli/遠景の影のフラグtests.rs"]
mod 遠景の影のフラグtests;
#[cfg(test)]
#[path = "cli/フレームの書き出しの引数tests.rs"]
mod フレームの書き出しの引数tests;
#[cfg(test)]
#[path = "cli/遊ぶゲームの指定tests.rs"]
mod 遊ぶゲームの指定tests;
#[cfg(test)]
mod ibl_step_scan_args_tests;
#[cfg(test)]
#[path = "cli/起動要求tests.rs"]
mod 起動要求tests;
#[cfg(test)]
#[path = "cli/局所可視性の引数tests.rs"]
mod 局所可視性の引数tests;
#[cfg(test)]
#[path = "cli/報告だけの要求tests.rs"]
mod 報告だけの要求tests;
#[cfg(test)]
#[path = "cli/時刻の引数tests.rs"]
mod 時刻の引数tests;
#[cfg(test)]
#[path = "cli/既定と渡した置き場tests.rs"]
mod 既定と渡した置き場tests;

#[path = "cli/アニメーションのブレンド係数def.rs"]
mod アニメーションのブレンド係数def;
#[path = "cli/起動引数の解析error.rs"]
mod 起動引数の解析error;
#[path = "cli/自動露出の探針の引数.rs"]
mod 自動露出の探針の引数;
mod cloth_bending_compliance;
mod cloth_compliance;
#[path = "cli/布の参照比較の引数.rs"]
mod 布の参照比較の引数;
#[path = "cli/参照比較の題材の形def.rs"]
mod 参照比較の題材の形def;
mod depth_prepass_args;
#[path = "cli/ゲーム操作の出どころdef.rs"]
mod ゲーム操作の出どころdef;
#[path = "cli/遊ぶゲームの指定def.rs"]
mod 遊ぶゲームの指定def;
mod ibl_step_scan_args;
#[path = "cli/遠方環境の検収条件の引数.rs"]
mod 遠方環境の検収条件の引数;
#[path = "cli/個体詳細段の引数.rs"]
mod 個体詳細段の引数;
#[path = "cli/起動要求def.rs"]
mod 起動要求def;
#[path = "cli/ライティング起動設定def.rs"]
mod ライティング起動設定def;
#[path = "cli/局所光の件数の引数.rs"]
mod 局所光の件数の引数;
#[path = "cli/局所可視性の設定.rs"]
pub(crate) mod 局所可視性の設定;
#[path = "cli/地形詳細段の継ぎ目検査の引数.rs"]
mod 地形詳細段の継ぎ目検査の引数;
mod modes;
mod parse;
#[path = "cli/パスの引数.rs"]
mod パスの引数;
#[path = "cli/配置の引数.rs"]
mod 配置の引数;
#[cfg(test)]
#[path = "cli/配置の引数tests.rs"]
mod 配置の引数tests;
#[path = "cli/影を落とす灯の件数の引数.rs"]
mod 影を落とす灯の件数の引数;
#[path = "cli/報告だけの要求.rs"]
mod 報告だけの要求;
#[path = "cli/シーンの選択.rs"]
mod シーンの選択;
#[path = "cli/画面の画素の引数.rs"]
mod 画面の画素の引数;
#[path = "cli/起動設定への反映.rs"]
mod 起動設定への反映;
#[path = "cli/影の引数.rs"]
mod 影の引数;
#[path = "cli/ストリーミング起動設定def.rs"]
mod ストリーミング起動設定def;
#[path = "cli/ストリーミングの値付きの引数.rs"]
mod ストリーミングの値付きの引数;
#[path = "cli/時間再構成の設定.rs"]
pub(crate) mod 時間再構成の設定;
#[path = "cli/時刻の引数.rs"]
mod 時刻の引数;
#[path = "cli/時間帯のフラグ.rs"]
mod 時間帯のフラグ;
#[path = "cli/時間帯の設定.rs"]
mod 時間帯の設定;
mod types;
#[path = "cli/値の引数.rs"]
mod 値の引数;
#[path = "cli/検証計画.rs"]
mod 検証計画;
#[path = "cli/xpbd並列方式の計測の要求.rs"]
mod xpbd並列方式の計測の要求;
#[cfg(test)]
#[path = "cli/xpbd並列方式の計測の要求tests.rs"]
mod xpbd並列方式の計測の要求tests;
pub(crate) use アニメーションのブレンド係数def::アニメーションのブレンド係数;
pub(crate) use 起動引数の解析error::起動引数の解析Error;
pub(crate) use blitz_scene_conversion::{描画対象の並べ方, 描画対象の走査順, 描画対象数};
pub(crate) use cloth_bending_compliance::布の曲げのコンプライアンス指定;
pub(crate) use cloth_compliance::布のコンプライアンス指定;
pub(crate) use 参照比較の題材の形def::参照比較の題材の形;
pub(crate) use ゲーム操作の出どころdef::ゲーム操作の出どころ;
pub(crate) use 遊ぶゲームの指定def::遊ぶゲームの指定;
pub(crate) use 起動要求def::起動要求;
pub(crate) use modes::{参照比較の床の下の固定点, 布モード, 粒子表示モード};
pub(crate) use parse::try_引数を解析する;
pub(crate) use 配置の引数::平行移動起動設定;
pub(crate) use シーンの選択::{
    世界Kind, 地形の夜灯り世界のシーン名, 地形世界Kind, 小物世界Kind, 差し替える生成物の対, 植生の検収世界Kind, 石の小屋の屋内の小物世界のシーン名, 起動時シーン
};
pub(crate) use 画面の画素の引数::画面画素位置;
pub(crate) use 影の引数::シャドウ計測起動設定;
pub(crate) use ストリーミング起動設定def::{ストリーミング起動設定, プレイヤー位置源, 詳細段継ぎ目検査設定};
pub(crate) use 時間帯の設定::{太陽円盤指定, 時間帯起動設定, 空の起動指定, 空中遠近合成指定, 自動露出の起動指定};
pub(crate) use types::{フレームダンプの書き出し先, フレームダンプ指定, 書き出す画像, 読み戻し検収起動設定, 起動モード, 起動設定};
pub(crate) use 検証計画::検証計画指定;
pub(crate) use xpbd並列方式の計測の要求::{XPBD並列方式計測の指定, XPBD計測のグラフKind};
pub(crate) use {局所光の件数の引数::局所光の件数の起動指定, 影を落とす灯の件数の引数::影を落とす灯の件数の起動指定};
