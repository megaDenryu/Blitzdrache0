//! @explain @contract CLI引数の解析。CLIはプロセス境界のため、引数名はASCIIのまま扱う。
//! 型定義は`types`、値を伴う引数の読み方は、その引数が属する領域のファイル(共通の「次の1語を取り出す工程」は`値の引数`)、引数一覧から起動要求を組み立てる工程は`parse`に委ねる。

mod modes;
mod parse;
mod types;
#[path = "cli/xpbd並列方式の計測の要求.rs"]
mod xpbd並列方式の計測の要求;
#[path = "cli/シーンの選択.rs"]
mod シーンの選択;
#[path = "cli/ストリーミングの値付きの引数.rs"]
mod ストリーミングの値付きの引数;
#[path = "cli/ストリーミング起動設定def.rs"]
mod ストリーミング起動設定def;
#[path = "cli/スモークの引数.rs"]
mod スモークの引数;
#[path = "cli/スモークの計画を選ぶ材料def.rs"]
mod スモークの計画を選ぶ材料def;
#[path = "cli/パスの引数.rs"]
mod パスの引数;
#[path = "cli/ホストの上書きの起動設定def.rs"]
mod ホストの上書きの起動設定def;
#[path = "cli/ライティング起動設定def.rs"]
mod ライティング起動設定def;
#[path = "cli/個体詳細段の引数.rs"]
mod 個体詳細段の引数;
#[path = "cli/値の引数.rs"]
mod 値の引数;
#[path = "cli/参照比較の題材の形の引数.rs"]
mod 参照比較の題材の形の引数;
#[path = "cli/地形詳細段の継ぎ目検査の引数.rs"]
mod 地形詳細段の継ぎ目検査の引数;
#[path = "cli/報告だけの要求.rs"]
mod 報告だけの要求;
#[path = "cli/報告の起動設定def.rs"]
mod 報告の起動設定def;
#[path = "cli/局所光の件数の引数.rs"]
mod 局所光の件数の引数;
#[path = "cli/局所可視性の設定.rs"]
pub(crate) mod 局所可視性の設定;
#[path = "cli/布の参照比較の引数.rs"]
mod 布の参照比較の引数;
#[path = "cli/影の引数.rs"]
mod 影の引数;
#[path = "cli/影を落とす灯の件数の引数.rs"]
mod 影を落とす灯の件数の引数;
#[path = "cli/描画の値付きの引数.rs"]
mod 描画の値付きの引数;
#[path = "cli/描画機会の数を決める前の起動設定def.rs"]
mod 描画機会の数を決める前の起動設定def;
#[path = "cli/時刻と天空のフラグ.rs"]
mod 時刻と天空のフラグ;
#[path = "cli/時刻と天空の設定.rs"]
mod 時刻と天空の設定;
#[path = "cli/時刻の引数.rs"]
mod 時刻の引数;
#[path = "cli/時間再構成の設定.rs"]
pub(crate) mod 時間再構成の設定;
#[path = "cli/検証計画.rs"]
mod 検証計画;
#[path = "cli/段差走査引数.rs"]
mod 段差走査引数;
#[path = "cli/深度先行パス引数.rs"]
mod 深度先行パス引数;
#[path = "cli/画面の画素の引数.rs"]
mod 画面の画素の引数;
#[path = "cli/自動露出の探針の引数.rs"]
mod 自動露出の探針の引数;
#[path = "cli/起動引数の解析error.rs"]
mod 起動引数の解析error;
#[path = "cli/起動時シーンの起動設定def.rs"]
mod 起動時シーンの起動設定def;
#[path = "cli/起動要求def.rs"]
mod 起動要求def;
#[path = "cli/起動設定への反映.rs"]
mod 起動設定への反映;
#[path = "cli/遊ぶゲームの指定def.rs"]
mod 遊ぶゲームの指定def;
#[path = "cli/遠方環境の検収条件の引数.rs"]
mod 遠方環境の検収条件の引数;
#[path = "cli/選別の起動設定def.rs"]
mod 選別の起動設定def;
#[path = "cli/配置の引数.rs"]
mod 配置の引数;
pub(crate) use blitz_running_world::{
    アニメーションのブレンド係数, プレイヤー位置源, 参照比較の床の下の固定点, 参照比較の題材の形, 布のコンプライアンス指定, 布の作り方, 布の曲げのコンプライアンス指定, 詳細段継ぎ目検査設定
};
pub(crate) use blitz_scene_conversion::{描画対象の並べ方, 描画対象の走査順, 描画対象数};
pub(crate) use modes::粒子表示モード;
pub(crate) use parse::try_parse引数;
pub(crate) use types::{フレームダンプの書き出し先, フレームダンプ指定, 書き出す画像, 終わり方による合否, 読み戻し検収起動設定, 起動モード, 起動設定};
pub(crate) use xpbd並列方式の計測の要求::{XPBD並列方式計測の指定, XPBD計測のグラフKind};
pub(crate) use シーンの選択::{
    世界Kind, 地形の夜灯り世界のシーン名, 地形世界Kind, 小物世界Kind, 差し替える生成物の対, 植生の検収世界Kind, 石の小屋の屋内の小物世界のシーン名, 起動時シーン
};
pub(crate) use ストリーミング起動設定def::ストリーミング起動設定;
pub(crate) use スモークの引数::スモークの引数の文字列;
pub(crate) use スモークの計画を選ぶ材料def::スモークの計画を選ぶ材料;
pub(crate) use ホストの上書きの起動設定def::ホストの上書きの起動設定;
pub(crate) use 参照比較の題材の形の引数::to参照比較の題材の形の引数の文字列;
pub(crate) use 報告の起動設定def::報告の起動設定;
pub(crate) use 影の引数::シャドウ計測起動設定;
pub(crate) use 描画機会の数を決める前の起動設定def::描画機会の数を決める前の起動設定;
pub(crate) use 時刻と天空の設定::{太陽円盤指定, 時刻と天空起動設定, 空の起動指定, 空中遠近合成指定, 自動露出の起動指定};
pub(crate) use 検証計画::検証計画指定;
pub(crate) use 画面の画素の引数::画面画素位置;
pub(crate) use 起動引数の解析error::{
    ストリーミングの指定の解析Error, パスの指定の解析Error, 実行の指定の解析Error, 布の参照比較の指定の解析Error, 描画の指定の解析Error, 時刻と配置の指定の解析Error, 検収の指定の解析Error, 起動引数の解析Error,
};
pub(crate) use 起動時シーンの起動設定def::起動時シーンの起動設定;
pub(crate) use 起動要求def::起動要求;
pub(crate) use 遊ぶゲームの指定def::遊ぶゲームの指定;
pub(crate) use 配置の引数::平行移動起動設定;
pub(crate) use {局所光の件数の引数::局所光の件数の起動指定, 影を落とす灯の件数の引数::影を落とす灯の件数の起動指定};
