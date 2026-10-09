//! 描画の形式への変換のクレート(裁定待ちの語)。エンジンのシーンデータを、レンダラーの描画シーン素材と、アプリの台帳が受け取る登録(可視判定の材料とプリミティブ描画項目)へ写す。
//! ゲームの実行ファイルとエディターが共有する。カタログ・ファイルの読み込み・起動引数の解釈・起動時シーンに固有の決まり(束の番号・スキンと布を付ける描画対象)は、このクレートを使うアプリが持つ。
//!
//! 走査と束の描画入力は`render_input`が、エンジンの形状・テクスチャ・材質の写しは`convert`が、シーンの外から要る材料は`conversion_materials`と`surface_layer_tiles`が、
//! 描画対象の並べ方は`draw_object_layout`・`draw_object_order`・`object_count`が、可視判定へ渡す登録は`群可視材料の登録の定義`が持つ。
//! 束ごとのプリミティブ描画項目を持ち、毎フレームの発行の受け皿へ詰め直す台帳は`primitive_draw_item_registry`が持つ。
//!
//! 注意: このクレートは blitz_design・blitz_engine・blitz_math・blitz_render・thiserror だけを知る。blitz_design は、値の型へ設計解釈マーカーを付けるために使う。カタログ・ファイルの読み込み・起動引数・ゲーム・エディターを知らないことを、依存の白リストが課す。
//! このクレートの依存はゲームの実行ファイルへそのまま入るため、白リストの行は blitz_app の行に含まれる依存だけを書く。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断10」「判断15」。
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod conversion_materials;
mod convert;
mod draw_object_layout;
mod draw_object_order;
mod object_count;
mod primitive_draw_item_registry;
mod render_input;
#[cfg(test)]
mod storage_byte_agreement_tests;
mod surface_layer_tiles;
#[path = "群可視材料の登録の定義.rs"]
mod 群可視材料の登録の定義;
// 変換の試験が共有する材料。このクレートの単体試験と、変換の結果を台帳へ入れるアプリの試験が読む。アプリの試験は feature `変換の試験の材料` を有効にして読み、通常のビルドには入らない。
#[cfg(any(test, feature = "変換の試験の材料"))]
#[path = "変換の試験の材料.rs"]
pub mod 変換の試験の材料;

pub use conversion_materials::シーンを描画入力へ写す材料;
pub use convert::メッシュ頂点属性をレンダラーの頂点へ写す;
pub use draw_object_layout::描画対象の並べ方;
pub use draw_object_order::描画対象の走査順;
pub use object_count::{描画対象数, 描画対象数の生成Error};
pub use primitive_draw_item_registry::{プリミティブ描画項目台帳, 台帳へ戻す発行受け皿};
pub use render_input::{シーンを束の描画入力へ変換する, 描画入力の変換Error, 束の描画入力, 可視材料とプリミティブ描画項目の登録};
pub use surface_layer_tiles::地表の層ごとのタイル素材;
pub use 群可視材料の登録の定義::群可視材料の登録;
