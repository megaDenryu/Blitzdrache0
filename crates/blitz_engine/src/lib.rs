//! エンジン層: ゲームロジックに描画対象の世界を表現する語彙を提供し、blitz_renderのレンダーグラフへ描画内容を翻訳する。注意: このクレートはwinitにもashにも依存せず、入力はデバイス非依存の`カメラの操作意図`としてのみ受け取る（参照: `_doc/計画/ユビキタス言語/ゲーム実行/実行モデル/確定した語.md`「操作意図」）。
#![forbid(unsafe_code)]
// `pub mod`で公開する語彙は、いずれも型と定数の数が多く、クレート直下の平坦な再エクスポートへ混ぜると
// 呼び出し側が出どころを追えなくなるものである。そのためモジュールごと公開する。
pub mod animation;
mod asset;
mod camera;
mod chunk;
mod lighting;
pub mod sky;
mod streaming;
#[cfg(test)]
mod streaming_coordinator_fixture;
#[cfg(test)]
mod streaming_coordinator_tests;
pub mod time;
mod visibility;
#[cfg(test)]
#[path = "ストリーミングtests.rs"]
mod ストリーミングtests;
#[cfg(test)]
#[path = "ストリーミングのチャンク世界test準備.rs"]
mod ストリーミングのチャンク世界test準備;
#[cfg(test)]
#[path = "ストリーミングのリセットtests.rs"]
mod ストリーミングのリセットtests;
#[cfg(test)]
#[path = "ストリーミングのリセット世代tests.rs"]
mod ストリーミングのリセット世代tests;
#[cfg(test)]
#[path = "ストリーミングの使用量tests.rs"]
mod ストリーミングの使用量tests;
#[cfg(test)]
#[path = "ストリーミングの優先度による追い出しtests.rs"]
mod ストリーミングの優先度による追い出しtests;
#[cfg(test)]
#[path = "ストリーミングの台帳tests.rs"]
mod ストリーミングの台帳tests;
#[cfg(test)]
#[path = "ストリーミングの台帳の取り消しtests.rs"]
mod ストリーミングの台帳の取り消しtests;
#[cfg(test)]
#[path = "ストリーミングの固定経路tests.rs"]
mod ストリーミングの固定経路tests;
#[cfg(test)]
#[path = "ストリーミングの形の版tests.rs"]
mod ストリーミングの形の版tests;
#[cfg(test)]
#[path = "ストリーミングの目録tests.rs"]
mod ストリーミングの目録tests;
#[cfg(test)]
#[path = "ストリーミングの目録の差し替えtests.rs"]
mod ストリーミングの目録の差し替えtests;
#[cfg(test)]
#[path = "ストリーミングの見積tests.rs"]
mod ストリーミングの見積tests;
#[cfg(test)]
#[path = "ストリーミングの観測済み読込量tests.rs"]
mod ストリーミングの観測済み読込量tests;
#[cfg(test)]
#[path = "ストリーミングの読込器tests.rs"]
mod ストリーミングの読込器tests;
#[cfg(test)]
#[path = "ストリーミングの転送tests.rs"]
mod ストリーミングの転送tests;
#[cfg(test)]
#[path = "ストリーミングの追い出しtests.rs"]
mod ストリーミングの追い出しtests;
#[cfg(test)]
#[path = "ストリーミング予算tests.rs"]
mod ストリーミング予算tests;
#[cfg(test)]
#[path = "ストリーミング予算のあふれtests.rs"]
mod ストリーミング予算のあふれtests;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "フレーム構成.rs"]
mod フレーム構成;
#[path = "プリミティブ描画項目.rs"]
pub mod プリミティブ描画項目;
#[path = "世界の形への問い合わせ.rs"]
pub mod 世界の形への問い合わせ;
#[path = "世界への問い合わせ.rs"]
mod 世界への問い合わせ;
#[path = "個体詳細段の選択.rs"]
mod 個体詳細段の選択;
#[cfg(test)]
#[path = "個体詳細段の選択tests.rs"]
mod 個体詳細段の選択tests;
#[cfg(test)]
#[path = "可視判定tests.rs"]
mod 可視判定tests;
#[path = "地形詳細段の選択.rs"]
mod 地形詳細段の選択;
#[cfg(test)]
#[path = "地形詳細段の選択tests.rs"]
mod 地形詳細段の選択tests;
#[path = "地表層テクスチャ集.rs"]
pub mod 地表層テクスチャ集;
#[path = "局所可視性.rs"]
pub mod 局所可視性;
#[path = "明るさの圧縮.rs"]
pub mod 明るさの圧縮;
#[path = "時間再構成.rs"]
pub mod 時間再構成;
#[path = "自動露出.rs"]
pub mod 自動露出;
#[cfg(test)]
#[path = "試験の一時ファイルのパスの宣言.rs"]
mod 試験の一時ファイルのパスの宣言;
#[path = "詳細段の閾値.rs"]
mod 詳細段の閾値;
#[path = "静的物理形状.rs"]
pub mod 静的物理形状;
#[path = "高さ場.rs"]
pub mod 高さ場;
pub use asset::{
    try_カタログを実行時形式へ格納する, try_シーンを実行時形式へ格納する, try_チャンク目録を実行時形式へ格納する, try_実行時アセットを格納する, try_実行時アセットを開く, try_実行時形式からカタログを読む, try_実行時形式からシーンを読む,
    try_実行時形式からチャンク目録を読む, アセットID, アセットIDの生成Error, アセットの実行時形式の読み書きError, アセットメタデータ, アセット形式版, アニメーションクリップ, インスタンス群, インスタンス群の生成Error, カタログ, カタログ項目,
    シーンデータ, ジョイント, ジョイントアニメーションチャンネル, スキンデータ, スキン頂点属性, チャンクの基準原点からの許容メートル, チャンネル, テクスチャの格納, テクスチャデータ, ファイルに書くカタログ, マテリアルデータ, メッシュデータ,
    メッシュプリミティブ, メッシュ頂点属性, 世界の乱数の種, 世界の生成器の版, 世界の由来, 個体配置, 原型, 地形LODメッシュ群, 地形LODメッシュ群の生成Error, 地表の層の重ね合わせデータ, 地表の層の重ね合わせデータの生成Error, 境界球, 実行時アセット,
    実行時アセットKind, 実行時アセットのパス, 実行時アセットの公開完了印, 実行時カタログのファイル, 実行時カタログの読み込みError, 実行時シーンのファイル, 実行時シーンの内容, 実行時シーンの読み込みError, 実行時形式のファイルの読み取りError,
    描画対象ID, 描画対象データ, 描画形状, 材質スロットID, 材質スロット割当, 材質割当の確認Error, 材質特徴集合, 材質集合, 材質集合の生成Error, 生成物のファイル名の雛形, 群境界, 補間Kind, 軸平行包囲領域, 金属粗さPBRデータ, 静的TRS, 高さ場の標本数,
};
pub use camera::{
    カメラ, カメラの操作意図, ピッチの範囲, ピッチの範囲の生成Error, 世界の境界箱, 平行投影の光線, 平行投影の視野, 平行投影の視野の生成Error, 表示距離の書き換えError, 視線と画面の向き
};
pub use chunk::チャンク座標;
pub use lighting::{既定の影響半径を作る, 既定ライティングを作る, 点光源が影を落とす既定ライティングを作る};
pub use streaming::{
    GPU転送完了結果, try_calcチャンクメモリ量の見積, ストリーミングメモリ量, ストリーミング予算, ストリーミング予算の確認Error, ストリーミング予算結果, ストリーミング見積の計算Error, ストリーミング調停, ストリーミング調停Error,
    ストリーミング調停設定, ストリーミング転送量, ストリーミング進行, チャンクの読み込みError, チャンク一辺, チャンク一辺の生成Error, チャンク予算候補, チャンク台帳, チャンク台帳の更新Error, チャンク格子, チャンク格子の計算Error, チャンク状態,
    チャンク目録, チャンク目録の差し替えError, チャンク目録の登録Error, チャンク要求, チャンク読込器, チャンク読込完了, チャンク読込成果, チャンク読込設定, チャンク読込設定の生成Error, チャンク集合差分, リセット世代, 予算判定, 固定経路,
    固定経路の生成Error, 実行時チャンク目録のファイル, 実行時チャンク目録の読み込みError, 準備完了結果, 観測済み読込量, 解除報告結果, 退避結果,
};
pub use visibility::{
    キャスター距離分布, 個体境界球, 個体選択材料, 可視個体と段の選別係, 可視判定方式, 可視判定材料の生成Error, 可視判定計数, 影の視距離, 段選択方式, 群可視材料, 視錐台, 距離区分別の光空間直方体, 距離区分別の可視判定
};
pub use フレーム構成::calc既定フレーム構成;
pub use 世界への問い合わせ::{世界問い合わせ結果, 問い合わせ完全性};
pub use 個体詳細段の選択::{個体別段状態, 個体詳細段, 個体詳細段選択設定, 個体詳細段選択設定の生成Error};
pub use 地形詳細段の選択::{地形LOD選択の生成Error, 地形LOD選択器, 地形LOD選択設定};
pub use 静的物理形状::読込済みチャンクの形の版;
